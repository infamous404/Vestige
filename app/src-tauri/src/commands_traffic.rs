//! Traffic on My computer (`docs/design/traffic.md`). "Start watching" (a click only) starts one
//! thread that takes a reading every two seconds and adds it to a [`Watch`] in memory; the page
//! asks for the view while it is open. Stop, leaving My computer, demo mode, "Delete all my
//! data" or 60 minutes end it, and the watch is dropped. Nothing is saved, sent or logged
//! (logs say counts only); this feature makes no network request.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tauri::State;
use vestige_core::traffic::{Sample, Watch, demo_sample};
use vestige_ipc::{IpcError, TrafficSince, TrafficStatus, TrafficStop};
use vestige_storage::SettingKey;

use crate::commands::{flag, now_unix_u64, with_db};
use crate::state::AppState;

type CmdResult<T> = Result<T, IpcError>;

/// Takes readings until dropped (the real system in production).
pub(crate) type Reader =
    Box<dyn FnMut(u64) -> Result<Sample, vestige_connections::SnapshotError> + Send>;

/// Makes a [`Reader`] when watching starts (never before).
pub(crate) type TrafficSource =
    Arc<dyn Fn() -> Result<Reader, vestige_connections::SnapshotError> + Send + Sync>;

/// Where readings come from and how often (shorter in the flow tests).
#[derive(Clone)]
pub(crate) struct TrafficWiring {
    pub(crate) source: TrafficSource,
    pub(crate) every: Duration,
    pub(crate) limit: Duration,
}

impl TrafficWiring {
    pub(crate) fn production() -> Self {
        Self {
            source: Arc::new(|| {
                let mut sampler = vestige_connections::traffic::Sampler::new()?;
                Ok(Box::new(move |now| sampler.sample(now)) as Reader)
            }),
            every: Duration::from_secs(vestige_core::traffic::SAMPLE_SECS),
            limit: Duration::from_secs(vestige_core::traffic::MAX_MINUTES * 60),
        }
    }
}

/// The watch, in memory only.
#[derive(Debug, Default)]
pub(crate) struct TrafficSession {
    watch: Option<Watch>,
    demo: bool,
    watching: bool,
    stopped: Option<TrafficStop>,
    /// Each start and stop goes up by one; a reading thread from before stops by itself.
    generation: u64,
    revision: u64,
}

pub(crate) type Session = Arc<Mutex<TrafficSession>>;

fn session(state: &AppState) -> std::sync::MutexGuard<'_, TrafficSession> {
    state.traffic.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Ends watching and drops what was watched (Stop, leaving, demo mode, Delete all).
pub(crate) fn stop(traffic: &Session) {
    let mut s = traffic.lock().unwrap_or_else(PoisonError::into_inner);
    let generation = s.generation + 1;
    *s = TrafficSession {
        generation,
        revision: s.revision + 1,
        ..TrafficSession::default()
    };
}

/// "Start watching". The page calls it only from a click (guard test).
#[tauri::command]
pub(crate) fn traffic_start(state: State<'_, AppState>) -> CmdResult<TrafficStatus> {
    let os = vestige_connections::current_os().ok_or(IpcError::Connections)?;
    let demo = with_db(&state, |db| Ok(flag(db, SettingKey::DemoMode))).unwrap_or(false);
    let mut reader: Option<Reader> = if demo {
        None
    } else {
        Some((state.traffic_wiring.source)().map_err(|_| IpcError::Connections)?)
    };
    let started = now_unix_u64();
    let generation = {
        let mut s = session(&state);
        let generation = s.generation + 1;
        *s = TrafficSession {
            watch: Some(Watch::new(os, started)),
            demo,
            watching: true,
            stopped: None,
            generation,
            revision: s.revision + 1,
        };
        generation
    };
    tracing::info!(demo, "traffic_start");
    let traffic = state.traffic.clone();
    let geo = state.geo.clone();
    let wiring = state.traffic_wiring.clone();
    std::thread::Builder::new()
        .name("traffic".to_owned())
        .spawn(move || {
            let begun = Instant::now();
            // Offline country database, opened on the first look (never at start).
            let geo =
                geo.get_or_init(|| vestige_connections::geo::Geo::bundled().map(Arc::new).ok());
            let locate = |ip| {
                if demo {
                    vestige_core::connections::demo_place(ip)
                } else {
                    geo.as_ref().and_then(|g| g.locate(ip))
                }
            };
            let mut tick = 0_u64;
            let current = || {
                traffic
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .generation
                    == generation
            };
            loop {
                // Stopped while asleep: no further reading.
                if !current() {
                    return;
                }
                let now = now_unix_u64();
                let sample = match reader.as_mut() {
                    Some(read) => read(now),
                    None => Ok(demo_sample(
                        os,
                        tick,
                        started + tick * vestige_core::traffic::SAMPLE_SECS,
                    )),
                };
                let mut s = traffic.lock().unwrap_or_else(PoisonError::into_inner);
                if s.generation != generation {
                    return;
                }
                match sample {
                    Ok(sample) => {
                        if let Some(w) = s.watch.as_mut() {
                            w.add(&sample, &locate);
                        }
                        s.revision += 1;
                    }
                    Err(_) => {
                        tracing::warn!("traffic: the connection table could not be read");
                        s.watching = false;
                        s.stopped = Some(TrafficStop::Unavailable);
                        s.watch = None;
                        s.revision += 1;
                        return;
                    }
                }
                if begun.elapsed() >= wiring.limit {
                    tracing::info!(readings = tick + 1, "traffic: time limit");
                    s.watching = false;
                    s.stopped = Some(TrafficStop::TimeLimit);
                    s.watch = None;
                    s.revision += 1;
                    return;
                }
                drop(s);
                tick += 1;
                std::thread::sleep(wiring.every);
            }
        })
        .map_err(|_| IpcError::Internal)?;
    Ok(status(&state, u64::MAX))
}

/// "Stop", or the page closing: drops everything watched.
#[tauri::command]
pub(crate) fn traffic_stop(state: State<'_, AppState>) -> CmdResult<TrafficStatus> {
    tracing::info!("traffic_stop");
    stop(&state.traffic);
    Ok(status(&state, u64::MAX))
}

/// The state, with the view only when it changed since `since`.
#[tauri::command]
pub(crate) fn traffic_status(
    state: State<'_, AppState>,
    payload: TrafficSince,
) -> CmdResult<TrafficStatus> {
    Ok(status(&state, payload.revision))
}

fn status(state: &AppState, since: u64) -> TrafficStatus {
    let s = session(state);
    TrafficStatus {
        watching: s.watching,
        stopped: s.stopped,
        revision: s.revision,
        view: (s.revision != since)
            .then(|| {
                s.watch
                    .as_ref()
                    .map(|w| w.view(&state.known_programs, s.demo))
            })
            .flatten(),
    }
}
