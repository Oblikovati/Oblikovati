// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `DockableWindow`-registered `Software Update` dialog and status-bar badge (`#4315`).

use super::DeclarativeGuiEvent;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::{Condition, Ui};

/// Canonical docked title & stable identity for the declarative Software Update window.
pub const DECLARATIVE_SOFTWARE_UPDATE_TITLE: &str = "Software Update###declarative-software-update";

/// Immutable UI view-model rendered by [`DeclarativeSoftwareUpdate`] and the status bar.
#[derive(Clone, Debug, PartialEq)]
pub struct SoftwareUpdateSnapshot {
    pub current_version: String,
    pub channel: String,
    pub origin_badge: String,
    pub package_manager_command: Option<String>,
    pub available_version: Option<String>,
    pub release_notes_summary: String,
    pub download_progress: Option<f32>,
    pub ready_to_apply: bool,
    pub has_unsaved_documents: bool,
    pub status_detail: String,
}

impl Default for SoftwareUpdateSnapshot {
    fn default() -> Self {
        Self {
            current_version: "0.0.0.0".into(),
            channel: "stable".into(),
            origin_badge: "Standalone".into(),
            package_manager_command: None,
            available_version: None,
            release_notes_summary: String::new(),
            download_progress: None,
            ready_to_apply: false,
            has_unsaved_documents: false,
            status_detail: "Up to date".into(),
        }
    }
}

impl SoftwareUpdateSnapshot {
    /// Return the subtle status-bar badge text (`"Update vX.Y.Z available"`) when an update exists.
    pub fn status_bar_badge(&self) -> Option<String> {
        self.available_version
            .as_deref()
            .filter(|v| !v.is_empty())
            .map(|ver| format!("Update v{ver} available"))
    }
}

/// Dockable Software Update dialog showing origin badge, progress bar, and restart handoff.
#[derive(Default)]
pub struct DeclarativeSoftwareUpdate {
    open: DockableState,
    snapshot: SoftwareUpdateSnapshot,
}

impl DockableWindow for DeclarativeSoftwareUpdate {}

impl DeclarativeSoftwareUpdate {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(DECLARATIVE_SOFTWARE_UPDATE_TITLE, &self.open)
    }

    pub fn is_open(&self) -> bool {
        self.open.is_open()
    }

    pub fn set_open(&mut self, open: bool) {
        self.open.set_open(open);
    }

    pub fn snapshot(&self) -> &SoftwareUpdateSnapshot {
        &self.snapshot
    }

    pub fn set_snapshot(&mut self, snapshot: SoftwareUpdateSnapshot) {
        self.snapshot = snapshot;
    }

    /// Draw the Software Update window when open and emit declarative update events.
    pub fn draw(&mut self, ui: &Ui, events: &mut Vec<DeclarativeGuiEvent>) {
        if !self.open.is_open() {
            return;
        }
        let mut open = true;
        crate::widget_abi::window_size(ui, [420., 300.], Condition::FirstUseEver);
        Self::dockable_window(ui, DECLARATIVE_SOFTWARE_UPDATE_TITLE, &mut open).build(|| {
            draw_header(ui, &self.snapshot);
            draw_availability(ui, &self.snapshot);
            draw_actions(ui, &self.snapshot, events);
        });
        self.open.set_open(open);
    }
}

fn draw_header(ui: &Ui, snap: &SoftwareUpdateSnapshot) {
    ui.text(format!("Current Version: {}", snap.current_version));
    ui.text(format!("Channel: {}", snap.channel));
    ui.text(format!("Install Origin: {}", snap.origin_badge));
    ui.separator();
    ui.text_wrapped(&snap.status_detail);
}

fn draw_availability(ui: &Ui, snap: &SoftwareUpdateSnapshot) {
    if let Some(ver) = &snap.available_version {
        ui.text(format!("Available Version: {ver}"));
    }
    if !snap.release_notes_summary.is_empty() {
        ui.text_wrapped(&snap.release_notes_summary);
    }
    if let Some(progress) = snap.download_progress {
        ui.text(format!(
            "Download Progress: {:.0}%",
            progress.clamp(0.0, 1.0) * 100.0
        ));
    }
    if let Some(cmd) = &snap.package_manager_command {
        ui.separator();
        ui.text("Managed by system package manager:");
        ui.text_wrapped(cmd);
    }
}

fn draw_actions(ui: &Ui, snap: &SoftwareUpdateSnapshot, events: &mut Vec<DeclarativeGuiEvent>) {
    ui.separator();
    if ui.button("Check for Updates") {
        events.push(DeclarativeGuiEvent::CheckForUpdates);
    }
    if snap.package_manager_command.is_some() {
        return;
    }
    if snap.available_version.is_some() && !snap.ready_to_apply {
        ui.same_line();
        if ui.button("Download Update") {
            events.push(DeclarativeGuiEvent::DownloadUpdate);
        }
    }
    draw_apply_button(ui, snap, events);
}

fn draw_apply_button(
    ui: &Ui,
    snap: &SoftwareUpdateSnapshot,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    if !snap.ready_to_apply {
        return;
    }
    if snap.has_unsaved_documents {
        ui.text_wrapped("Unsaved documents will be saved before restarting to upgrade.");
    }
    let label = if snap.has_unsaved_documents {
        "Save & Restart to Upgrade"
    } else {
        "Restart to Upgrade"
    };
    if ui.button(label) {
        events.push(DeclarativeGuiEvent::ApplyUpdateAndRestart);
    }
}
