//! Counts made from packet metadata, in memory only: bytes per TCP connection, totals, and the
//! names DNS answers gave to addresses. No packet content is kept.
#![forbid(unsafe_code)]

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;

use vestige_core::traffic::{CaptureState, CaptureView, Sample, SocketBytes, TrafficView};

use crate::dns;
use crate::packet::{self, Transport};

/// TCP connections counted at once; later ones are left out.
pub const MAX_FLOWS: usize = 20_000;
/// Address names kept at once; later ones are left out.
pub const MAX_NAMES: usize = 4_000;

/// One TCP connection, seen from this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Flow {
    local_port: u16,
    remote: IpAddr,
    remote_port: u16,
}

/// Everything capture learned since it started.
#[derive(Debug, Clone)]
pub struct Tally {
    state: CaptureState,
    recorded: bool,
    local: HashSet<IpAddr>,
    /// Bytes sent and received per TCP connection.
    flows: HashMap<Flow, (u64, u64)>,
    names: HashMap<IpAddr, String>,
    packets: u64,
    sent: u64,
    received: u64,
}

impl Tally {
    /// `recorded`: made-up packets (demo mode).
    #[must_use]
    pub fn new(recorded: bool) -> Self {
        Self {
            state: CaptureState::Starting,
            recorded,
            local: HashSet::new(),
            flows: HashMap::new(),
            names: HashMap::new(),
            packets: 0,
            sent: 0,
            received: 0,
        }
    }

    pub fn set_state(&mut self, state: CaptureState) {
        self.state = state;
    }

    #[must_use]
    pub fn state(&self) -> CaptureState {
        self.state
    }

    /// This computer's addresses (to tell sent from received). Loopback is left out.
    pub fn set_local(&mut self, addresses: impl IntoIterator<Item = IpAddr>) {
        self.local = addresses.into_iter().filter(|a| !a.is_loopback()).collect();
    }

    /// Counts one captured frame. Frames that are malformed, or that neither come from nor go
    /// to this computer, are left out.
    pub fn add(&mut self, link: i32, frame: &[u8]) {
        let Some(p) = packet::parse(link, frame) else {
            return;
        };
        let m = p.meta;
        let (outgoing, remote, local_port, remote_port) = if self.local.contains(&m.src) {
            (true, m.dst, m.src_port, m.dst_port)
        } else if self.local.contains(&m.dst) {
            (false, m.src, m.dst_port, m.src_port)
        } else {
            return;
        };
        let length = u64::from(m.length);
        self.packets += 1;
        if outgoing {
            self.sent = self.sent.saturating_add(length);
        } else {
            self.received = self.received.saturating_add(length);
        }
        if m.transport == Transport::Tcp {
            let flow = Flow {
                local_port,
                remote,
                remote_port,
            };
            let room = self.flows.len() < MAX_FLOWS;
            if let Some(bytes) = self.flows.get_mut(&flow) {
                add_to(bytes, outgoing, length);
            } else if room {
                let mut bytes = (0, 0);
                add_to(&mut bytes, outgoing, length);
                self.flows.insert(flow, bytes);
            }
        }
        if let Some(message) = p.dns.filter(|_| !outgoing) {
            for answer in dns::answers(message) {
                if self.names.len() < MAX_NAMES || self.names.contains_key(&answer.address) {
                    self.names.insert(answer.address, answer.name);
                }
            }
        }
    }

    /// Bytes per connection where the system gives none (Windows), from the packets counted
    /// since capture started. Does nothing unless capture is running.
    pub fn fill(&self, sample: &mut Sample) {
        if sample.bytes.is_some() || self.state != CaptureState::Running {
            return;
        }
        let bytes = sample
            .snapshot
            .connections
            .iter()
            .filter(|c| c.local_port != 0 && c.socket != 0)
            .filter_map(|c| {
                let &(sent, received) = self.flows.get(&Flow {
                    local_port: c.local_port,
                    remote: c.remote,
                    remote_port: c.remote_port,
                })?;
                Some(SocketBytes {
                    socket: c.socket,
                    sent,
                    received,
                })
            })
            .collect();
        sample.bytes = Some(bytes);
    }

    /// Adds the names and the summary to the page's view.
    pub fn annotate(&self, view: &mut TrafficView) {
        for p in &mut view.programs {
            for s in &mut p.servers {
                s.name = self.names.get(&s.address).cloned();
            }
        }
        view.capture = Some(CaptureView {
            state: self.state,
            packets: self.packets,
            sent: self.sent,
            received: self.received,
            names: u32::try_from(self.names.len()).unwrap_or(u32::MAX),
            recorded: self.recorded,
        });
    }
}

