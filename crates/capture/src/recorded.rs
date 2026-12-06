//! Made-up packets: documentation addresses (RFC 5737, RFC 3849) and `example.*` names only.
//! Demo mode and the tests feed them to the real parsers and counters, so everything but the
//! library itself can be shown and tested without capturing anything.
#![forbid(unsafe_code)]

use std::net::IpAddr;

use vestige_core::connections::Reach;
use vestige_core::connections::reach;
use vestige_core::traffic::Sample;

use crate::packet::{ETHERNET, IPV4, IPV6, LINKTYPE_RAW, LINUX_SLL, LINUX_SLL2, NULL, RAW};

/// This computer in the made-up packets.
pub const LOCAL_V4: [u8; 4] = [192, 0, 2, 10];
pub const LOCAL_V6: [u16; 8] = [0x2001, 0xdb8, 0, 0, 0, 0, 0, 1];

/// The made-up names of the demo's made-up servers.
const DEMO_NAMES: [(&str, &str); 7] = [
    ("198.51.100.20", "www.example.com"),
    ("203.0.113.7", "static.example.net"),
    ("2001:db8::10", "video.example.org"),
    ("203.0.113.42", "updates.example.org"),
    ("198.51.100.80", "time.example.com"),
    ("198.51.100.140", "chat.example.net"),
    ("203.0.113.99", "files.example.org"),
];
/// The made-up DNS server.
const DEMO_RESOLVER: [u8; 4] = [198, 51, 100, 53];

/// One captured frame and its link type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub link: i32,
    pub bytes: Vec<u8>,
}

/// This computer's made-up addresses.
#[must_use]
pub fn local() -> Vec<IpAddr> {
    vec![IpAddr::from(LOCAL_V4), IpAddr::from(LOCAL_V6)]
}

fn local_for(remote: IpAddr) -> IpAddr {
    if remote.is_ipv4() {
        IpAddr::from(LOCAL_V4)
    } else {
        IpAddr::from(LOCAL_V6)
    }
}

fn ip_header(src: IpAddr, dst: IpAddr, protocol: u8, total: u16) -> Vec<u8> {
    match (src, dst) {
        (IpAddr::V4(s), IpAddr::V4(d)) => {
            let mut h = vec![0x45, 0];
            h.extend(total.to_be_bytes());
            h.extend([0, 0, 0x40, 0, 64, protocol, 0, 0]);
            h.extend(s.octets());
            h.extend(d.octets());
            h
        }
        _ => {
            let to6 = |ip: IpAddr| match ip {
                IpAddr::V4(v4) => v4.to_ipv6_mapped().octets(),
                IpAddr::V6(v6) => v6.octets(),
            };
            let mut h = vec![0x60, 0, 0, 0];
            h.extend(total.saturating_sub(40).to_be_bytes());
            h.extend([protocol, 64]);
            h.extend(to6(src));
            h.extend(to6(dst));
            h
        }
    }
}

fn link_header(link: i32, v6: bool) -> Vec<u8> {
    let ethertype: [u8; 2] = if v6 { [0x86, 0xdd] } else { [0x08, 0x00] };
    match link {
        ETHERNET => {
            let mut h = vec![0x02, 0, 0, 0, 0, 0x01, 0x02, 0, 0, 0, 0, 0x02];
            h.extend(ethertype);
            h
        }
        LINUX_SLL => {
            let mut h = vec![0, 0, 0, 1, 0, 6, 0x02, 0, 0, 0, 0, 0x01, 0, 0];
            h.extend(ethertype);
            h
        }
        LINUX_SLL2 => {
            let mut h = ethertype.to_vec();
            h.extend([0, 0, 0, 0, 0, 2, 0, 1, 0, 6, 0x02, 0, 0, 0, 0, 0x01, 0, 0]);
            h
        }
        NULL => u32::from(if v6 { 24_u8 } else { 2 }).to_le_bytes().to_vec(),
        RAW | LINKTYPE_RAW | IPV4 | IPV6 => Vec::new(),
        _ => Vec::new(),
    }
}

/// A TCP packet of `length` bytes (IP length; only the headers are in the frame, as with a
/// short capture length).
#[must_use]
pub fn tcp(link: i32, from: (IpAddr, u16), to: (IpAddr, u16), length: u16) -> Frame {
    let mut bytes = link_header(link, from.0.is_ipv6() || to.0.is_ipv6());
    bytes.extend(ip_header(from.0, to.0, 6, length));
    bytes.extend(from.1.to_be_bytes());
    bytes.extend(to.1.to_be_bytes());
    bytes.extend([0, 0, 0, 1, 0, 0, 0, 1, 0x50, 0x18, 0xff, 0xff, 0, 0, 0, 0]);
    Frame { link, bytes }
}

