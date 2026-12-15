// SPDX-License-Identifier: GPL-2.0-only
//! Semantics, rendered widget bounds, and actions for GUI accessibility (#4301).

use std::cell::RefCell;

/// Semantic role for a rendered GUI widget exposed to AccessKit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuiAccessibleRole {
    Button,
    Tab,
    TreeItem,
    Dialog,
    StaticText,
    TextInput,
    CheckBox,
    ListItem,
    StatusBar,
    Toolbar,
}

/// Real rendered widget rectangle captured during [`crate::GuiFrameEngine::frame`].
#[derive(Clone, Debug, PartialEq)]
pub struct GuiAccessibleWidget {
    pub role: GuiAccessibleRole,
    pub label: String,
    pub bounds: [f32; 4],
    pub enabled: bool,
    pub focused: bool,
}

thread_local! {
    static FRAME_WIDGETS: RefCell<Option<Vec<GuiAccessibleWidget>>> = const { RefCell::new(None) };
}

/// Frame-scoped RAII guard capturing rendered ImGui widget bounds for one frame.
pub(crate) struct AccessibleCaptureGuard {
    active: bool,
}

impl Drop for AccessibleCaptureGuard {
    fn drop(&mut self) {
        if self.active {
            FRAME_WIDGETS.with(|slot| {
                *slot.borrow_mut() = None;
            });
        }
    }
}

pub(crate) fn begin_frame_capture() -> AccessibleCaptureGuard {
    FRAME_WIDGETS.with(|slot| {
        *slot.borrow_mut() = Some(Vec::with_capacity(64));
    });
    AccessibleCaptureGuard { active: true }
}

pub(crate) fn finish_frame_capture(
    mut guard: AccessibleCaptureGuard,
    scale: [f32; 2],
) -> Vec<GuiAccessibleWidget> {
    guard.active = false;
    let mut widgets = FRAME_WIDGETS
        .with(|slot| slot.borrow_mut().take())
        .unwrap_or_default();
    for widget in &mut widgets {
        scale_bounds(&mut widget.bounds, scale);
    }
    widgets
}

pub(crate) fn record_widget(
    role: GuiAccessibleRole,
    label: &str,
    bounds: [f32; 4],
    enabled: bool,
    focused: bool,
) {
    let clean = strip_imgui_id(label).trim();
    if clean.is_empty() || bounds[2] <= bounds[0] || bounds[3] <= bounds[1] {
        return;
    }
    FRAME_WIDGETS.with(|slot| {
        if let Some(widgets) = slot.borrow_mut().as_mut() {
            widgets.push(GuiAccessibleWidget {
                role,
                label: clean.to_owned(),
                bounds,
                enabled,
                focused,
            });
        }
    });
}

pub(crate) fn record_last_item(
    ui: &imgui::Ui,
    role: GuiAccessibleRole,
    label: &str,
    enabled: bool,
) {
    let min = ui.item_rect_min();
    let max = ui.item_rect_max();
    record_widget(
        role,
        label,
        [min[0], min[1], max[0], max[1]],
        enabled,
        ui.is_item_focused(),
    );
}

pub(crate) fn record_tree_item(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::TreeItem, label, enabled);
}

pub(crate) fn record_current_window(ui: &imgui::Ui, role: GuiAccessibleRole, label: &str) {
    let pos = ui.window_pos();
    let size = ui.window_size();
    record_widget(
        role,
        label,
        [pos[0], pos[1], pos[0] + size[0], pos[1] + size[1]],
        true,
        ui.is_window_focused(),
    );
}

fn strip_imgui_id(label: &str) -> &str {
    label.split("##").next().unwrap_or(label)
}

fn scale_bounds(bounds: &mut [f32; 4], scale: [f32; 2]) {
    bounds[0] *= scale[0];
    bounds[1] *= scale[1];
    bounds[2] *= scale[0];
    bounds[3] *= scale[1];
}

/// A choice in the active guarded-close prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiClosePromptChoice {
    ContinueSketch,
    Save,
    Discard,
    Cancel,
}

