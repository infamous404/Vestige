//! Windows: the IP Helper TCP and UDP tables (`netstat2`) and the process list (`sysinfo`).
//! No administrator rights needed. A program's folder is readable only for the user's own,
//! non-elevated programs; for the others it stays `None`.

use std::net::IpAddr;

use netstat2::{AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState, get_sockets_info};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System, UpdateKind};
use vestige_core::connections::{Connection, Listener, Os, ProcessRef, Protocol, Snapshot};

use crate::{SnapshotError, ephemeral_start, mask_home};

pub(crate) fn snapshot(taken_at: u64) -> Result<Snapshot, SnapshotError> {
    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP | ProtocolFlags::UDP,
    )
    .map_err(|_| SnapshotError::Unavailable)?;
    let refresh = ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet);
    let mut sys = System::new_with_specifics(RefreshKind::nothing().with_processes(refresh))
        .map_err(|_| SnapshotError::Unavailable)?;
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);
    let home = std::env::var("USERPROFILE").ok();

    let process = |pids: &[u32]| -> ProcessRef {
        let Some(&pid) = pids.first() else {
            return ProcessRef::default();
        };
        if pid == 0 {
            return ProcessRef::default();
        }
        let found = sys.process(Pid::from_u32(pid));
        ProcessRef {
            pid,
            name: found.map(|p| p.name().to_string_lossy().into_owned()),
            path: found
                .and_then(|p| p.exe())
                .map(|e| mask_home(&e.display().to_string(), home.as_deref(), Os::Windows)),
        }
    };
    let open_to_network = |ip: IpAddr| !ip.is_loopback();

    let mut snap = Snapshot {
        os: Os::Windows,
        taken_at,
        connections: Vec::new(),
        listeners: Vec::new(),
        recently_closed: 0,
    };
    for socket in sockets {
        match socket.protocol_socket_info {
            ProtocolSocketInfo::Tcp(tcp) => match tcp.state {
                TcpState::Listen => snap.listeners.push(Listener {
                    process: process(&socket.associated_pids),
                    protocol: Protocol::Tcp,
                    port: tcp.local_port,
                    open_to_network: open_to_network(tcp.local_addr),
                }),
                TcpState::Established | TcpState::SynSent | TcpState::SynReceived => {
                    if tcp.remote_addr.is_loopback() {
                        continue;
                    }
                    snap.connections.push(Connection {
                        process: process(&socket.associated_pids),
                        remote: tcp.remote_addr,
                        remote_port: tcp.remote_port,
                    });
                }
                _ => {
                    if !tcp.remote_addr.is_loopback() {
                        snap.recently_closed += 1;
                    }
                }
            },
            ProtocolSocketInfo::Udp(udp) => {
                if udp.local_port >= ephemeral_start(Os::Windows) {
                    continue;
                }
                snap.listeners.push(Listener {
                    process: process(&socket.associated_pids),
                    protocol: Protocol::Udp,
                    port: udp.local_port,
                    open_to_network: open_to_network(udp.local_addr),
                });
            }
        }
    }
    Ok(snap)
}
