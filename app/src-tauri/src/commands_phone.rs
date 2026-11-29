//! Phone number commands. Everything is worked out on this computer from the bundled
//! libphonenumber data: no client, no request, nothing in the Network ledger. Numbers are
//! stored as E.164 in the encrypted database; the window gets masked numbers and facts, and the
//! full formats only when it asks for one number ("Show the full number").

use std::sync::atomic::Ordering;

use tauri::State;
use vestige_core::phone::{PhoneFormats, PhoneStep};
use vestige_ipc::{
    IpcError, PhoneOnce, PhonePayload, PhoneRef, PhoneResult, PhoneStepPayload, Profile,
};
use vestige_session::profile::{read, save, storage_err};
use vestige_storage::SettingKey;

use crate::commands::{flag, with_db};
use crate::state::AppState;

type CmdResult<T> = Result<T, IpcError>;

/// The demo number: NANPA's fiction range (555-01xx) in a real area code, never a real line.
pub(crate) const DEMO_PHONE: &str = "+15145550123";
/// Id of the demo number (no saved number has a negative id).
const DEMO_ID: i64 = -1;

#[tauri::command]
pub(crate) fn add_phone(state: State<'_, AppState>, payload: PhonePayload) -> CmdResult<Profile> {
    with_db(&state, |db| {
        vestige_session::profile::add_phone(db, &payload.phone)
    })
}

#[tauri::command]
pub(crate) fn remove_phone(state: State<'_, AppState>, payload: PhoneRef) -> CmdResult<Profile> {
    with_db(&state, |db| {
        vestige_session::profile::remove_phone(db, payload.id)
    })
}

fn results(state: &AppState) -> CmdResult<Vec<PhoneResult>> {
    with_db(state, |db| {
        if flag(db, SettingKey::DemoMode) {
            return Ok(vestige_phone::facts(DEMO_PHONE, false)
                .map(|facts| PhoneResult { id: DEMO_ID, facts })
                .into_iter()
                .collect());
        }
        vestige_session::profile::phone_results(db)
    })
}

/// Part of Home's Check: the facts of every saved number (demo: the demo number). Works in
/// offline mode too, since nothing is sent.
#[tauri::command]
pub(crate) fn check_phones(state: State<'_, AppState>) -> CmdResult<Vec<PhoneResult>> {
    tracing::info!("check_phones");
    let out = results(&state)?;
    state.phones_checked.store(true, Ordering::SeqCst);
    Ok(out)
}

/// The facts again (Home reopened), only once Home checked them in this session.
#[tauri::command]
pub(crate) fn phone_results(state: State<'_, AppState>) -> CmdResult<Vec<PhoneResult>> {
    if !state.phones_checked.load(Ordering::SeqCst) {
        return Ok(Vec::new());
    }
    results(&state)
}

#[tauri::command]
pub(crate) fn phone_formats(
    state: State<'_, AppState>,
    payload: PhoneRef,
) -> CmdResult<PhoneFormats> {
    if payload.id == DEMO_ID {
        return vestige_phone::formats(DEMO_PHONE).ok_or(IpcError::Internal);
    }
    with_db(&state, |db| {
        vestige_session::profile::phone_formats(db, payload.id)
    })
}

/// One number, worked out and forgotten: not saved, not in history, no score change.
#[tauri::command]
pub(crate) fn check_phone_once(payload: PhonePayload) -> CmdResult<PhoneOnce> {
    tracing::info!("check_phone_once");
    let parsed = vestige_phone::parse(&payload.phone).map_err(|_| IpcError::InvalidPhone)?;
    let facts = vestige_phone::facts(&parsed.e164, parsed.read_as_plus_one)
        .ok_or(IpcError::InvalidPhone)?;
    let formats = vestige_phone::formats(&parsed.e164).ok_or(IpcError::InvalidPhone)?;
    Ok(PhoneOnce { facts, formats })
}

/// The phone steps the user added, in [`PhoneStep::ALL`] order.
pub(crate) fn added_steps(value: Option<String>) -> Vec<PhoneStep> {
    let value = value.unwrap_or_default();
    PhoneStep::ALL
        .into_iter()
        .filter(|s| value.split(',').any(|i| i == s.id()))
        .collect()
}

/// "Add to my plan" on a phone result: saves the step id (never the number). Not in demo mode.
#[tauri::command]
pub(crate) fn add_phone_step(
    state: State<'_, AppState>,
    payload: PhoneStepPayload,
) -> CmdResult<()> {
    tracing::info!("add_phone_step");
    with_db(&state, |db| {
        if flag(db, SettingKey::DemoMode) {
            return Ok(());
        }
        let mut steps = added_steps(read(db, SettingKey::PlanPhoneSteps));
        steps.push(payload.step);
        let ids: Vec<&str> = PhoneStep::ALL
            .into_iter()
            .filter(|s| steps.contains(s))
            .map(PhoneStep::id)
            .collect();
        save(db, SettingKey::PlanPhoneSteps, &ids.join(","))?;
        // A new step: an older "done" mark for it must not hide it.
        db.set_step_resolved(&payload.step.key(), false, crate::clock::now_unix())
            .map_err(storage_err)
    })
}
