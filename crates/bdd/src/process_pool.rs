// SPDX-License-Identifier: GPL-2.0-only
//! Thread-local live `AppProcess` reuse pool for high-throughput black-box BDD execution.
//!
//! Between scenarios, every open document is closed (`documents.close` with `force: true`)
//! and any active interactive command is cancelled (`commands.execute("Tool.Cancel")`, the
//! command that Escape runs) over the public wire API so each scenario starts on a clean, already-mapped live native window.

use crate::{
    driver::{AppProcess, LaunchMode},
    input::OsWindowInfo,
};
use oblikovati_api::wire::{CloseDocumentArgs, ExecuteCommandArgs};
use std::cell::RefCell;

const CANCEL_COMMAND_ID: &str = "Tool.Cancel";

struct PooledApp {
    process: AppProcess,
    window: Option<OsWindowInfo>,
}

thread_local! {
    static POOLED_APP: RefCell<Option<PooledApp>> = const { RefCell::new(None) };
}

/// Take a healthy, cleaned live [`AppProcess`] from the thread-local pool if available.
pub(crate) fn take_reusable(mode: LaunchMode) -> Option<(AppProcess, Option<OsWindowInfo>)> {
    if force_fresh_process() {
        return None;
    }
    let pooled = POOLED_APP.with(|slot| slot.borrow_mut().take())?;
    if pooled.process.mode() != mode {
        return None;
    }
    if reset_live_process(&pooled.process).is_err() {
        return None;
    }
    Some((pooled.process, pooled.window))
}

/// Return a live [`AppProcess`] to the thread-local pool after cleaning open documents.
pub(crate) fn park_reusable(mut process: AppProcess, window: Option<OsWindowInfo>) {
    // A dialog that a scenario leaves open covers the window of the next one.
    let reusable = reset_live_process(&process).and_then(|()| refuse_open_dialog(&process));
    if force_fresh_process() || reusable.is_err() {
        process.shutdown();
        return;
    }
    POOLED_APP.with(|slot| {
        if let Some(mut old) = slot.borrow_mut().replace(PooledApp { process, window }) {
            old.process.shutdown();
        }
    });
}

/// Close the process that waits in the pool, so that only one window can take the native input.
pub(crate) fn discard_parked() {
    let parked = POOLED_APP.with(|slot| slot.borrow_mut().take());
    if let Some(mut app) = parked {
        app.process.shutdown();
    }
}

fn refuse_open_dialog(process: &AppProcess) -> Result<(), String> {
    let nodes = crate::a11y::query_accessible_widgets(process.pid())?;
    match nodes.iter().find(|node| node.role == "dialog") {
        Some(dialog) => Err(format!("expected no open dialog, got {:?}", dialog.name)),
        None => Ok(()),
    }
}

fn force_fresh_process() -> bool {
    std::env::var("OBK_BDD_FRESH_PROCESS")
        .ok()
        .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"))
}

fn reset_live_process(proc: &AppProcess) -> Result<(), String> {
    let client = proc.client();
    let _ = client
        .application()
        .api_version()
        .map_err(|e| e.to_string())?;
    // Submitting "Cancel" as a command line left `unknown command "Cancel"` in the status text
    // of the next scenario; a failed cancel must discard the process, not leak its state.
    client
        .commands()
        .execute(&ExecuteCommandArgs {
            id: CANCEL_COMMAND_ID.into(),
        })
        .map_err(|e| format!("cancel active command {CANCEL_COMMAND_ID:?}: {e}"))?;
    let listed = client.documents().list().map_err(|e| e.to_string())?;
    for doc in listed.documents.unwrap_or_default() {
        let _ = client.documents().close(&CloseDocumentArgs {
            id: doc.id,
            force: true,
        });
    }
    Ok(())
}
