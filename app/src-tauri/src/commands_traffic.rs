//! Traffic on My computer (`docs/design/traffic.md`). "Start watching" (a click only) starts one
//! thread that takes a reading every two seconds and adds it to a [`Watch`] in memory; the page
//! asks for the view while it is open. Stop, leaving My computer, demo mode, "Delete all my
//! data" or 60 minutes end it, and the watch is dropped. Nothing is sent or logged (logs say
//! counts only); this feature makes no network request. Nothing is saved either, unless the
//! user turned on an opt-in (design, section 3): then Stop, leaving and the time limit add the
//! day's summary and the program names (never in demo mode, never on Delete all).
//!
//! Expert mode (design, section 13): while watching, and only with the capture opt-in on, a
//! second thread runs `vestige_capture::run`, which loads the user's own capture library from
//! its standard path and unloads it when watching ends. Its counts (memory only) add bytes per
//! program on Windows, DNS names on servers and a summary. Demo mode feeds made-up packets
//! through the same parsers instead; it never loads the library.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tauri::State;
use vestige_capture::Tally;
use vestige_core::traffic::{CaptureLibrary, CaptureState, Sample, Watch, demo_days, demo_sample};
use vestige_ipc::{
    AppStatus, IpcError, SetDays, SetFlag, TrafficDays, TrafficSince, TrafficStatus, TrafficStop,
};
use vestige_session::store::SharedStorage;
use vestige_storage::SettingKey;

use crate::commands::{flag, now_unix_u64, save, status as app_status, storage_err, with_db};
use crate::state::AppState;

type CmdResult<T> = Result<T, IpcError>;

/// Takes readings until dropped (the real system in production).
pub(crate) type Reader =
    Box<dyn FnMut(u64) -> Result<Sample, vestige_connections::SnapshotError> + Send>;

/// Makes a [`Reader`] when watching starts (never before).
pub(crate) type TrafficSource =
    Arc<dyn Fn() -> Result<Reader, vestige_connections::SnapshotError> + Send + Sync>;

/// Runs packet capture into the tally until the flag is set (expert mode).
pub(crate) type CaptureSource = Arc<dyn Fn(&AtomicBool, &Mutex<Tally>) + Send + Sync>;

/// Where readings come from and how often (shorter in the flow tests).
#[derive(Clone)]
pub(crate) struct TrafficWiring {
    pub(crate) source: TrafficSource,
    pub(crate) capture: CaptureSource,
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
            // The user's own library, from its standard install path only.
            capture: Arc::new(
                |stop, tally| match vestige_connections::capture::library() {
                    Some((_, path)) => vestige_capture::run(&path, stop, tally),
                    None => lock(tally).set_state(CaptureState::NotLoaded),
                },
            ),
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
    /// Expert mode or demo mode: what capture counted, and the flag that ends the capture
    /// thread (which then unloads the library).
    capture: Option<Arc<Mutex<Tally>>>,
    capture_stop: Arc<AtomicBool>,
}

impl Drop for TrafficSession {
    /// However watching ends (Stop, leaving, demo mode, Delete all, time limit, a new start),
    /// the capture thread is told to stop.
    fn drop(&mut self) {
        self.capture_stop.store(true, Ordering::Relaxed);
    }
}

pub(crate) type Session = Arc<Mutex<TrafficSession>>;

fn lock(tally: &Mutex<Tally>) -> std::sync::MutexGuard<'_, Tally> {
    tally.lock().unwrap_or_else(PoisonError::into_inner)
}

fn session(state: &AppState) -> std::sync::MutexGuard<'_, TrafficSession> {
    state.traffic.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Ends watching and drops what was watched (Stop, leaving, demo mode, Delete all). Returns
/// a real watch (never a demo one) for the opt-ins; Delete all and demo mode ignore it.
pub(crate) fn stop(traffic: &Session) -> Option<Watch> {
    let mut s = traffic.lock().unwrap_or_else(PoisonError::into_inner);
    let mut next = TrafficSession::default();
    next.generation = s.generation + 1;
    next.revision = s.revision + 1;
    let mut old = std::mem::replace(&mut *s, next);
    let demo = old.demo;
    old.watch.take().filter(|_| !demo)
}

