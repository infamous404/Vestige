//! Packet headers, read without trusting a byte: every length is checked against what is
//! really there, and anything malformed is rejected (`None`), never a panic. Only addresses,
//! ports, the protocol and the length come out; the one exception is the payload of a UDP
//! packet from port 53 (a DNS answer), handed to [`crate::dns`] and never kept.
#![forbid(unsafe_code)]

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Link types (pcap `DLT_*` / `LINKTYPE_*` numbers) Vestige reads.
pub const NULL: i32 = 0;
pub const ETHERNET: i32 = 1;
pub const RAW: i32 = 12;
pub const RAW_OPENBSD: i32 = 14;
pub const LINKTYPE_RAW: i32 = 101;
pub const LINUX_SLL: i32 = 113;
pub const IPV4: i32 = 228;
pub const IPV6: i32 = 229;
pub const LINUX_SLL2: i32 = 276;

/// Extension headers followed in an IPv6 packet before giving up on the ports.
const MAX_IPV6_EXTENSIONS: usize = 8;
/// VLAN tags skipped in an Ethernet frame (802.1Q, 802.1ad).
const MAX_VLAN_TAGS: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Transport {
    Tcp,
    Udp,
    /// Another protocol, a later fragment or a broken TCP/UDP header: no ports.
    Other,
}

/// What Vestige keeps of one packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meta {
    pub src: IpAddr,
    pub dst: IpAddr,
    pub transport: Transport,
    /// 0 when [`Transport::Other`].
    pub src_port: u16,
    pub dst_port: u16,
    /// IP length (header included), as the packet says, even if the capture kept less.
    pub length: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parsed<'a> {
    pub meta: Meta,
    /// The UDP payload when the packet comes from port 53 (a DNS answer); `None` otherwise.
    pub dns: Option<&'a [u8]>,
}

fn be16(b: &[u8], at: usize) -> Option<u16> {
    let bytes = b.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes(bytes.try_into().ok()?))
}

fn array<const N: usize>(b: &[u8], at: usize) -> Option<[u8; N]> {
    b.get(at..at.checked_add(N)?)?.try_into().ok()
}

/// Reads one captured frame of link type `link`.
#[must_use]
pub fn parse(link: i32, frame: &[u8]) -> Option<Parsed<'_>> {
    ip(network(link, frame)?)
}

/// The IP packet inside the frame.
fn network(link: i32, f: &[u8]) -> Option<&[u8]> {
    match link {
        ETHERNET => {
            let mut at = 12;
            let mut ethertype = be16(f, at)?;
            for _ in 0..MAX_VLAN_TAGS {
                if !matches!(ethertype, 0x8100 | 0x88a8) {
                    break;
                }
                at += 4;
                ethertype = be16(f, at)?;
            }
            ip_type(ethertype, f.get(at + 2..)?)
        }
        LINUX_SLL => ip_type(be16(f, 14)?, f.get(16..)?),
        LINUX_SLL2 => ip_type(be16(f, 0)?, f.get(20..)?),
        // A 4-byte address family in the capturing system's byte order; the IP version
        // nibble decides instead.
        NULL => f.get(4..),
        RAW | RAW_OPENBSD | LINKTYPE_RAW | IPV4 | IPV6 => Some(f),
        _ => None,
    }
}

fn ip_type(ethertype: u16, body: &[u8]) -> Option<&[u8]> {
    matches!(ethertype, 0x0800 | 0x86dd).then_some(body)
}

fn ip(b: &[u8]) -> Option<Parsed<'_>> {
    match b.first()? >> 4 {
        4 => ipv4(b),
        6 => ipv6(b),
        _ => None,
    }
}

