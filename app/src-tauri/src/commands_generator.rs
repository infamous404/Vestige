//! Password generator commands. The password is made here with the operating system's secure
//! random generator, handed to the window once, and never saved, logged or kept: only the
//! options (length and character kinds) are remembered.

use std::sync::atomic::Ordering;

use secrecy::SecretString;
use tauri::{AppHandle, Runtime, State};
use vestige_core::generator::{GenerateError, GeneratorOptions, generate};
use vestige_core::scan::PasswordOutcome;
use vestige_ipc::{CLIPBOARD_CLEAR_SECS, CopyResult, GeneratedPassword, IpcError, ScanRequest};
use vestige_storage::SettingKey;

use crate::commands::{flag, save, with_db};
use crate::state::AppState;
use vestige_session::profile::consent_current;

type CmdResult<T> = Result<T, IpcError>;

/// Makes a password with these options and remembers the options (never the password).
#[tauri::command]
pub(crate) fn generate_password(
    state: State<'_, AppState>,
    payload: GeneratorOptions,
) -> CmdResult<GeneratedPassword> {
    let options = payload.normalized();
    tracing::info!("generate_password");
    if let Ok(json) = serde_json::to_string(&options)
        && with_db(&state, |db| save(db, SettingKey::GeneratorOptions, &json)).is_err()
    {
        tracing::warn!("generator options not saved");
    }
    let mut password = generate(&options, &mut |buf| {
        getrandom::fill(buf).map_err(|_| GenerateError::Random)
    })
    .map_err(|_| IpcError::Internal)?;
    Ok(GeneratedPassword {
        // Moves the text out; the emptied wrapper is wiped on drop.
        password: std::mem::take(&mut *password),
    })
}

/// A password the generator could have made: length 8–128, only its characters. Anything else
/// from the window is refused, so this command cannot be used to place arbitrary text.
fn is_generated(text: &str) -> bool {
    let all = GeneratorOptions {
        upper: true,
        digits: true,
        symbols: true,
        avoid_look_alikes: false,
        ..GeneratorOptions::default()
    }
    .alphabet();
    let len = text.len();
    (usize::from(vestige_core::generator::MIN_LENGTH)
        ..=usize::from(vestige_core::generator::MAX_LENGTH))
        .contains(&len)
        && text.bytes().all(|b| all.contains(&b))
}

/// Copies the password to the clipboard and clears it after [`CLIPBOARD_CLEAR_SECS`] if the
/// clipboard still holds this copy. Runs on the main thread (synchronous command), as the
/// Windows clipboard requires.
#[tauri::command]
pub(crate) fn copy_password<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    payload: GeneratedPassword,
) -> CmdResult<CopyResult> {
    tracing::info!("copy_password");
    if !is_generated(&payload.password) {
        return Err(IpcError::Internal);
    }
    state.clipboard.copy(&payload.password).map_err(|_| {
        tracing::warn!("clipboard unavailable");
        IpcError::Clipboard
    })?;
    // Only the latest copy's timer clears; an older timer finds a newer number and stops.
    let number = state.clipboard_copies.fetch_add(1, Ordering::SeqCst) + 1;
    let copies = state.clipboard_copies.clone();
    let clipboard = state.clipboard.clone();
    let delay = state.clipboard_clear_after;
    std::thread::spawn(move || {
        std::thread::sleep(delay);
        if copies.load(Ordering::SeqCst) != number {
            return;
        }
        let result = app.run_on_main_thread(move || match clipboard.clear_if_ours() {
            Ok(true) => tracing::info!("clipboard cleared"),
            Ok(false) => tracing::info!("clipboard changed since the copy; left alone"),
            Err(_) => tracing::warn!("clipboard could not be cleared"),
        });
        if result.is_err() {
            tracing::warn!("clipboard clear not scheduled");
        }
    });
    Ok(CopyResult {
        clear_after_secs: CLIPBOARD_CLEAR_SECS,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_generator_output_can_be_copied() {
        assert!(is_generated("abcDEF123!#$xyz_"));
        assert!(!is_generated("short1!"));
        assert!(!is_generated(&"a".repeat(129)));
        assert!(!is_generated("has a space in it"));
        assert!(!is_generated("quote\"inside-it"));
        assert!(!is_generated("accentéééééé"));
    }
}

/// "Is my password safe?": one password through Pwned Passwords, k-anonymity (only the first 5
/// characters of its SHA-1 leave the computer). The answer shows on the Password maker only: never
/// saved, never in the history, never scored. In demo mode, the demo answer and no request.
#[tauri::command]
pub(crate) async fn check_password(
    state: State<'_, AppState>,
    mut payload: ScanRequest,
) -> CmdResult<PasswordOutcome> {
    // The password becomes a secret immediately; the payload wipes any copy it still holds.
    let password = payload
        .password
        .take()
        .filter(|p| !p.is_empty())
        .map(SecretString::from);
    drop(payload);
    let Some(password) = password else {
        return Err(IpcError::Internal);
    };
    let (demo, consent) = with_db(&state, |db| {
        Ok((flag(db, SettingKey::DemoMode), consent_current(db)))
    })?;
    if demo {
        return Ok(PasswordOutcome::Checked { times_seen: 0 });
    }
    if !consent {
        return Err(IpcError::ConsentRequired);
    }
    tracing::info!("check_password");
    let client = state.client.clone().ok_or(IpcError::Internal)?;
    let pwned = state.pwned_passwords(client);
    let outcome = vestige_providers::scan::check_password(&pwned, &state.offline, &password).await;
    *state
        .last_password_seen
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = match outcome {
        PasswordOutcome::Checked { times_seen } if times_seen > 0 => Some(times_seen),
        _ => None,
    };
    Ok(outcome)
}

/// "Add to my plan": the last password the Password maker found in leaks becomes the plan step
/// "Change this password everywhere you use it". Only its count is saved, never the password;
/// refused when no leaked password was just checked (the window cannot invent one).
#[tauri::command]
pub(crate) fn add_password_step(state: State<'_, AppState>) -> CmdResult<()> {
    let seen = state
        .last_password_seen
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .ok_or(IpcError::Internal)?;
    tracing::info!("add_password_step");
    with_db(&state, |db| {
        save(db, SettingKey::PlanPasswordStep, &seen.to_string())?;
        // A new step: an older "done" mark for it must not hide it.
        db.set_step_resolved(
            crate::commands::ADDED_PASSWORD_STEP,
            false,
            crate::clock::now_unix(),
        )
        .map_err(vestige_session::profile::storage_err)
    })
}
