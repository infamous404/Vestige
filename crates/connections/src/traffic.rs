//! Traffic readings (`docs/design/traffic.md`): the connection table plus byte counters, every
//! two seconds while the person watches. One platform interface, [`Sampler`]:
//! - **Windows**: the connection table (as for My connections) and the network adapters'
//!   counters (`sysinfo`). No bytes per program without admin rights.
//! - **Linux**: the connection table, bytes per TCP connection (`sock_diag`, see
//!   [`crate::sockdiag`]) and `/proc/net/dev`.
//!
//! Nothing is saved, logged or sent here; the reading goes to the caller.

use vestige_core::traffic::Sample;

use crate::SnapshotError;

/// Readings between two full refreshes of the process list (Windows): 30 seconds.
#[cfg(windows)]
const FULL_REFRESH_EVERY: u64 = 30 / vestige_core::traffic::SAMPLE_SECS;

/// Takes readings; keeps what can be reused between two (the process list on Windows).
pub struct Sampler {
    #[cfg(windows)]
    system: sysinfo::System,
    #[cfg(windows)]
    networks: sysinfo::Networks,
    #[cfg(windows)]
    readings: u64,
}

impl std::fmt::Debug for Sampler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sampler")
    }
}

impl Sampler {
    /// Prepares the sampler. Reads nothing yet.
    ///
    /// # Errors
    /// [`SnapshotError::Unavailable`] if the system refused, [`SnapshotError::Unsupported`] on
    /// other operating systems.
    pub fn new() -> Result<Self, SnapshotError> {
        #[cfg(windows)]
        {
            Ok(Self {
                system: crate::windows::new_system()?,
                networks: sysinfo::Networks::new().map_err(|_| SnapshotError::Unavailable)?,
                readings: 0,
            })
        }
        #[cfg(target_os = "linux")]
        {
            Ok(Self {})
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            Err(SnapshotError::Unsupported)
        }
    }

    /// One reading now. `taken_at` is the current Unix time.
    ///
    /// # Errors
    /// [`SnapshotError::Unavailable`] if the connection table could not be read.
    pub fn sample(&mut self, taken_at: u64) -> Result<Sample, SnapshotError> {
        #[cfg(windows)]
        {
            // The process list is the costly part: new programs at every reading, all of them
            // every 30 seconds (catches a reused process number).
            let every_program = self.readings.is_multiple_of(FULL_REFRESH_EVERY);
            self.readings += 1;
            let snapshot =
                crate::windows::snapshot_with(&mut self.system, taken_at, every_program)?;
            self.networks.refresh(true);
            let adapters = self
                .networks
                .iter()
                .map(|(name, data)| vestige_core::traffic::Adapter {
                    name: name.to_string_lossy().into_owned(),
                    sent: data.total_transmitted(),
                    received: data.total_received(),
                })
                .collect();
            Ok(Sample {
                snapshot,
                bytes: None,
                adapters,
            })
        }
        #[cfg(target_os = "linux")]
        {
            let snapshot = crate::linux::snapshot(taken_at)?;
            let bytes = crate::sockdiag::dump().map(|all| {
                all.into_iter()
                    .filter_map(|c| {
                        c.bytes
                            .map(|(sent, received)| vestige_core::traffic::SocketBytes {
                                socket: c.inode,
                                sent,
                                received,
                            })
                    })
                    .collect()
            });
            let adapters = crate::procnet::parse_dev(
                &std::fs::read_to_string("/proc/net/dev").unwrap_or_default(),
            );
            Ok(Sample {
                snapshot,
                bytes,
                adapters,
            })
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            let _ = taken_at;
            Err(SnapshotError::Unsupported)
        }
    }
}

/// Live check on the machine running the tests. Ignored by default (CI never runs it): takes
/// two readings and prints **counts only**, never an address, port, name or byte figure.
#[cfg(test)]
mod live {
    #[test]
    #[ignore = "reads this computer's real connection table; run by hand"]
    fn two_readings_counts_only() {
        let mut s = super::Sampler::new().expect("sampler");
        let a = s.sample(0).expect("first reading");
        let b = s.sample(2).expect("second reading");
        println!(
            "connections {} then {}, adapters {}, byte counters {}",
            a.snapshot.connections.len(),
            b.snapshot.connections.len(),
            b.adapters.len(),
            b.bytes.as_ref().map_or(0, Vec::len)
        );
    }
}