fn ipv4(b: &[u8]) -> Option<Parsed<'_>> {
    let header = usize::from(b.first()? & 0x0f) * 4;
    let total = usize::from(be16(b, 2)?);
    if header < 20 || total < header {
        return None;
    }
    let fragment_offset = be16(b, 6)? & 0x1fff;
    let protocol = *b.get(9)?;
    let src = IpAddr::V4(Ipv4Addr::from(array::<4>(b, 12)?));
    let dst = IpAddr::V4(Ipv4Addr::from(array::<4>(b, 16)?));
    // The capture may hold less than the packet (snap length): read what is there.
    let payload = b.get(header..total.min(b.len()))?;
    let length = u32::try_from(total).ok()?;
    Some(transport(
        src,
        dst,
        protocol,
        length,
        (fragment_offset == 0).then_some(payload),
    ))
}

fn ipv6(b: &[u8]) -> Option<Parsed<'_>> {
    let payload_length = usize::from(be16(b, 4)?);
    let mut next = *b.get(6)?;
    let src = IpAddr::V6(Ipv6Addr::from(array::<16>(b, 8)?));
    let dst = IpAddr::V6(Ipv6Addr::from(array::<16>(b, 24)?));
    let total = 40 + payload_length;
    let end = total.min(b.len());
    let length = u32::try_from(total).ok()?;
    let mut at = 40;
    let mut first_fragment = true;
    for _ in 0..MAX_IPV6_EXTENSIONS {
        match next {
            // Hop-by-hop, routing, destination options: length in 8-byte units after the first 8.
            0 | 43 | 60 => {
                let units = usize::from(*b.get(at + 1)?);
                next = *b.get(at)?;
                at += (units + 1) * 8;
            }
            44 => {
                next = *b.get(at)?;
                first_fragment = be16(b, at + 2)? >> 3 == 0;
                at += 8;
            }
            // Authentication header: length in 4-byte units after the first 8.
            51 => {
                let units = usize::from(*b.get(at + 1)?);
                next = *b.get(at)?;
                at += (units + 2) * 4;
            }
            _ => break,
        }
    }
    let payload = (first_fragment && at <= end)
        .then(|| b.get(at..end))
        .flatten();
    Some(transport(src, dst, next, length, payload))
}