/// The opt-ins at the end of a real watch: today's summary and the program names. Each does
/// nothing while its switch is off. Called without the traffic lock held.
fn keep(storage: &SharedStorage, watch: &Watch) {
    let storage = vestige_session::store::lock(storage);
    let Some(db) = storage.db.as_ref() else {
        return;
    };
    let today = vestige_session::clock::today_utc();
    if let Err(err) = vestige_session::traffic::save_day(db, &today, &watch.day_programs()) {
        tracing::warn!(error = %err, "traffic: the day's summary could not be saved");
    }
    if let Err(err) = vestige_session::traffic::remember(db, &watch.program_names()) {
        tracing::warn!(error = %err, "traffic: program names could not be saved");
    }
}

/// Ends the current watch, if any, and keeps what the opt-ins ask for (Stop, Start again,
/// closing Vestige).
pub(crate) fn stop_and_keep(state: &AppState) {
    if let Some(watch) = stop(&state.traffic) {
        keep(&state.storage, &watch);
    }
}

/// "Start watching". The page calls it only from a click (guard test).
#[tauri::command]
pub(crate) fn traffic_start(state: State<'_, AppState>) -> CmdResult<TrafficStatus> {
    // "Start again" while watching: the watch that ends is kept like at Stop.
    stop_and_keep(&state);
    let os = vestige_connections::current_os().ok_or(IpcError::Connections)?;
    let demo = with_db(&state, |db| Ok(flag(db, SettingKey::DemoMode))).unwrap_or(false);
    let mut reader: Option<Reader> = if demo {
        None
    } else {
        Some((state.traffic_wiring.source)().map_err(|_| IpcError::Connections)?)
    };
    // "First time on the internet" memory (opt-in; never in demo mode).
    let known = if demo {
        None
    } else {
        with_db(&state, |db| {
            Ok(vestige_session::traffic::known(db).ok().flatten())
        })
        .ok()
        .flatten()
    };
    // Expert mode: only with the opt-in on, never in demo mode (made-up packets there).
    let capture_on =
        !demo && with_db(&state, |db| Ok(flag(db, SettingKey::TrafficCapture))).unwrap_or(false);
    let tally = (demo || capture_on).then(|| {
        let mut t = Tally::new(demo);
        if demo {
            t.set_local(vestige_capture::recorded::local());
            t.set_state(CaptureState::Running);
        }
        Arc::new(Mutex::new(t))
    });
    let capture_stop = Arc::new(AtomicBool::new(false));
    let started = now_unix_u64();
    let generation = {
        let mut s = session(&state);
        let generation = s.generation + 1;
        let watch = Watch::new(os, started);
        *s = TrafficSession {
            watch: Some(match known {
                Some(names) => watch.remembering(names),
                None => watch,
            }),
            demo,
            watching: true,
            stopped: None,
            generation,
            revision: s.revision + 1,
            capture: tally.clone(),
            capture_stop: capture_stop.clone(),
        };
        generation
    };
    tracing::info!(demo, capture_on, "traffic_start");
    if let Some(tally) = tally.clone().filter(|_| capture_on) {
        let run = state.traffic_wiring.capture.clone();
        std::thread::Builder::new()
            .name("capture".to_owned())
            .spawn(move || {
                run(&capture_stop, &tally);
                tracing::info!("capture: stopped, library unloaded");
            })
            .map_err(|_| IpcError::Internal)?;
    }
    let traffic = state.traffic.clone();
    let geo = state.geo.clone();
    let wiring = state.traffic_wiring.clone();
    let storage = state.storage.clone();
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
                let mut sample = match reader.as_mut() {
                    Some(read) => read(now),
                    None => Ok(demo_sample(
                        os,
                        tick,
                        started + tick * vestige_core::traffic::SAMPLE_SECS,
                    )),
                };
                if let (Ok(sample), Some(tally)) = (sample.as_mut(), tally.as_ref()) {
                    let mut t = lock(tally);
                    if demo {
                        for f in vestige_capture::recorded::demo(sample, tick) {
                            t.add(f.link, &f.bytes);
                        }
                    }
                    t.fill(sample);
                }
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
                        s.capture_stop.store(true, Ordering::Relaxed);
                        s.stopped = Some(TrafficStop::Unavailable);
                        s.watch = None;
                        s.revision += 1;
                        return;
                    }
                }
                if begun.elapsed() >= wiring.limit {
                    tracing::info!(readings = tick + 1, "traffic: time limit");
                    s.watching = false;
                    s.capture_stop.store(true, Ordering::Relaxed);
                    s.stopped = Some(TrafficStop::TimeLimit);
                    let watch = s.watch.take();
                    s.revision += 1;
                    drop(s);
                    if let Some(watch) = watch.filter(|_| !demo) {
                        keep(&storage, &watch);
                    }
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
    stop_and_keep(&state);
    Ok(status(&state, u64::MAX))
}

