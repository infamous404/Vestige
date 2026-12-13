//! The only `unsafe` code of this crate: loading the user's capture library (Npcap's
//! `wpcap.dll`, libpcap's `libpcap.so`) at run time and calling six of its functions, as
//! documented in libpcap's manual pages (`pcap_findalldevs(3PCAP)`, `pcap_open_live(3PCAP)`,
//! `pcap_next_ex(3PCAP)`, `pcap_datalink(3PCAP)`, `pcap_close(3PCAP)`); Npcap implements the
//! same functions. Each block is small and says why it is sound. Everything else is safe code.
//!
//! Lifetime: [`Capture`] owns the library. Dropping it closes the capture handle first, then
//! unloads the library, so no function pointer is used after unloading.

use std::ffi::{CStr, CString, c_char, c_int, c_long, c_uint, c_void};
use std::net::IpAddr;
use std::path::Path;
use std::ptr;

use vestige_core::traffic::CaptureState;

/// Bytes kept of each packet by the library: enough for the link, IP, TCP or UDP headers and
/// a usual DNS answer (512 bytes). Larger payloads are cut before Vestige sees them.
pub(crate) const SNAP_LENGTH: c_int = 600;
/// A read returns at least this often (milliseconds), so Stop is noticed quickly.
const TIMEOUT_MS: c_int = 500;
/// `PCAP_ERRBUF_SIZE`. The text written there is never shown or logged (it can name the
/// adapter).
const ERRBUF: usize = 256;
const IF_LOOPBACK: c_uint = 0x1;
const IF_CONNECTION_STATUS: c_uint = 0x30;
const IF_CONNECTED: c_uint = 0x10;
/// Adapters and addresses followed in the library's lists.
const MAX_LIST: usize = 256;
const AF_INET: u16 = 2;
#[cfg(windows)]
const AF_INET6: u16 = 23;
#[cfg(not(windows))]
const AF_INET6: u16 = 10;

/// `pcap_if_t`.
#[repr(C)]
struct PcapIf {
    next: *mut PcapIf,
    name: *mut c_char,
    description: *mut c_char,
    addresses: *mut PcapAddr,
    flags: c_uint,
}

/// `pcap_addr_t`.
#[repr(C)]
struct PcapAddr {
    next: *mut PcapAddr,
    addr: *mut u16,
    netmask: *mut c_void,
    broadaddr: *mut c_void,
    dstaddr: *mut c_void,
}

/// `struct timeval` (both fields `long` on Windows and on 64-bit Linux).
#[repr(C)]
struct Timeval {
    sec: c_long,
    usec: c_long,
}

/// `struct pcap_pkthdr`.
#[repr(C)]
struct PacketHeader {
    ts: Timeval,
    caplen: u32,
    len: u32,
}

// `next` reads `caplen` through this struct, so its layout must be libpcap's own on every
// system we build: 64-bit Windows (`long` is 4 bytes, `caplen` at 8) and 64-bit Linux
// (`long` is 8 bytes, `caplen` at 16). Checked when compiling; any other system is refused.
#[cfg(all(target_pointer_width = "64", any(windows, target_os = "linux")))]
const _: () = {
    let ts = if cfg!(windows) { 8 } else { 16 };
    assert!(std::mem::offset_of!(PacketHeader, caplen) == ts);
    assert!(std::mem::offset_of!(PacketHeader, len) == ts + 4);
    assert!(std::mem::size_of::<PacketHeader>() == ts + 8);
};
#[cfg(not(all(target_pointer_width = "64", any(windows, target_os = "linux"))))]
compile_error!("pcap_pkthdr layout is checked only for 64-bit Windows and Linux");

type FindAllDevs = unsafe extern "C" fn(*mut *mut PcapIf, *mut c_char) -> c_int;
type FreeAllDevs = unsafe extern "C" fn(*mut PcapIf);
type OpenLive =
    unsafe extern "C" fn(*const c_char, c_int, c_int, c_int, *mut c_char) -> *mut c_void;