/// One visible prompt button and its framebuffer bounds.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiClosePromptButton {
    pub label: &'static str,
    pub choice: GuiClosePromptChoice,
    pub bounds: [f32; 4],
    pub focused: bool,
}

/// The current guarded-close prompt as drawn by the GUI.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiClosePrompt {
    pub title: &'static str,
    pub message: String,
    pub bounds: [f32; 4],
    pub buttons: Vec<GuiClosePromptButton>,
}

/// A visible application-frame or close-prompt control that can receive keyboard focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiAccessibleFocus {
    Frame(usize),
    ClosePrompt(GuiClosePromptChoice),
}

pub(crate) fn focused_activation(ui: &imgui::Ui) -> bool {
    let io = ui.io();
    ui.is_item_focused()
        && !io.key_ctrl
        && !io.key_alt
        && !io.key_super
        && (ui.is_key_pressed_no_repeat(imgui::Key::Enter)
            || ui.is_key_pressed_no_repeat(imgui::Key::Space))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GuiCommandState, GuiFrameEngine, GuiFrameRequest};
    use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
    use oblikovati_foundation::Dimension;

    #[test]
    fn frame_emits_real_bounds_for_ribbon_tabs_status_and_property_panel() {
        let _lease = crate::test_context::acquire();
        let mut engine = GuiFrameEngine::new().expect("gui engine");
        let mut spec = PropertyPanelSpec::new("Part.Extrude", "Extrude");
        spec.sections.push(PanelSection {
            id: "main".into(),
            title: "Shape".into(),
            collapsed: false,
            controls: vec![PanelControlSpec::QuantityInput {
                id: "distance".into(),
                label: "Distance".into(),
                dimension: Dimension::Length,
                expression: "10 mm".into(),
                parameter_menu: false,
            }],
        });
        engine.open_property_panel(spec);
        let mut commands = GuiCommandState::default();
        commands.documents.push(oblikovati_api::wire::DocumentInfo {
            id: 1,
            name: "Part1.opd".into(),
            type_: "Part".into(),
            sub_type: String::new(),
            active: true,
            visible: true,
            dirty: false,
            express: false,
        });
        commands.document = Some(1);
        let request = GuiFrameRequest {
            extent: [1280, 800],
            events: Vec::new(),
            commands,
            status: Some("Ready".into()),
            delta_seconds: 1.0 / 60.0,
            framebuffer_scale: [1.0, 1.0],
        };
        let _ = engine.frame(&request).expect("warm-up frame");
        let output = engine.frame(&request).expect("second frame");
        let widgets = &output.accessible_widgets;
        assert!(
            widgets
                .iter()
                .any(|w| w.role == GuiAccessibleRole::Toolbar && w.label == "Ribbon"),
            "expected Ribbon toolbar widget, got {widgets:?}"
        );
        assert!(
            widgets
                .iter()
                .any(|w| w.role == GuiAccessibleRole::Tab && w.label == "Part1.opd"),
            "expected Part1.opd tab widget"
        );
        assert!(
            widgets
                .iter()
                .any(|w| w.role == GuiAccessibleRole::StatusBar && w.label == "Ready"),
            "expected Ready status bar widget"
        );
        assert!(
            widgets
                .iter()
                .any(|w| w.role == GuiAccessibleRole::Dialog && w.label == "Extrude"),
            "expected Extrude dialog widget"
        );
        assert!(
            widgets
                .iter()
                .any(|w| w.role == GuiAccessibleRole::Button && w.label == "OK"),
            "expected OK button widget"
        );
        assert!(
            widgets
                .iter()
                .any(|w| w.role == GuiAccessibleRole::Button && w.label == "Cancel"),
            "expected Cancel button widget"
        );
        for widget in widgets {
            assert!(
                widget.bounds[2] > widget.bounds[0] && widget.bounds[3] > widget.bounds[1],
                "expected positive bounds for {widget:?}"
            );
        }
    }
}
