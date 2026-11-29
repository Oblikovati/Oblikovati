// SPDX-License-Identifier: GPL-2.0-only
use super::WorkspaceArea;
use imgui::{Condition, Ui};

const SNAPSHOT_WIDTH: f32 = 220.;
const STORYBOARD_HEIGHT: f32 = 128.;

pub(super) fn draw(ui: &Ui, area: WorkspaceArea) {
    let snapshot_x = area.right - SNAPSHOT_WIDTH;
    fixed_panel(
        ui,
        "Snapshot Views",
        [snapshot_x, area.top],
        [SNAPSHOT_WIDTH, area.bottom - area.top],
        "No snapshots",
    );
    fixed_panel(
        ui,
        "Storyboard",
        [area.left, area.bottom - STORYBOARD_HEIGHT],
        [snapshot_x - area.left - 8., STORYBOARD_HEIGHT],
        "Storyboard1: no actions",
    );
}
fn fixed_panel(ui: &Ui, title: &str, position: [f32; 2], size: [f32; 2], empty: &str) {
    crate::widget_abi::window_geometry(ui, position, size, Condition::Always);
    ui.window(title)
        // `flags` replaces the flags set so far, so it comes first.
        .flags(imgui::WindowFlags::NO_DOCKING | imgui::WindowFlags::NO_FOCUS_ON_APPEARING)
        .movable(false)
        .resizable(false)
        .collapsible(false)
        .build(|| ui.text_disabled(empty));
}