type NextEx = unsafe extern "C" fn(*mut c_void, *mut *mut PacketHeader, *mut *const u8) -> c_int;
type Datalink = unsafe extern "C" fn(*mut c_void) -> c_int;
type Close = unsafe extern "C" fn(*mut c_void);

/// The functions used, and the library they come from (dropped last: fields drop in order).
struct Api {
    find_all: FindAllDevs,
    free_all: FreeAllDevs,
    open_live: OpenLive,
    next_ex: NextEx,
    datalink: Datalink,
    close: Close,
    _library: libloading::Library,
}

/// Loads the library from its absolute path. Windows: the DLL's own folder and System32 only
/// (Npcap's `Packet.dll` sits beside `wpcap.dll`); never the current folder or `PATH`.
#[cfg(windows)]
fn load(path: &Path) -> Result<libloading::Library, libloading::Error> {
    use libloading::os::windows::{
        LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32, Library,
    };
    #[allow(unsafe_code)]
    // SAFETY: `path` is the absolute path of the user's installed Npcap (checked by the
    // caller); loading it runs its initialisation code, which is the point of the opt-in. The
    // search flags keep the loader away from the current folder and `PATH`.
    let library = unsafe {
        Library::load_with_flags(
            path,
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    }?;
    Ok(library.into())
}

/// Loads the library from its absolute path (a path with `/` is never searched for).
#[cfg(not(windows))]
fn load(path: &Path) -> Result<libloading::Library, libloading::Error> {
    use libloading::os::unix::{Library, RTLD_LOCAL, RTLD_NOW};
    #[allow(unsafe_code)]
    // SAFETY: `path` is the absolute path of the system's libpcap (checked by the caller);
    // loading it runs its initialisation code, which is the point of the opt-in. RTLD_LOCAL
    // keeps its symbols out of the rest of the program.
    let library = unsafe { Library::open(Some(path), RTLD_NOW | RTLD_LOCAL) }?;
    Ok(library.into())
}

impl Api {
    fn load(path: &Path) -> Option<Self> {
        let library = load(path).ok()?;
        #[allow(unsafe_code)]
        // SAFETY: each type matches the function's C prototype in libpcap's manual pages
        // (also Npcap's). The pointers are copied into `Api` next to the library, which is
        // dropped after them, so none is called once the library is unloaded.
        let api = unsafe {
            Self {
                find_all: *library.get::<FindAllDevs>(b"pcap_findalldevs\0").ok()?,
                free_all: *library.get::<FreeAllDevs>(b"pcap_freealldevs\0").ok()?,
                open_live: *library.get::<OpenLive>(b"pcap_open_live\0").ok()?,
                next_ex: *library.get::<NextEx>(b"pcap_next_ex\0").ok()?,
                datalink: *library.get::<Datalink>(b"pcap_datalink\0").ok()?,
                close: *library.get::<Close>(b"pcap_close\0").ok()?,
                _library: library,
            }
        };
        Some(api)
    }
}

/// One adapter, copied out of the library's list.
struct Adapter {
    name: CString,
    loopback: bool,
    connected: bool,
    has_v4: bool,
    addresses: Vec<IpAddr>,
}

/// An address from a `sockaddr`, read as bytes: family, then `sockaddr_in` (address at 4) or
/// `sockaddr_in6` (address at 8).
fn address(family: u16, bytes: &[u8]) -> Option<IpAddr> {
    match family {
        AF_INET => Some(IpAddr::from(<[u8; 4]>::try_from(bytes.get(4..8)?).ok()?)),
        AF_INET6 => Some(IpAddr::from(<[u8; 16]>::try_from(bytes.get(8..24)?).ok()?)),
        _ => None,
    }
}

fn adapters(api: &Api) -> Option<Vec<Adapter>> {
    let mut errbuf = [0 as c_char; ERRBUF];
    let mut list: *mut PcapIf = ptr::null_mut();
    let mut out = Vec::new();
    #[allow(unsafe_code)]
    // SAFETY: `pcap_findalldevs` gets a valid out-pointer and an error buffer of
    // PCAP_ERRBUF_SIZE bytes. On success every pointer read below comes from the list it made,
    // which stays valid until `pcap_freealldevs`, called once at the end of this block (also
    // when the list is empty). Names are NUL-terminated C strings (manual page). A `sockaddr`
    // starts with its 16-bit family; only as many bytes as that family's struct has are read
    // (8 of `sockaddr_in`'s 16, 24 of `sockaddr_in6`'s 28), unaligned. Lists are followed for
    // at most MAX_LIST entries.
    unsafe {
        if (api.find_all)(&raw mut list, errbuf.as_mut_ptr()) != 0 {
            return None;
        }
        let mut item = list;
        for _ in 0..MAX_LIST {
            if item.is_null() {
                break;
            }
            let d = &*item;
            let mut addresses = Vec::new();
            let mut a = d.addresses;
            for _ in 0..MAX_LIST {
                if a.is_null() {
                    break;
                }
                let sockaddr = (*a).addr;
                if !sockaddr.is_null() {
                    let family = sockaddr.read_unaligned();
                    let found = match family {
                        AF_INET => address(family, &sockaddr.cast::<[u8; 8]>().read_unaligned()),
                        AF_INET6 => address(family, &sockaddr.cast::<[u8; 24]>().read_unaligned()),
                        _ => None,
                    };
                    addresses.extend(found);
                }
                a = (*a).next;
            }
            if !d.name.is_null() {
                out.push(Adapter {
                    name: CStr::from_ptr(d.name).to_owned(),
                    loopback: d.flags & IF_LOOPBACK != 0,
                    connected: d.flags & IF_CONNECTION_STATUS == IF_CONNECTED,
                    has_v4: addresses.iter().any(IpAddr::is_ipv4),
                    addresses,
                });
            }
            item = d.next;
        }
        if !list.is_null() {
            (api.free_all)(list);
        }
    }
    Some(out)
}

/// The adapter to capture on: Linux's "any" (every adapter at once); otherwise the first
/// connected adapter with an IPv4 address that is not loopback (Windows: one adapter).
fn choose(adapters: &[Adapter]) -> Option<&Adapter> {
    adapters
        .iter()
        .find(|a| a.name.as_bytes() == b"any")
        .or_else(|| {
            adapters
                .iter()
                .find(|a| !a.loopback && a.has_v4 && a.connected)
        })
        .or_else(|| adapters.iter().find(|a| !a.loopback && a.has_v4))
}

/// An open capture. Dropping it closes the handle, then unloads the library.
pub(crate) struct Capture {
    handle: *mut c_void,
    link: c_int,
    local: Vec<IpAddr>,
    api: Api,
}

impl std::fmt::Debug for Capture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Capture")
    }
}

