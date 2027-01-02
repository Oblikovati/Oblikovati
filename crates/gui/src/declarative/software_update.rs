// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `DockableWindow`-registered `Software Update` dialog and status-bar badge (`#4315`).

use super::DeclarativeGuiEvent;
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::{Condition, ProgressBar, Ui};

/// Canonical docked title & stable identity for the declarative Software Update window.
pub const DECLARATIVE_SOFTWARE_UPDATE_TITLE: &str = "Software Update###declarative-software-update";

/// Immutable UI view-model rendered by [`DeclarativeSoftwareUpdate`] and the status bar.
#[derive(Clone, Debug, PartialEq)]
pub struct SoftwareUpdateSnapshot {
    pub current_version: String,
    pub channel: String,
    pub origin_badge: String,
    pub package_manager_command: Option<String>,
    pub privileged_package_command: Option<String>,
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
            privileged_package_command: None,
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

    /// Returns whether the software update window is currently open.
    pub fn is_open(&self) -> bool {
        self.open.is_open()
    }

    /// Opens or closes the software update window.
    pub fn set_open(&mut self, open: bool) {
        self.open.set_open(open);
    }

    /// Returns the current software update snapshot.
    pub fn snapshot(&self) -> &SoftwareUpdateSnapshot {
        &self.snapshot
    }

    /// Replaces the current software update snapshot.
    pub fn set_snapshot(&mut self, snapshot: SoftwareUpdateSnapshot) {
        self.snapshot = snapshot;
    }

    /// Draw the Software Update window when open and emit declarative update events.
    pub fn draw(&mut self, ui: &Ui, events: &mut Vec<DeclarativeGuiEvent>) {
        if !self.open.is_open() {
            return;
        }
        let mut open = true;
        crate::widget_abi::window_size(ui, [440., 320.], Condition::FirstUseEver);
        Self::dockable_window(ui, DECLARATIVE_SOFTWARE_UPDATE_TITLE, &mut open).build(|| {
            draw_header(ui, &self.snapshot);
            draw_availability(ui, &self.snapshot);
            draw_actions(ui, &self.snapshot, events);
        });
        self.open.set_open(open);
    }
}

fn draw_header(ui: &Ui, snap: &SoftwareUpdateSnapshot) {
    ui.plain_text(format!("Current Version: {}", snap.current_version));
    ui.plain_text(format!("Channel: {}", snap.channel));
    ui.plain_text(format!("Install Origin: {}", snap.origin_badge));
    ui.separator();
    ui.plain_text_wrapped(&snap.status_detail);
}

fn draw_availability(ui: &Ui, snap: &SoftwareUpdateSnapshot) {
    if let Some(ver) = &snap.available_version {
        ui.plain_text(format!("Available Version: {ver}"));
    }
    if !snap.release_notes_summary.is_empty() {
        ui.plain_text_wrapped(&snap.release_notes_summary);
    }
    if let Some(progress) = snap.download_progress {
        draw_download_progress(ui, progress);
    }
    if let Some(cmd) = &snap.package_manager_command {
        ui.separator();
        ui.plain_text("Managed by system package manager:");
        ui.plain_text_wrapped(cmd);
    }
}

fn draw_download_progress(ui: &Ui, raw: f32) {
    let clamped = if raw.is_finite() {
        raw.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let overlay = format!("{:.0}%", clamped * 100.0);
    ProgressBar::new(clamped)
        .size([380.0, 20.0])
        .overlay_text(&overlay)
        .build(ui);
}

fn draw_actions(ui: &Ui, snap: &SoftwareUpdateSnapshot, events: &mut Vec<DeclarativeGuiEvent>) {
    ui.separator();
    if ui.push_button("Check for Updates") {
        events.push(DeclarativeGuiEvent::CheckForUpdates);
    }
    if snap.package_manager_command.is_some() {
        draw_package_manager_button(ui, snap, events);
        return;
    }
    draw_download_button(ui, snap, events);
    draw_apply_button(ui, snap, events);
}

fn draw_package_manager_button(
    ui: &Ui,
    snap: &SoftwareUpdateSnapshot,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    if snap.privileged_package_command.is_none() {
        return;
    }
    ui.same_line();
    if ui.push_button("Upgrade via System Package Manager") {
        events.push(DeclarativeGuiEvent::UpgradeViaPackageManager);
    }
}

fn draw_download_button(
    ui: &Ui,
    snap: &SoftwareUpdateSnapshot,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    if snap.available_version.is_none() || snap.ready_to_apply {
        return;
    }
    ui.same_line();
    if ui.push_button("Download Update") {
        events.push(DeclarativeGuiEvent::DownloadUpdate);
    }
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
        ui.plain_text_wrapped("Save all modified documents before restarting to upgrade.");
    }
    let label = if snap.has_unsaved_documents {
        "Save Documents Before Restart"
    } else {
        "Restart to Upgrade"
    };
    if ui.push_button(label) {
        events.push(DeclarativeGuiEvent::ApplyUpdateAndRestart);
    }
}
