// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Symmetry dialog for the Part Freeform environment (#3918).
pub mod types;

use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
pub use types::{
    GuiFreeformBoxSide, GuiFreeformSymmetryFace, GuiFreeformSymmetryPick, GuiFreeformSymmetryTarget,
};

const DIALOG_TITLE: &str = "Symmetry";
const WARNING_TITLE: &str = "Symmetry Warning";
const WARNING_MESSAGE: &str = "Could not determine symmetry. Please select different faces.";
const PROMPT_FACE1: &str = "Select a face on the first side";
const PROMPT_FACE2: &str = "Select a face on the opposite side";

#[derive(Default)]
pub(crate) struct FreeformSymmetryDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    target: GuiFreeformSymmetryTarget,
    face1: Option<GuiFreeformSymmetryFace>,
    face2: Option<GuiFreeformSymmetryFace>,
    last_pick_seq: u64,
    warning_active: bool,
    open_warning_popup: bool,
    presets_shown: bool,
}

impl crate::dockable_window::DockableWindow for FreeformSymmetryDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    FreeformSymmetryDialog,
    DIALOG_TITLE
);

impl FreeformSymmetryDialog {
    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(match self.target {
            GuiFreeformSymmetryTarget::Face1 => PROMPT_FACE1,
            GuiFreeformSymmetryTarget::Face2 => PROMPT_FACE2,
        })
    }
}

crate::feature_properties::freeform_macros::impl_freeform_open!(
    FreeformSymmetryDialog,
    GuiShellAction::Freeform(GuiFreeformAction::OpenSymmetry),
    |this, state| {
        this.target = GuiFreeformSymmetryTarget::Face1;
        this.face1 = None;
        this.face2 = None;
        this.last_pick_seq = state
            .freeform_symmetry_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        this.warning_active = false;
        this.open_warning_popup = false;
    }
);

crate::feature_properties::part_dialog_macros::impl_part_close!(
    FreeformSymmetryDialog,
    GuiShellAction::Freeform(GuiFreeformAction::CloseSymmetry),
    |this| {
        this.face1 = None;
        this.face2 = None;
        this.warning_active = false;
        this.open_warning_popup = false;
    }
);

