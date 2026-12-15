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

pub(crate) fn record_dialog(ui: &imgui::Ui, title: &str) {
    record_current_window(ui, GuiAccessibleRole::Dialog, title);
}

pub(crate) fn record_button(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::Button, label, enabled);
}

pub(crate) fn record_checkbox(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::CheckBox, label, enabled);
}

pub(crate) fn record_input(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::TextInput, label, enabled);
}

pub(crate) fn record_list_item(ui: &imgui::Ui, label: &str, enabled: bool) {
    record_last_item(ui, GuiAccessibleRole::ListItem, label, enabled);
}

pub(crate) fn menu_item(ui: &imgui::Ui, label: &str) -> bool {
    let clicked = ui.menu_item(label);
    record_last_item(ui, GuiAccessibleRole::ListItem, label, true);
    clicked
}

pub(crate) fn menu_item_enabled(ui: &imgui::Ui, label: &str, enabled: bool) -> bool {
    let clicked = ui.menu_item_config(label).enabled(enabled).build();
    record_last_item(ui, GuiAccessibleRole::ListItem, label, enabled);
    clicked
}

pub(crate) fn menu_item_selected(ui: &imgui::Ui, label: &str, selected: bool) -> bool {
    let clicked = ui.menu_item_config(label).selected(selected).build();
    record_last_item(ui, GuiAccessibleRole::ListItem, label, true);
    clicked
}

pub(crate) fn menu_item_shortcut(
    ui: &imgui::Ui,
    label: &str,
    shortcut: &str,
    enabled: bool,
) -> bool {
    let clicked = ui
        .menu_item_config(label)
        .shortcut(shortcut)
        .enabled(enabled)
        .build();
    record_last_item(ui, GuiAccessibleRole::ListItem, label, enabled);
    clicked
}

pub(crate) fn button(ui: &imgui::Ui, label: &str, size: [f32; 2], enabled: bool) -> bool {
    let clicked = crate::widget_abi::button(ui, label, size);
    record_button(ui, label, enabled);
    clicked
}

pub(crate) fn checkbox(ui: &imgui::Ui, label: &str, value: &mut bool, enabled: bool) -> bool {
    let changed = ui.checkbox(label, value);
    record_checkbox(ui, label, enabled);
    changed
}

pub(crate) fn radio_button<T: Copy + PartialEq>(
    ui: &imgui::Ui,
    label: &str,
    value: &mut T,
    target: T,
    enabled: bool,
) -> bool {
    let changed = ui.radio_button(label, value, target);
    record_checkbox(ui, label, enabled);
    changed
}

pub(crate) fn radio_button_bool(ui: &imgui::Ui, label: &str, active: bool, enabled: bool) -> bool {
    let clicked = ui.radio_button_bool(label, active);
    record_checkbox(ui, label, enabled);
    clicked
}

pub(crate) fn combo_simple_string<T: AsRef<str>>(
    ui: &imgui::Ui,
    label: &str,
    current_item: &mut usize,
    items: &[T],
    enabled: bool,
) -> bool {
    let changed = ui.combo_simple_string(label, current_item, items);
    record_list_item(ui, label, enabled);
    changed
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

    fn drawing_frame_request(events: Vec<crate::GuiInputEvent>) -> GuiFrameRequest {
        let mut commands = GuiCommandState::default();
        commands.documents.push(oblikovati_api::wire::DocumentInfo {
            id: 1,
            name: "Drawing1.odd".into(),
            type_: "Drawing".into(),
            sub_type: String::new(),
            active: true,
            visible: true,
            dirty: false,
            express: false,
        });
        commands.document = Some(1);
        commands.document_type = Some(oblikovati_api::types::DOCUMENT_DRAWING);
        commands.browser = Some(crate::GuiModelBrowser {
            name: "Drawing1.odd".into(),
            kind: crate::GuiBrowserKind::Drawing,
            ..Default::default()
        });
        commands
            .drawing_documents
            .insert(1, oblikovati_model::drawing::DrawingDocument::new());
        GuiFrameRequest {
            extent: [1280, 800],
            events,
            commands,
            status: Some("Select first rectangle corner".into()),
            delta_seconds: 1.0 / 60.0,
            framebuffer_scale: [1.0, 1.0],
        }
    }

    fn click_bounds(
        engine: &mut GuiFrameEngine,
        bounds: [f32; 4],
        button: crate::GuiPointerButton,
    ) {
        let center = [(bounds[0] + bounds[2]) * 0.5, (bounds[1] + bounds[3]) * 0.5];
        let _ = engine
            .frame(&drawing_frame_request(vec![
                crate::GuiInputEvent::PointerMoved(center),
                crate::GuiInputEvent::PointerButton {
                    button,
                    pressed: true,
                },
            ]))
            .expect("press");
        let _ = engine
            .frame(&drawing_frame_request(vec![
                crate::GuiInputEvent::PointerButton {
                    button,
                    pressed: false,
                },
            ]))
            .expect("release");
    }

    #[test]
    fn drawing_sheet_context_menu_and_edit_sheet_dialog_emit_accessible_widgets() {
        let _lease = crate::test_context::acquire();
        let mut engine = GuiFrameEngine::new().expect("gui engine");
        let _ = engine.frame(&drawing_frame_request(Vec::new())).expect("f1");
        let out = engine.frame(&drawing_frame_request(Vec::new())).expect("f2");
        assert!(out.accessible_widgets.iter().any(|w| {
            w.role == GuiAccessibleRole::StatusBar && w.label == "Select first rectangle corner"
        }));
        let sheet = out
            .accessible_widgets
            .iter()
            .find(|w| w.role == GuiAccessibleRole::TreeItem && w.label.starts_with("Sheet:1"))
            .expect("Sheet:1 tree item");
        click_bounds(&mut engine, sheet.bounds, crate::GuiPointerButton::Right);
        let menu = engine.frame(&drawing_frame_request(Vec::new())).expect("f4");
        for (label, expected_enabled) in [
            ("Copy", true),
            ("Delete", false),
            ("Previous Sheet", false),
            ("Next Sheet", false),
            ("Activate", false),
            ("Base View", true),
            ("Create Sheet Format", true),
            ("Edit Sheet", true),
            ("Expand All Children", true),
            ("Collapse All Children", true),
        ] {
            let item = menu
                .accessible_widgets
                .iter()
                .find(|w| w.role == GuiAccessibleRole::ListItem && w.label == label)
                .unwrap_or_else(|| panic!("expected menu item {label}"));
            assert_eq!(item.enabled, expected_enabled, "enabled mismatch for {label}");
        }
        let edit_item = menu
            .accessible_widgets
            .iter()
            .find(|w| w.role == GuiAccessibleRole::ListItem && w.label == "Edit Sheet")
            .expect("Edit Sheet menu item");
        click_bounds(&mut engine, edit_item.bounds, crate::GuiPointerButton::Left);
        let _ = engine.frame(&drawing_frame_request(Vec::new())).expect("f6");
        let dlg = engine.frame(&drawing_frame_request(Vec::new())).expect("f7");
        for (role, label) in [
            (GuiAccessibleRole::Dialog, "Edit Sheet"),
            (GuiAccessibleRole::TextInput, "Name"),
            (GuiAccessibleRole::CheckBox, "Exclude from count"),
            (GuiAccessibleRole::Button, "OK"),
            (GuiAccessibleRole::Button, "Cancel"),
        ] {
            assert!(
                dlg.accessible_widgets
                    .iter()
                    .any(|w| w.role == role && w.label == label && w.enabled),
                "expected {role:?} {label} in Edit Sheet dialog"
            );
        }
    }
}
