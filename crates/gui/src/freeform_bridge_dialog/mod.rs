// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Bridge (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::{StyleColor, Ui};
pub use types::{
    GuiFreeformBridgeAction, GuiFreeformBridgeSide, GuiFreeformBridgeState, format_twists,
    parse_twists,
};

const WINDOW_TITLE: &str = "Bridge";

#[derive(Default)]
pub(crate) struct FreeformBridgeDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    active_side: GuiFreeformBridgeSide,
    faces: u32,
    twists_text: String,
    flip_direction: bool,
    presets_shown: bool,
}

impl DockableWindow for FreeformBridgeDialog {}

impl FreeformBridgeDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock)
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(self.active_side.status_prompt())
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.active_side = GuiFreeformBridgeSide::Side1;
        self.faces = 2;
        self.twists_text = format_twists(0.0);
        self.flip_direction = false;
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::Bridge(
            GuiFreeformBridgeAction::Begin,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Bridge(
                GuiFreeformBridgeAction::Cancel,
            )));
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_none() {
            return;
        }
        if self.document != state.document || state.authoring != GuiAuthoringContext::Freeform {
            self.close(actions);
            return;
        }
        let bridge = state
            .freeform_bridge
            .as_ref()
            .filter(|b| b.active)
            .cloned()
            .unwrap_or_default();
        self.active_side = bridge.active_side;

        let height = if bridge.preview_valid {
            286.0_f32
        } else {
            244.0_f32
        }
        .min((area.bottom - area.top) - 12.0)
        .max(210.0);
        widget_abi::fit_viewport_properties(ui, WINDOW_TITLE, area, [276.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        let mut accepted = false;
        let mut cancelled = false;

        Self::dockable_window(ui, WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                WINDOW_TITLE,
                "##freeform-bridge-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_side_selectors(ui, &bridge, actions);
            ui.separator();
            self.draw_parameters(ui, actions);
            if bridge.preview_valid {
                ui.separator();
                self.draw_preview_controls(ui);
            }
            ui.separator();
            let (ok_clicked, cancel_clicked) = draw_footer(ui, bridge.preview_valid);
            accepted = ok_clicked;
            cancelled = cancel_clicked;
        });

        if accepted {
            self.document = None;
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Bridge(
                GuiFreeformBridgeAction::Commit,
            )));
        } else if cancelled || !open {
            self.close(actions);
        }
    }

    fn draw_side_selectors(
        &mut self,
        ui: &Ui,
        bridge: &GuiFreeformBridgeState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        draw_side_row(
            ui,
            "Side1",
            bridge.side1_count,
            self.active_side == GuiFreeformBridgeSide::Side1,
            GuiFreeformBridgeSide::Side1,
            &mut self.active_side,
            actions,
        );
        draw_side_row(
            ui,
            "Side2",
            bridge.side2_count,
            self.active_side == GuiFreeformBridgeSide::Side2,
            GuiFreeformBridgeSide::Side2,
            &mut self.active_side,
            actions,
        );
    }

    fn draw_parameters(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Faces");
        ui.same_line_with_spacing(0.0, 12.0);
        if widget_abi::button(ui, "-##bridge-faces-dec", [24.0, 22.0]) && self.faces > 1 {
            self.faces -= 1;
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Bridge(
                GuiFreeformBridgeAction::SetFaces(self.faces),
            )));
        }
        ui.same_line_with_spacing(0.0, 6.0);
        ui.text(self.faces.to_string());
        ui.same_line_with_spacing(0.0, 6.0);
        if widget_abi::button(ui, "+##bridge-faces-inc", [24.0, 22.0]) && self.faces < 32 {
            self.faces += 1;
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Bridge(
                GuiFreeformBridgeAction::SetFaces(self.faces),
            )));
        }

        ui.text("Twists");
        ui.same_line_with_spacing(0.0, 8.0);
        let width = ui.push_item_width(96.0);
        if ui
            .input_text("##bridge-twists", &mut self.twists_text)
            .build()
            && let Some(val) = parse_twists(&self.twists_text)
        {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Bridge(
                GuiFreeformBridgeAction::SetTwists(val),
            )));
        }
        width.end();
    }

    fn draw_preview_controls(&mut self, ui: &Ui) {
        ui.text_colored([0.18, 0.85, 0.36, 1.0], "Preview: Valid");
        ui.same_line_with_spacing(0.0, 8.0);
        if widget_abi::button(ui, "Flip", [48.0, 22.0]) {
            self.flip_direction = !self.flip_direction;
        }
    }
}

fn draw_side_row(
    ui: &Ui,
    label: &str,
    count: usize,
    active: bool,
    side: GuiFreeformBridgeSide,
    current: &mut GuiFreeformBridgeSide,
    actions: &mut Vec<GuiShellAction>,
) {
    let lit = ui.style_color(StyleColor::ButtonActive);
    let _highlight = active.then(|| ui.push_style_color(StyleColor::Button, lit));
    if widget_abi::button(ui, label, [72.0, 22.0]) {
        *current = side;
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::Bridge(
            GuiFreeformBridgeAction::SetActiveSide(side),
        )));
    }
    ui.same_line_with_spacing(0.0, 8.0);
    let summary = if count == 0 {
        "Select faces or edges".to_string()
    } else {
        format!("{count} selected")
    };
    ui.text(summary);
}

fn draw_footer(ui: &Ui, ok_enabled: bool) -> (bool, bool) {
    let avail = ui.content_region_avail()[0].max(120.0);
    let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
    let ok = {
        let _disabled = ui.begin_disabled(!ok_enabled);
        widget_abi::button(ui, "OK", [btn_w, 24.0])
    };
    ui.same_line_with_spacing(0.0, 6.0);
    let cancel = widget_abi::button(ui, "Cancel", [btn_w, 24.0]);
    (ok && ok_enabled, cancel)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..Default::default()
        }
    }

    #[test]
    fn bridge_open_defaults_and_close_emit_actions() {
        let mut dialog = FreeformBridgeDialog::default();
        let state = freeform_state();
        let mut actions = Vec::new();

        dialog.open(&state, &mut actions);
        assert_eq!(dialog.faces, 2);
        assert_eq!(dialog.twists_text, "0,00");
        assert_eq!(
            dialog.status_prompt(),
            Some("Select connected faces or edges for Side 1")
        );
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::Bridge(
                GuiFreeformBridgeAction::Begin
            ))]
        );

        actions.clear();
        dialog.close(&mut actions);
        assert_eq!(dialog.status_prompt(), None);
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::Bridge(
                GuiFreeformBridgeAction::Cancel
            ))]
        );
    }

    #[test]
    fn twists_formatting_and_parsing_accepts_comma_and_dot() {
        assert_eq!(format_twists(0.0), "0,00");
        assert_eq!(parse_twists("0,00"), Some(0.0));
        assert_eq!(parse_twists("1,50"), Some(1.5));
        assert_eq!(parse_twists("-0.25"), Some(-0.25));
        assert_eq!(parse_twists("abc"), None);
    }
}