fn add_to(bytes: &mut (u64, u64), outgoing: bool, length: u64) {
    if outgoing {
        bytes.0 = bytes.0.saturating_add(length);
    } else {
        bytes.1 = bytes.1.saturating_add(length);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::{ETHERNET, tests::Rng};
    use crate::recorded;
    use vestige_core::connections::Os;
    use vestige_core::traffic::{Watch, demo_sample};

    fn running() -> Tally {
        let mut t = Tally::new(true);
        t.set_local(recorded::local());
        t.set_state(CaptureState::Running);
        t
    }

    #[test]
    fn bytes_go_to_the_right_connection_and_direction() {
        let mut t = running();
        let here = (IpAddr::from(recorded::LOCAL_V4), 50_001);
        let there = (IpAddr::from([203, 0, 113, 42]), 443);
        for f in [
            recorded::tcp(ETHERNET, here, there, 600),
            recorded::tcp(ETHERNET, there, here, 1_400),
            recorded::tcp(ETHERNET, there, here, 1_400),
            // Not this computer: left out.
            recorded::tcp(
                ETHERNET,
                ([198, 51, 100, 1].into(), 1),
                ([198, 51, 100, 2].into(), 2),
                99,
            ),
        ] {
            t.add(f.link, &f.bytes);
        }
        let flow = Flow {
            local_port: 50_001,
            remote: there.0,
            remote_port: 443,
        };
        assert_eq!(t.flows[&flow], (600, 2_800));
        assert_eq!((t.packets, t.sent, t.received), (3, 600, 2_800));
    }

    #[test]
    fn dns_names_come_only_from_answers_received() {
        let mut t = running();
        let server = IpAddr::from([198, 51, 100, 53]);
        let me = IpAddr::from(recorded::LOCAL_V4);
        let answer = recorded::dns_answer(
            ETHERNET,
            server,
            me,
            "cdn.example.com",
            &[[203, 0, 113, 1].into()],
        );
        t.add(answer.link, &answer.bytes);
        // The same message sent from this computer (a local DNS server) is not used.
        let sent = recorded::dns_answer(
            ETHERNET,
            me,
            server,
            "fake.example.com",
            &[[203, 0, 113, 2].into()],
        );
        t.add(sent.link, &sent.bytes);
        assert_eq!(
            t.names
                .get(&IpAddr::from([203, 0, 113, 1]))
                .map(String::as_str),
            Some("cdn.example.com")
        );
        assert!(!t.names.contains_key(&IpAddr::from([203, 0, 113, 2])));
    }

    #[test]
    fn limits_hold() {
        let mut t = running();
        let me = IpAddr::from(recorded::LOCAL_V4);
        let mut rng = Rng::new(3);
        for i in 0..(MAX_FLOWS + 500) {
            let port = u16::try_from(i % 60_000).unwrap_or(1);
            let remote = IpAddr::from(u32::try_from(i).unwrap_or(0).to_be_bytes());
            let f = recorded::tcp(ETHERNET, (me, port), (remote, 443), 100);
            t.add(f.link, &f.bytes);
        }
        assert_eq!(t.flows.len(), MAX_FLOWS);
        for i in 0..(MAX_NAMES + 50) {
            let address = IpAddr::from((0x0a00_0000 + u32::try_from(i).unwrap_or(0)).to_be_bytes());
            let f = recorded::dns_answer(
                ETHERNET,
                [198, 51, 100, 53].into(),
                me,
                &format!("n{}.example.com", rng.below(1_000_000)),
                &[address],
            );
            t.add(f.link, &f.bytes);
        }
        assert_eq!(t.names.len(), MAX_NAMES);
    }

    #[test]
    fn the_demo_reaches_the_watch_through_the_real_parsers() {
        let mut t = running();
        let mut watch = Watch::new(Os::Windows, 1_000);
        for tick in 0..3 {
            let mut sample = demo_sample(Os::Windows, tick, 1_000 + tick * 2);
            assert!(sample.bytes.is_none(), "Windows gives no bytes per program");
            for f in recorded::demo(&sample, tick) {
                t.add(f.link, &f.bytes);
            }
            t.fill(&mut sample);
            watch.add(&sample, &|_| None);
        }
        let mut view = watch.view(&[], true);
        t.annotate(&mut view);
        assert!(view.bytes_per_program);
        assert!(view.programs.iter().any(|p| p.sent.unwrap_or(0) > 0));
        let named = view
            .programs
            .iter()
            .flat_map(|p| &p.servers)
            .filter(|s| s.name.is_some())
            .count();
        assert!(named >= 4, "{named} servers named");
        let c = view.capture.unwrap();
        assert!(c.recorded && c.packets > 0 && c.received > c.sent && c.names == 7);
    }

    #[test]
    fn nothing_is_filled_unless_capture_runs() {
        let mut t = Tally::new(false);
        t.set_state(CaptureState::NeedsRights);
        let mut sample = demo_sample(Os::Windows, 0, 1);
        t.fill(&mut sample);
        assert!(sample.bytes.is_none());
        // Linux's own counters are never replaced.
        let mut linux = demo_sample(Os::Linux, 0, 1);
        let before = linux.bytes.clone();
        running().fill(&mut linux);
        assert_eq!(linux.bytes, before);
    }
}