impl FreeformSymmetryDialog {
    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(document) = self.document else {
            return;
        };
        if state.document != Some(document) || state.authoring != GuiAuthoringContext::Freeform {
            self.close(actions);
            return;
        }
        let Some(pick) = state.freeform_symmetry_pick.as_ref() else {
            return;
        };
        if pick.document != document || pick.sequence <= self.last_pick_seq {
            return;
        }
        self.last_pick_seq = pick.sequence;
        self.apply_face_pick(pick.face.clone(), actions);
    }

    fn apply_face_pick(
        &mut self,
        face: GuiFreeformSymmetryFace,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.target {
            GuiFreeformSymmetryTarget::Face1 => {
                self.face1 = Some(face);
                self.face2 = None;
                self.target = GuiFreeformSymmetryTarget::Face2;
                actions.push(GuiShellAction::Freeform(
                    GuiFreeformAction::SetSymmetryTarget(GuiFreeformSymmetryTarget::Face2),
                ));
            }
            GuiFreeformSymmetryTarget::Face2 => {
                if let Some(first) = self.face1.as_ref()
                    && !first.supports_symmetry_with(&face)
                {
                    self.face2 = None;
                    self.warning_active = true;
                    self.open_warning_popup = true;
                } else {
                    self.face2 = Some(face);
                }
            }
        }
    }

    fn draw_selector_row(
        &mut self,
        ui: &Ui,
        slot: GuiFreeformSymmetryTarget,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (title, face, placeholder, id) = match slot {
            GuiFreeformSymmetryTarget::Face1 => {
                ("Face1", self.face1.as_ref(), "Select Face1", "ff-sym-f1")
            }
            GuiFreeformSymmetryTarget::Face2 => {
                ("Face2", self.face2.as_ref(), "Select Face2", "ff-sym-f2")
            }
        };
        let active = self.target == slot;
        let caption = match face {
            Some(picked) => format!("{title}: {}##{id}", picked.label()),
            None if active => format!("{title}: {placeholder} (Active)##{id}"),
            None => format!("{title}: {placeholder}##{id}"),
        };
        if crate::feature_properties::freeform_macros::draw_freeform_selector_button(
            ui, &caption, active,
        ) {
            self.target = slot;
            actions.push(GuiShellAction::Freeform(
                GuiFreeformAction::SetSymmetryTarget(slot),
            ));
        }
    }

    fn draw_footer(&self, ui: &Ui) -> (bool, bool) {
        let can_accept = matches!(
            (self.face1.as_ref(), self.face2.as_ref()),
            (Some(a), Some(b)) if a.supports_symmetry_with(b)
        );
        let disabled = ui.begin_disabled(!can_accept);
        let ok = widget_abi::button(ui, "OK##ff-sym-ok", [88.0, 24.0]);
        drop(disabled);
        ui.same_line_with_spacing(0.0, 8.0);
        let cancel = widget_abi::button(ui, "Cancel##ff-sym-cancel", [88.0, 24.0]);
        (ok && can_accept, cancel)
    }

    fn draw_warning_modal(&mut self, ui: &Ui) {
        if self.open_warning_popup {
            ui.open_popup(WARNING_TITLE);
            self.open_warning_popup = false;
        }
        let Some(_popup) = ui
            .modal_popup_config(WARNING_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };
        if !self.warning_active {
            ui.close_current_popup();
            return;
        }
        ui.text_wrapped(WARNING_MESSAGE);
        ui.separator();
        if widget_abi::button(ui, "OK##ff-sym-warn-ok", [88.0, 24.0])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        {
            self.warning_active = false;
            ui.close_current_popup();
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_panel!(
    FreeformSymmetryDialog,
    |this, ui, state, ctx, actions| {
        let (area, icons) = ctx;
        if state.document != this.document || state.authoring != GuiAuthoringContext::Freeform {
            this.close(actions);
            return;
        }
        let (mut ok_clicked, mut cancel_clicked) = (false, false);
        let mut presets_shown = this.presets_shown;
        let keep_open =
            crate::feature_properties::freeform::draw_freeform_panel::<FreeformSymmetryDialog>(
                ui,
                DIALOG_TITLE,
                "##freeform-symmetry-adv",
                (area, icons),
                (280.0, 216.0, 180.0),
                &mut presets_shown,
                |ui| {
                    this.draw_selector_row(ui, GuiFreeformSymmetryTarget::Face1, actions);
                    this.draw_selector_row(ui, GuiFreeformSymmetryTarget::Face2, actions);
                    ui.separator();
                    let (ok, cancel) = this.draw_footer(ui);
                    ok_clicked = ok;
                    cancel_clicked = cancel;
                },
            );
        this.presets_shown = presets_shown;
        this.draw_warning_modal(ui);
        if ok_clicked || cancel_clicked || !keep_open {
            widget_abi::release_keyboard_focus(ui);
            this.close(actions);
        }
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..GuiCommandState::default()
        }
    }

    #[test]
    fn symmetry_workflow_advances_to_face2_rejects_adjacent_and_accepts_opposite() {
        let mut dialog = FreeformSymmetryDialog::default();
        let mut actions = Vec::new();
        dialog.open(&freeform_state(), &mut actions);
        assert_eq!(dialog.target, GuiFreeformSymmetryTarget::Face1);
        assert_eq!(dialog.status_prompt(), Some(PROMPT_FACE1));

        let top = GuiFreeformSymmetryFace {
            primitive_index: 0,
            side: GuiFreeformBoxSide::Top,
            cell: (0, 0),
        };
        let front = GuiFreeformSymmetryFace {
            primitive_index: 0,
            side: GuiFreeformBoxSide::Front,
            cell: (0, 0),
        };
        let bottom = GuiFreeformSymmetryFace {
            primitive_index: 0,
            side: GuiFreeformBoxSide::Bottom,
            cell: (0, 0),
        };

        dialog.apply_face_pick(top, &mut actions);
        assert_eq!(dialog.target, GuiFreeformSymmetryTarget::Face2);
        assert_eq!(dialog.status_prompt(), Some(PROMPT_FACE2));
        assert!(!dialog.warning_active);

        dialog.apply_face_pick(front, &mut actions);
        assert!(dialog.warning_active);
        assert!(dialog.face2.is_none());

        dialog.warning_active = false;
        dialog.apply_face_pick(bottom.clone(), &mut actions);
        assert!(!dialog.warning_active);
        assert_eq!(dialog.face2, Some(bottom));
    }
}
