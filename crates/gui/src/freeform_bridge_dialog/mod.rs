// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Bridge (#3918).
pub mod types;

use crate::widget_abi;
use crate::{GuiFreeformAction, GuiShellAction};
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

impl crate::dockable_window::DockableWindow for FreeformBridgeDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    FreeformBridgeDialog,
    WINDOW_TITLE
);

crate::feature_properties::freeform_macros::impl_freeform_open!(
    FreeformBridgeDialog,
    GuiShellAction::Freeform(GuiFreeformAction::Bridge(GuiFreeformBridgeAction::Begin)),
    |this, _state| {
        this.active_side = GuiFreeformBridgeSide::Side1;
        this.faces = 2;
        this.twists_text = format_twists(0.0);
        this.flip_direction = false;
    }
);

crate::feature_properties::freeform_macros::impl_freeform_simple_panel! {
    dialog: FreeformBridgeDialog,
    adv_id: "##freeform-bridge-adv",
    commit: GuiShellAction::Freeform(GuiFreeformAction::Bridge(GuiFreeformBridgeAction::Commit)),
    cancel: GuiShellAction::Freeform(GuiFreeformAction::Bridge(GuiFreeformBridgeAction::Cancel)),
    prepare: |this, state| {
        let bridge = state
            .freeform_bridge
            .as_ref()
            .filter(|b| b.active)
            .cloned()
            .unwrap_or_default();
        this.active_side = bridge.active_side;
        bridge
    },
    size: |bridge| (276.0, if bridge.preview_valid { 286.0 } else { 244.0 }, 210.0),
    body: |this, ui, bridge, actions| {
        this.draw_side_selectors(ui, bridge, actions);
        ui.separator();
        this.draw_parameters(ui, actions);
        if bridge.preview_valid {
            ui.separator();
            this.draw_preview_controls(ui);
        }
        bridge.preview_valid
    }
}

impl FreeformBridgeDialog {
    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(self.active_side.status_prompt())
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

crate::feature_properties::part_dialog_macros::impl_part_close!(
    FreeformBridgeDialog,
    GuiShellAction::Freeform(GuiFreeformAction::Bridge(GuiFreeformBridgeAction::Cancel,))
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GuiAuthoringContext, GuiCommandState};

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