fn transport(
    src: IpAddr,
    dst: IpAddr,
    protocol: u8,
    length: u32,
    payload: Option<&[u8]>,
) -> Parsed<'_> {
    let other = Parsed {
        meta: Meta {
            src,
            dst,
            transport: Transport::Other,
            src_port: 0,
            dst_port: 0,
            length,
        },
        dns: None,
    };
    let Some(p) = payload else {
        return other;
    };
    let ports = || Some((be16(p, 0)?, be16(p, 2)?));
    match protocol {
        6 => {
            let offset = usize::from(p.get(12).map_or(0, |b| b >> 4)) * 4;
            match ports() {
                Some((src_port, dst_port)) if offset >= 20 && offset <= p.len() => Parsed {
                    meta: Meta {
                        transport: Transport::Tcp,
                        src_port,
                        dst_port,
                        ..other.meta
                    },
                    dns: None,
                },
                _ => other,
            }
        }
        17 => {
            let declared = be16(p, 4).map_or(0, usize::from);
            match ports() {
                Some((src_port, dst_port)) if declared >= 8 => Parsed {
                    meta: Meta {
                        transport: Transport::Udp,
                        src_port,
                        dst_port,
                        ..other.meta
                    },
                    dns: (src_port == 53)
                        .then(|| p.get(8..declared.min(p.len())))
                        .flatten(),
                },
                _ => other,
            }
        }
        _ => other,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::recorded::{self, Frame};

    /// Own small random generator (xorshift), so the tests need no new dependency.
    pub(crate) struct Rng(u64);

    impl Rng {
        pub(crate) fn new(seed: u64) -> Self {
            Self(seed | 1)
        }
        pub(crate) fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }
        pub(crate) fn below(&mut self, n: usize) -> usize {
            usize::try_from(self.next() % (n as u64)).unwrap_or(0)
        }
        pub(crate) fn bytes(&mut self, n: usize) -> Vec<u8> {
            (0..n).map(|_| self.next().to_le_bytes()[0]).collect()
        }
    }

    const LINKS: [i32; 10] = [
        NULL,
        ETHERNET,
        RAW,
        RAW_OPENBSD,
        LINKTYPE_RAW,
        LINUX_SLL,
        IPV4,
        IPV6,
        LINUX_SLL2,
        999,
    ];

    fn tcp4() -> Frame {
        recorded::tcp(
            ETHERNET,
            ([192, 0, 2, 10].into(), 50_001),
            ([203, 0, 113, 42].into(), 443),
            1_200,
        )
    }

    #[test]
    fn reads_tcp_and_udp_over_every_link_type() {
        for link in [ETHERNET, LINUX_SLL, LINUX_SLL2, NULL, RAW, IPV4] {
            let f = recorded::tcp(
                link,
                ([192, 0, 2, 10].into(), 50_001),
                ([203, 0, 113, 42].into(), 443),
                1_200,
            );
            let p = parse(f.link, &f.bytes).unwrap();
            assert_eq!(p.meta.transport, Transport::Tcp, "link {link}");
            assert_eq!(
                (p.meta.src_port, p.meta.dst_port, p.meta.length),
                (50_001, 443, 1_200)
            );
            assert_eq!(p.meta.dst, IpAddr::from([203, 0, 113, 42]));
        }
        let v6 = recorded::tcp(
            ETHERNET,
            ("2001:db8::1".parse().unwrap(), 50_002),
            ("2001:db8::10".parse().unwrap(), 443),
            900,
        );
        let p = parse(v6.link, &v6.bytes).unwrap();
        assert_eq!((p.meta.transport, p.meta.length), (Transport::Tcp, 900));
        let dns = recorded::dns_answer(
            ETHERNET,
            [198, 51, 100, 53].into(),
            [192, 0, 2, 10].into(),
            "cdn.example.com",
            &[[203, 0, 113, 1].into()],
        );
        let p = parse(dns.link, &dns.bytes).unwrap();
        assert_eq!(p.meta.transport, Transport::Udp);
        assert!(p.dns.is_some());
    }

    #[test]
    fn vlan_tags_are_skipped_and_other_ethertypes_refused() {
        let f = tcp4();
        let mut tagged = f.bytes[..12].to_vec();
        tagged.extend([0x81, 0x00, 0x00, 0x05, 0x81, 0x00, 0x00, 0x06]);
        tagged.extend(&f.bytes[12..]);
        assert!(parse(ETHERNET, &tagged).is_some());
        let mut three = f.bytes[..12].to_vec();
        for _ in 0..3 {
            three.extend([0x81, 0x00, 0x00, 0x05]);
        }
        three.extend(&f.bytes[12..]);
        assert!(
            parse(ETHERNET, &three).is_none(),
            "a third tag is not followed"
        );
        let mut arp = f.bytes.clone();
        arp[12..14].copy_from_slice(&[0x08, 0x06]);
        assert!(parse(ETHERNET, &arp).is_none());
    }

    #[test]
    fn every_truncation_is_refused_or_read_without_ports_never_a_panic() {
        let frames = [
            tcp4(),
            recorded::dns_answer(
                LINUX_SLL2,
                [198, 51, 100, 53].into(),
                [192, 0, 2, 10].into(),
                "mail.example.net",
                &[[203, 0, 113, 42].into(), "2001:db8::10".parse().unwrap()],
            ),
            recorded::tcp(
                IPV6,
                ("2001:db8::1".parse().unwrap(), 50_002),
                ("2001:db8::10".parse().unwrap(), 443),
                900,
            ),
        ];
        for f in &frames {
            for cut in 0..f.bytes.len() {
                if let Some(p) = parse(f.link, &f.bytes[..cut]) {
                    // A cut inside the TCP/UDP header leaves no ports.
                    assert!(
                        p.meta.transport == Transport::Other || p.meta.src_port != 0,
                        "cut {cut}"
                    );
                }
            }
        }
    }

    #[test]
    fn oversized_and_inconsistent_lengths_are_handled() {
        let f = tcp4();
        let ip = 14;
        // Total length far beyond the frame: still read, length as declared.
        let mut big = f.bytes.clone();
        big[ip + 2..ip + 4].copy_from_slice(&u16::MAX.to_be_bytes());
        assert_eq!(parse(ETHERNET, &big).unwrap().meta.length, 65_535);
        // Total length shorter than the header: refused.
        let mut small = f.bytes.clone();
        small[ip + 2..ip + 4].copy_from_slice(&10_u16.to_be_bytes());
        assert!(parse(ETHERNET, &small).is_none());
        // Header length under 20 bytes: refused. Over the frame: refused.
        let mut short_header = f.bytes.clone();
        short_header[ip] = 0x44;
        assert!(parse(ETHERNET, &short_header).is_none());
        // TCP data offset past the data: no ports.
        let mut offset = f.bytes.clone();
        offset[ip + 20 + 12] = 0xf0;
        assert_eq!(
            parse(ETHERNET, &offset).unwrap().meta.transport,
            Transport::Other
        );
        // A later IPv4 fragment has no ports.
        let mut fragment = f.bytes.clone();
        fragment[ip + 6..ip + 8].copy_from_slice(&0x0010_u16.to_be_bytes());
        assert_eq!(
            parse(ETHERNET, &fragment).unwrap().meta.transport,
            Transport::Other
        );
        // UDP length under 8: no ports.
        let dns = recorded::dns_answer(
            RAW,
            [198, 51, 100, 53].into(),
            [192, 0, 2, 10].into(),
            "a.example.org",
            &[[203, 0, 113, 7].into()],
        );
        let mut udp = dns.bytes.clone();
        udp[20 + 4..20 + 6].copy_from_slice(&3_u16.to_be_bytes());
        assert_eq!(parse(RAW, &udp).unwrap().meta.transport, Transport::Other);
    }

    #[test]
    fn ipv6_extension_loops_stop() {
        let f = recorded::tcp(
            RAW,
            ("2001:db8::1".parse().unwrap(), 50_002),
            ("2001:db8::10".parse().unwrap(), 443),
            200,
        );
        // Ten hop-by-hop headers in a row (next header 0, length 0): more than are followed.
        let mut b = f.bytes[..40].to_vec();
        b[4..6].copy_from_slice(&80_u16.to_be_bytes());
        b[6] = 0;
        b.extend([0_u8; 80]);
        let p = parse(RAW, &b).unwrap();
        assert_eq!(p.meta.transport, Transport::Other);
        // Extension length pointing past the packet.
        let mut far = f.bytes.clone();
        far[6] = 60;
        far[41] = 255;
        assert_eq!(parse(RAW, &far).unwrap().meta.transport, Transport::Other);
    }

    #[test]
    fn random_bytes_never_panic() {
        let mut rng = Rng::new(0x5eed_cafe);
        let mut read = 0;
        for _ in 0..200_000 {
            let len = rng.below(120);
            let mut b = rng.bytes(len);
            // Make the version nibble plausible half of the time so the IP code is reached.
            if let Some(first) = b.first_mut()
                && rng.below(2) == 0
            {
                *first = if rng.below(2) == 0 { 0x45 } else { 0x60 };
            }
            let link = LINKS[rng.below(LINKS.len())];
            if parse(link, &b).is_some() {
                read += 1;
            }
        }
        assert!(read > 1_000, "the random test reached the IP code ({read})");
    }

    #[test]
    fn random_changes_to_real_frames_never_panic() {
        let mut rng = Rng::new(42);
        let base = [
            tcp4(),
            recorded::dns_answer(
                ETHERNET,
                [198, 51, 100, 53].into(),
                [192, 0, 2, 10].into(),
                "updates.example.org",
                &[[198, 51, 100, 1].into()],
            ),
        ];
        for _ in 0..50_000 {
            let f = &base[rng.below(base.len())];
            let mut b = f.bytes.clone();
            for _ in 0..=rng.below(4) {
                let at = rng.below(b.len());
                b[at] = rng.next().to_le_bytes()[0];
            }
            let cut = rng.below(b.len() + 1);
            if let Some(p) = parse(f.link, &b[..cut])
                && let Some(d) = p.dns
            {
                let _ = crate::dns::answers(d);
            }
        }
    }
}
