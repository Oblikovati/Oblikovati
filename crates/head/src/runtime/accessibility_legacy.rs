// SPDX-License-Identifier: GPL-2.0-only
//! Fallback UI accessibility collector for `DesktopRuntime` before its first rendered
//! `GuiFrameOutput` widget list is available (#4301).

use super::accessibility_ui::UiNodeCollector;
use crate::accessibility::frame::UiAccessibleNode;
use accesskit::Role;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_gui::{BrowserFeatureRow, GuiFrameEngine};

const BROWSER_LEFT: f64 = 8.0;
const BROWSER_RIGHT: f64 = 240.0;
const BROWSER_TOP: f64 = 96.0;
const ROW_HEIGHT: f64 = 22.0;

/// Extract fallback UI controls for `DesktopRuntime` before its first `step_frame` render.
pub(crate) fn collect_runtime_fallback_nodes(
    shell: &GuiFrameEngine,
    browser_rows: &[BrowserFeatureRow],
    status_message: &str,
    extent: [u32; 2],
) -> Vec<UiAccessibleNode> {
    let mut out = UiNodeCollector::new();
    let width = f64::from(extent[0].max(1));
    let height = f64::from(extent[1].max(64));
    if let Some(spec) = shell.property_panel().active_spec() {
        push_property_panel_nodes(&mut out, spec, width);
    }
    if shell.command_window().is_open() {
        out.push(
            "Command Window",
            Role::TextInput,
            [8.0, height - 64.0, width - 8.0, height - 28.0],
        );
    }
    push_runtime_browser_rows(&mut out, browser_rows);
    out.push(
        status_message,
        Role::Status,
        [8.0, height - 24.0, width - 8.0, height],
    );
    out.finish()
}

fn push_property_panel_nodes(
    out: &mut UiNodeCollector,
    spec: &PropertyPanelSpec,
    window_width: f64,
) {
    let right = 320.0_f64.min(window_width);
    out.push(&spec.title, Role::Dialog, [8.0, 64.0, right, 420.0]);
    let mut y = 96.0;
    for control in spec.sections.iter().flat_map(|s| &s.controls) {
        let (label, role) = panel_control_summary(control);
        out.push(label, role, [16.0, y, right - 16.0, y + ROW_HEIGHT]);
        y += ROW_HEIGHT + 4.0;
    }
    out.push("OK", Role::Button, [16.0, y, 96.0, y + 26.0]);
    out.push("Cancel", Role::Button, [104.0, y, 184.0, y + 26.0]);
}

fn panel_control_summary(control: &PanelControlSpec) -> (&str, Role) {
    match control {
        PanelControlSpec::Selector { label, .. } | PanelControlSpec::Button { label, .. } => {
            (label, Role::Button)
        }
        PanelControlSpec::QuantityInput { label, .. }
        | PanelControlSpec::TextInput { label, .. } => (label, Role::TextInput),
        PanelControlSpec::EnumChoice { label, .. } => (label, Role::ComboBox),
        PanelControlSpec::Toggle { label, .. } => (label, Role::CheckBox),
        PanelControlSpec::CustomView { label, .. } => (label, Role::GenericContainer),
        PanelControlSpec::Note { text, .. } => (text, Role::Label),
        PanelControlSpec::Table { id, .. } => (id, Role::Table),
    }
}

fn push_runtime_browser_rows(out: &mut UiNodeCollector, rows: &[BrowserFeatureRow]) {
    let mut y = BROWSER_TOP;
    for row in rows {
        out.push(
            &row.name,
            Role::TreeItem,
            [BROWSER_LEFT, y, BROWSER_RIGHT, y + ROW_HEIGHT],
        );
        y += ROW_HEIGHT + 2.0;
    }
}
