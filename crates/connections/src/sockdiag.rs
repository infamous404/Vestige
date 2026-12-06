//! Linux: bytes per TCP connection from the kernel's `sock_diag` interface (the counters `ss -i`
//! shows), without root for the user's own connections.
//!
//! **Not yet confirmed on a real Linux machine** (`docs/design/traffic.md`, section 1.1): the
//! field reader is tested here on made-up `tcp_info` bytes; the socket dump runs in the owner's
//! Linux VM session (`cargo run -p vestige-connections --example sock_diag_probe`).
//!
//! The netlink crates (`netlink-sys`, `netlink-packet-sock-diag`, `netlink-packet-core`, exact
//! versions approved by the owner on 2026-12-05) do not compile on Windows, so the dump is
//! Linux-only and [`tcp_info_bytes`] reads the two fields itself, which also keeps older kernels
//! working (the crate's full decoder needs the newest, longest `tcp_info`).

/// `struct tcp_info` offsets (`include/uapi/linux/tcp.h`): `tcpi_bytes_acked` (Linux 4.1+),
/// `tcpi_bytes_received` (4.1+), `tcpi_bytes_sent` (4.19+).
const BYTES_ACKED: usize = 120;
const BYTES_RECEIVED: usize = 128;
const BYTES_SENT: usize = 200;

/// Bytes sent and received by one connection, from its `tcp_info` bytes. On kernels older than
/// 4.19, "sent" is the bytes the other side acknowledged (a little lower). `None` when the
/// kernel gives neither field.
#[must_use]
pub fn tcp_info_bytes(info: &[u8]) -> Option<(u64, u64)> {
    let field = |at: usize| {
        info.get(at..at + 8)
            .and_then(|b| <[u8; 8]>::try_from(b).ok())
            .map(u64::from_ne_bytes)
    };
    let received = field(BYTES_RECEIVED)?;
    let sent = field(BYTES_SENT).or_else(|| field(BYTES_ACKED))?;
    Some((sent, received))
}

/// One TCP connection as the kernel reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TcpCounters {
    pub inode: u64,
    /// The user that owns the connection (the probe counts other users' connections).
    pub uid: u32,
    /// `None` when the kernel sent no `tcp_info` for it (another user's connection, for example).
    pub bytes: Option<(u64, u64)>,
}

/// Every TCP connection (IPv4 and IPv6) with its byte counters. `None` if the kernel refused
/// the request.
#[cfg(target_os = "linux")]
#[must_use]
pub fn dump() -> Option<Vec<TcpCounters>> {
    let mut out = Vec::new();
    for family in [
        netlink_packet_sock_diag::constants::AF_INET,
        netlink_packet_sock_diag::constants::AF_INET6,
    ] {
        dump_family(family, &mut out)?;
    }
    Some(out)
}

#[cfg(target_os = "linux")]
fn dump_family(family: u8, out: &mut Vec<TcpCounters>) -> Option<()> {
    use netlink_packet_core::{
        NLM_F_DUMP, NLM_F_REQUEST, NetlinkHeader, NetlinkMessage, NetlinkPayload,
    };
    use netlink_packet_sock_diag::{
        SockDiagMessage,
        constants::IPPROTO_TCP,
        inet::{ExtensionFlags, InetRequest, SocketId, StateFlags, nlas::Nla},
    };
    use netlink_sys::{Socket, SocketAddr, protocols::NETLINK_SOCK_DIAG};

    let mut socket = Socket::new(NETLINK_SOCK_DIAG).ok()?;
    socket.bind_auto().ok()?;
    socket.connect(&SocketAddr::new(0, 0)).ok()?;
    let mut header = NetlinkHeader::default();
    header.flags = NLM_F_REQUEST | NLM_F_DUMP;
    let socket_id = if family == netlink_packet_sock_diag::constants::AF_INET {
        SocketId::new_v4()
    } else {
        SocketId::new_v6()
    };
    let mut packet = NetlinkMessage::new(
        header,
        SockDiagMessage::InetRequest(InetRequest {
            family,
            protocol: IPPROTO_TCP,
            extensions: ExtensionFlags::INFO,
            states: StateFlags::all(),
            socket_id,
        })
        .into(),
    );
    packet.finalize();
    let mut request = vec![0; packet.buffer_len()];
    packet.serialize(&mut request);
    socket.send(&request, 0).ok()?;

    let mut buf = vec![0_u8; 64 * 1024];
    loop {
        let size = socket.recv(&mut &mut buf[..], 0).ok()?;
        if size == 0 {
            return None;
        }
        let mut offset = 0;
        while offset < size {
            let message =
                NetlinkMessage::<SockDiagMessage>::deserialize(&buf[offset..size]).ok()?;
            let length = message.header.length as usize;
            match message.payload {
                NetlinkPayload::InnerMessage(SockDiagMessage::InetResponse(response)) => {
                    let bytes = response.nlas.iter().find_map(|nla| match nla {
                        Nla::TcpInfo(info) => tcp_info_bytes(info),
                        _ => None,
                    });
                    out.push(TcpCounters {
                        inode: u64::from(response.header.inode),
                        uid: response.header.uid,
                        bytes,
                    });
                }
                NetlinkPayload::Done(_) => return Some(()),
                NetlinkPayload::Error(_) => return None,
                _ => {}
            }
            if length == 0 {
                break;
            }
            offset += length;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(len: usize, acked: u64, received: u64, sent: u64) -> Vec<u8> {
        let mut b = vec![0_u8; len];
        for (at, v) in [
            (BYTES_ACKED, acked),
            (BYTES_RECEIVED, received),
            (BYTES_SENT, sent),
        ] {
            if at + 8 <= len {
                b[at..at + 8].copy_from_slice(&v.to_ne_bytes());
            }
        }
        b
    }

    #[test]
    fn newest_kernels_give_bytes_sent() {
        assert_eq!(
            tcp_info_bytes(&info(232, 900, 70_000, 1_000)),
            Some((1_000, 70_000))
        );
    }

    #[test]
    fn older_kernels_fall_back_to_acknowledged_bytes() {
        // Linux 4.1 to 4.18: tcp_info ends before tcpi_bytes_sent.
        assert_eq!(
            tcp_info_bytes(&info(160, 900, 70_000, 0)),
            Some((900, 70_000))
        );
    }

    #[test]
    fn very_old_or_broken_info_gives_nothing() {
        assert_eq!(tcp_info_bytes(&info(104, 0, 0, 0)), None);
        assert_eq!(tcp_info_bytes(&[]), None);
    }
}
