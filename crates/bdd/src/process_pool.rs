// SPDX-License-Identifier: GPL-2.0-only
//! Thread-local live `AppProcess` reuse pool for high-throughput black-box BDD execution.
//!
//! Between scenarios, every open document is closed (`documents.close` with `force: true`)
//! and any active interactive command is cancelled (`commandLine.submit("Cancel")`) over the
//! public wire API so each scenario starts on a clean, already-mapped live native window.

use crate::{
    driver::{AppProcess, LaunchMode},
    input::OsWindowInfo,
};
use oblikovati_api::wire::{CloseDocumentArgs, METHOD_COMMAND_LINE_SUBMIT, SubmitCommandLineArgs};
use std::cell::RefCell;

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
    if force_fresh_process() || reset_live_process(&process).is_err() {
        process.shutdown();
        return;
    }
    POOLED_APP.with(|slot| {
        if let Some(mut old) = slot.borrow_mut().replace(PooledApp { process, window }) {
            old.process.shutdown();
        }
    });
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
    let cancel_raw = serde_json::to_vec(&SubmitCommandLineArgs {
        line: "Cancel".into(),
    })
    .map_err(|e| e.to_string())?;
    let _ = proc.call_wire(METHOD_COMMAND_LINE_SUBMIT, &cancel_raw);
    let listed = client.documents().list().map_err(|e| e.to_string())?;
    for doc in listed.documents.unwrap_or_default() {
        let _ = client.documents().close(&CloseDocumentArgs {
            id: doc.id,
            force: true,
        });
    }
    Ok(())
}