impl Capture {
    /// Loads the library at `path` and opens one adapter, not promiscuous.
    pub(crate) fn open(path: &Path) -> Result<Self, CaptureState> {
        let api = Api::load(path).ok_or(CaptureState::NotLoaded)?;
        let adapters = adapters(&api).ok_or(CaptureState::NoAdapter)?;
        let chosen = choose(&adapters).ok_or(CaptureState::NoAdapter)?;
        let local = adapters.iter().flat_map(|a| a.addresses.clone()).collect();
        let mut errbuf = [0 as c_char; ERRBUF];
        #[allow(unsafe_code)]
        // SAFETY: the adapter name is a NUL-terminated string that outlives the call, and the
        // error buffer has PCAP_ERRBUF_SIZE bytes. A null handle is checked before
        // `pcap_datalink` uses it; a non-null one is closed exactly once, in `Drop`.
        let (handle, link) = unsafe {
            let handle = (api.open_live)(
                chosen.name.as_ptr(),
                SNAP_LENGTH,
                0,
                TIMEOUT_MS,
                errbuf.as_mut_ptr(),
            );
            if handle.is_null() {
                return Err(CaptureState::NeedsRights);
            }
            (handle, (api.datalink)(handle))
        };
        Ok(Self {
            handle,
            link,
            local,
            api,
        })
    }