/// A UDP packet of `length` bytes (headers only in the frame).
#[must_use]
pub fn udp(link: i32, from: (IpAddr, u16), to: (IpAddr, u16), length: u16) -> Frame {
    let v6 = from.0.is_ipv6() || to.0.is_ipv6();
    let mut bytes = link_header(link, v6);
    bytes.extend(ip_header(from.0, to.0, 17, length));
    bytes.extend(from.1.to_be_bytes());
    bytes.extend(to.1.to_be_bytes());
    bytes.extend(
        length
            .saturating_sub(if v6 { 40 } else { 20 })
            .to_be_bytes(),
    );
    bytes.extend([0, 0]);
    Frame { link, bytes }
}

/// A DNS response for `name` with these addresses (A and AAAA records).
#[must_use]
pub fn dns_message(name: &str, addresses: &[IpAddr]) -> Vec<u8> {
    let count = u16::try_from(addresses.len()).unwrap_or(0);
    let mut m = vec![0x12, 0x34, 0x81, 0x80, 0, 1];
    m.extend(count.to_be_bytes());
    m.extend([0, 0, 0, 0]);
    for label in name.split('.') {
        m.push(u8::try_from(label.len()).unwrap_or(0));
        m.extend(label.as_bytes());
    }
    m.extend([0, 0, 1, 0, 1]);
    for a in addresses {
        // The owner is a pointer to the question name.
        m.extend([0xc0, 0x0c]);
        let data = match a {
            IpAddr::V4(v4) => {
                m.extend([0, 1]);
                v4.octets().to_vec()
            }
            IpAddr::V6(v6) => {
                m.extend([0, 28]);
                v6.octets().to_vec()
            }
        };
        m.extend([0, 1, 0, 0, 0x0e, 0x10]);
        m.extend(u16::try_from(data.len()).unwrap_or(0).to_be_bytes());
        m.extend(data);
    }
    m
}

/// A DNS answer from `server` to `client`, whole (as captured).
#[must_use]
pub fn dns_answer(
    link: i32,
    server: IpAddr,
    client: IpAddr,
    name: &str,
    addresses: &[IpAddr],
) -> Frame {
    let message = dns_message(name, addresses);
    let v6 = server.is_ipv6() || client.is_ipv6();
    let udp_length = u16::try_from(message.len() + 8).unwrap_or(u16::MAX);
    let total = udp_length.saturating_add(if v6 { 40 } else { 20 });
    let mut bytes = link_header(link, v6);
    bytes.extend(ip_header(server, client, 17, total));
    bytes.extend(53_u16.to_be_bytes());
    bytes.extend(50_053_u16.to_be_bytes());
    bytes.extend(udp_length.to_be_bytes());
    bytes.extend([0, 0]);
    bytes.extend(message);
    Frame { link, bytes }
}

/// Made-up packets for one demo reading: on the first one, DNS answers naming the demo
/// servers; then, for every internet connection of the reading, a few packets each way, and
/// some UDP (as a video call or QUIC would send).
#[must_use]
pub fn demo(sample: &Sample, tick: u64) -> Vec<Frame> {
    let mut frames = Vec::new();
    if tick == 0 {
        for (address, name) in DEMO_NAMES {
            if let Ok(ip) = address.parse::<IpAddr>() {
                frames.push(dns_answer(
                    ETHERNET,
                    IpAddr::from(DEMO_RESOLVER),
                    IpAddr::from(LOCAL_V4),
                    name,
                    &[ip],
                ));
            }
        }
    }
    for c in &sample.snapshot.connections {
        if c.local_port == 0 || reach(c.remote) != Reach::Internet {
            continue;
        }
        let here = (local_for(c.remote), c.local_port);
        let there = (c.remote, c.remote_port);
        let busy = c.socket % 5 + 1;
        for _ in 0..2 {
            frames.push(tcp(ETHERNET, here, there, 600));
        }
        for _ in 0..busy * 3 {
            frames.push(tcp(ETHERNET, there, here, 1_400));
        }
    }
    let call = IpAddr::from([203, 0, 113, 7]);
    for _ in 0..4 {
        frames.push(udp(
            ETHERNET,
            (IpAddr::from(LOCAL_V4), 50_400),
            (call, 443),
            1_200,
        ));
        frames.push(udp(
            ETHERNET,
            (call, 443),
            (IpAddr::from(LOCAL_V4), 50_400),
            1_250,
        ));
    }
    frames
}
