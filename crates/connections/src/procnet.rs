//! Parser for Linux's `/proc/net/{tcp,tcp6,udp,udp6}` tables. Pure text parsing, compiled on
//! every system so it is tested everywhere; only `linux.rs` reads the real files.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// One row of a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) local: IpAddr,
    pub(crate) local_port: u16,
    pub(crate) remote: IpAddr,
    pub(crate) remote_port: u16,
    pub(crate) state: State,
    /// Socket inode (0 for sockets no process owns any more, such as time-wait).
    pub(crate) inode: u64,
}

/// The kernel's TCP states that matter here (`include/net/tcp_states.h`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    /// Established, SYN sent, SYN received.
    Open,
    Listen,
    /// Closing in some way (time-wait, close-wait, fin-wait...). For UDP: unconnected (7).
    Other(u8),
}

fn state(code: u8) -> State {
    match code {
        0x01..=0x03 => State::Open,
        0x0A => State::Listen,
        other => State::Other(other),
    }
}

/// Addresses are printed as 32-bit words in the kernel's (native) byte order.
fn address(hex: &str, v6: bool) -> Option<IpAddr> {
    if v6 {
        if hex.len() != 32 {
            return None;
        }
        let mut bytes = [0_u8; 16];
        for (i, chunk) in bytes.chunks_mut(4).enumerate() {
            let word = u32::from_str_radix(hex.get(i * 8..i * 8 + 8)?, 16).ok()?;
            chunk.copy_from_slice(&word.to_ne_bytes());
        }
        Some(IpAddr::V6(Ipv6Addr::from(bytes)))
    } else {
        if hex.len() != 8 {
            return None;
        }
        let word = u32::from_str_radix(hex, 16).ok()?;
        Some(IpAddr::V4(Ipv4Addr::from(word.to_ne_bytes())))
    }
}

fn endpoint(text: &str, v6: bool) -> Option<(IpAddr, u16)> {
    let (addr, port) = text.split_once(':')?;
    Some((address(addr, v6)?, u16::from_str_radix(port, 16).ok()?))
}

/// Parses one table. Malformed lines are skipped.
pub(crate) fn parse(text: &str, v6: bool) -> Vec<Row> {
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let _slot = fields.next()?;
            let (local, local_port) = endpoint(fields.next()?, v6)?;
            let (remote, remote_port) = endpoint(fields.next()?, v6)?;
            let code = u8::from_str_radix(fields.next()?, 16).ok()?;
            // tx/rx queue, timer, retransmits, uid, timeout, then the inode.
            let inode = fields.nth(5)?.parse().ok()?;
            Some(Row {
                local,
                local_port,
                remote,
                remote_port,
                state: state(code),
                inode,
            })
        })
        .collect()
}

/// The inode in a `/proc/<pid>/fd/<n>` link target such as `socket:[12345]`.
pub(crate) fn socket_inode(link: &str) -> Option<u64> {
    link.strip_prefix("socket:[")?
        .strip_suffix(']')?
        .parse()
        .ok()
}

/// Adapters in `/proc/net/dev` (bytes since start); the loopback adapter is left out.
pub(crate) fn parse_dev(text: &str) -> Vec<vestige_core::traffic::Adapter> {
    text.lines()
        .filter_map(|line| {
            let (name, rest) = line.split_once(':')?;
            let name = name.trim();
            if name == "lo" || name.contains('|') {
                return None;
            }
            let f: Vec<u64> = rest
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()
                .ok()?;
            // Receive: bytes packets errs drop fifo frame compressed multicast; then transmit.
            Some(vestige_core::traffic::Adapter {
                name: name.to_owned(),
                received: *f.first()?,
                sent: *f.get(8)?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    // Made-up rows in the kernel's format (documentation addresses only).
    const TCP: &str = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 0100007F:0277 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 21001 1 0000000000000000 100 0 0 10 0
   1: 0201A8C0:C350 2A7100CB:01BB 01 00000000:00000000 02:00000A2B 00000000  1000        0 31337 1 0000000000000000 20 4 30 10 -1
   2: 0201A8C0:C351 2A7100CB:01BB 06 00000000:00000000 03:00000F00 00000000     0        0 0 3 0000000000000000
   garbage line
";
    const TCP6: &str = "  sl  local_address                         remote_address                        st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 00000000000000000000000001000000:0016 00000000000000000000000000000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 4242 1 0000000000000000 100 0 0 10 0
   1: 00000000000000000000000001000000:D431 B80D0120000000000000000010000000:01BB 01 00000000:00000000 00:00000000 00000000  1000        0 5151 1 0000000000000000 20 4 30 10 -1
";

    #[test]
    fn ipv4_rows() {
        if cfg!(target_endian = "big") {
            return;
        }
        let rows = parse(TCP, false);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].local, "127.0.0.1".parse::<IpAddr>().unwrap());
        assert_eq!(rows[0].local_port, 631);
        assert_eq!(rows[0].state, State::Listen);
        assert_eq!(rows[0].inode, 21001);
        // Made-up private address (the row's hex is 0201A8C0).
        assert_eq!(rows[1].local, IpAddr::from([192, 168, 1, 2]));
        assert_eq!(rows[1].remote, "203.0.113.42".parse::<IpAddr>().unwrap());
        assert_eq!((rows[1].local_port, rows[1].remote_port), (50000, 443));
        assert_eq!(rows[1].state, State::Open);
        assert_eq!(rows[2].state, State::Other(6));
        assert_eq!(rows[2].inode, 0);
    }

    #[test]
    fn ipv6_rows() {
        if cfg!(target_endian = "big") {
            return;
        }
        let rows = parse(TCP6, true);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].local, "::1".parse::<IpAddr>().unwrap());
        assert_eq!(rows[0].local_port, 22);
        assert_eq!(rows[1].remote, "2001:db8::10".parse::<IpAddr>().unwrap());
        assert_eq!(rows[1].remote_port, 443);
    }

    #[test]
    fn socket_links() {
        assert_eq!(socket_inode("socket:[31337]"), Some(31337));
        assert_eq!(socket_inode("pipe:[5]"), None);
        assert_eq!(socket_inode("/dev/null"), None);
    }

    #[test]
    fn adapters() {
        let dev = "Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo:  5000      50    0    0    0     0          0         0     5000      50    0    0    0     0       0          0
  eth0: 123456   900    0    0    0     0          0         0    65432     400    0    0    0     0       0          0
 wlan0: broken
";
        let a = parse_dev(dev);
        assert_eq!(a.len(), 1);
        assert_eq!(
            (a[0].name.as_str(), a[0].received, a[0].sent),
            ("eth0", 123_456, 65_432)
        );
    }
}