/// Settings: keep a daily summary for 7, 30 or 90 days, or 0 = off (deletes every saved day).
#[tauri::command]
pub(crate) fn set_traffic_keep_days(
    state: State<'_, AppState>,
    payload: SetDays,
) -> CmdResult<AppStatus> {
    tracing::debug!(days = payload.days, "set_traffic_keep_days");
    with_db(&state, |db| {
        vestige_session::traffic::set_keep_days(
            db,
            payload.days,
            &vestige_session::clock::today_utc(),
        )
        .map_err(storage_err)
    })?;
    Ok(app_status(&state))
}

/// Settings: remember program names; off deletes them.
#[tauri::command]
pub(crate) fn set_traffic_remember(
    state: State<'_, AppState>,
    payload: SetFlag,
) -> CmdResult<AppStatus> {
    tracing::debug!(enabled = payload.enabled, "set_traffic_remember");
    with_db(&state, |db| {
        vestige_session::traffic::set_remember(db, payload.enabled).map_err(storage_err)
    })?;
    Ok(app_status(&state))
}

/// The saved days (made-up ones in demo mode).
#[tauri::command]
pub(crate) fn traffic_days(state: State<'_, AppState>) -> CmdResult<TrafficDays> {
    with_db(&state, |db| {
        if flag(db, SettingKey::DemoMode) {
            let os = vestige_connections::current_os().ok_or(IpcError::Connections)?;
            return Ok(TrafficDays {
                days: demo_days(os),
                demo: true,
            });
        }
        Ok(TrafficDays {
            days: vestige_session::traffic::saved_days(db).map_err(storage_err)?,
            demo: false,
        })
    })
}

/// Expert mode: the capture library the user installed, if any (file check only).
#[tauri::command]
pub(crate) fn capture_library() -> Option<CaptureLibrary> {
    vestige_connections::capture::installed()
}

/// Expert mode: the separate capture opt-in. Refused while no library is installed. Capture
/// itself starts only with "Start watching"; turning the opt-in off takes effect at the next
/// start (Stop ends the current capture).
#[tauri::command]
pub(crate) fn set_traffic_capture(
    state: State<'_, AppState>,
    payload: SetFlag,
) -> CmdResult<AppStatus> {
    tracing::debug!(enabled = payload.enabled, "set_traffic_capture");
    if payload.enabled && vestige_connections::capture::installed().is_none() {
        return Err(IpcError::Connections);
    }
    with_db(&state, |db| {
        save(db, SettingKey::TrafficCapture, &payload.enabled.to_string())
    })?;
    Ok(app_status(&state))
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
                s.watch.as_ref().map(|w| {
                    let mut view = w.view(&state.known_programs, s.demo);
                    if let Some(tally) = &s.capture {
                        lock(tally).annotate(&mut view);
                    }
                    view
                })
            })
            .flatten(),
    }
}