    /// This computer's addresses, from every adapter.
    pub(crate) fn local(&self) -> Vec<IpAddr> {
        self.local.clone()
    }

    /// Waits for one packet (at most [`TIMEOUT_MS`]) and hands its bytes to `f`, which must
    /// not keep them. `Err` when reading failed.
    pub(crate) fn next(&mut self, f: impl FnOnce(i32, &[u8])) -> Result<(), ()> {
        let mut header: *mut PacketHeader = ptr::null_mut();
        let mut data: *const u8 = ptr::null();
        #[allow(unsafe_code)]
        // SAFETY: the handle is open (closed only in `Drop`). When `pcap_next_ex` returns 1,
        // `header` and `data` point to the packet, valid until the next call on this handle,
        // which cannot happen while `f` runs: `f` gets a slice of `caplen` bytes (never more
        // than SNAP_LENGTH), the length the manual page gives for `data`, and cannot keep it.
        unsafe {
            match (self.api.next_ex)(self.handle, &raw mut header, &raw mut data) {
                0 => Ok(()),
                1 if !header.is_null() && !data.is_null() => {
                    let caplen = (*header).caplen.min(SNAP_LENGTH.unsigned_abs());
                    let length = usize::try_from(caplen).map_err(|_| ())?;
                    f(self.link, std::slice::from_raw_parts(data, length));
                    Ok(())
                }
                _ => Err(()),
            }
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        #[allow(unsafe_code)]
        // SAFETY: the handle came from `pcap_open_live`, is not null, and is closed only here,
        // once; the library is still loaded (`api` drops after this).
        unsafe {
            (self.api.close)(self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adapter(name: &str, loopback: bool, connected: bool, v4: bool) -> Adapter {
        Adapter {
            name: CString::new(name).unwrap(),
            loopback,
            connected,
            has_v4: v4,
            addresses: Vec::new(),
        }
    }

    #[test]
    fn any_first_then_a_connected_adapter_never_loopback() {
        let list = [
            adapter("lo", true, true, true),
            adapter("eth-off", false, false, true),
            adapter("eth-on", false, true, true),
        ];
        assert_eq!(choose(&list).unwrap().name.as_bytes(), b"eth-on");
        let with_any = [
            adapter("eth0", false, true, true),
            adapter("any", false, false, false),
        ];
        assert_eq!(choose(&with_any).unwrap().name.as_bytes(), b"any");
        assert!(choose(&[adapter("lo", true, true, true)]).is_none());
        assert_eq!(
            choose(&list[..2]).unwrap().name.as_bytes(),
            b"eth-off",
            "connection status unknown: still used"
        );
    }

    #[test]
    fn sockaddr_bytes_are_read_by_family_only() {
        let mut v4 = [0_u8; 8];
        v4[4..8].copy_from_slice(&[192, 0, 2, 1]);
        assert_eq!(address(AF_INET, &v4), Some(IpAddr::from([192, 0, 2, 1])));
        assert_eq!(address(AF_INET, &v4[..6]), None);
        let mut v6 = [0_u8; 24];
        v6[8] = 0x20;
        v6[9] = 0x01;
        assert!(address(AF_INET6, &v6).unwrap().is_ipv6());
        assert_eq!(address(99, &v6), None);
    }

    #[test]
    fn a_missing_library_is_reported_not_loaded() {
        let dir = std::env::temp_dir().join("vestige-capture-test-missing");
        let path = dir.join(if cfg!(windows) {
            "wpcap.dll"
        } else {
            "libpcap.so.1"
        });
        assert!(matches!(Capture::open(&path), Err(CaptureState::NotLoaded)));
    }
}
