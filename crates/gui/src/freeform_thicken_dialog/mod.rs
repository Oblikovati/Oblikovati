// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Thicken (#3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::{FreeformThickenDirection, FreeformThickenType};
use crate::dockable_window::DockableWindow;
use crate::feature_properties::freeform::{FreeformDialogShell, FreeformPanelDialog};
use crate::feature_properties::freeform_macros::impl_freeform_shell_methods;
use crate::freeform_box_dialog::parse_length_cm;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_foundation::WorkAxisReference;
pub use types::{
    GuiFreeformThickenAction, GuiFreeformThickenDirectionMode, GuiFreeformThickenPick,
    GuiFreeformThickenPickTarget, GuiFreeformThickenPreview, GuiFreeformThickenPreviewState,
    GuiFreeformThickenRequest,
};

pub(crate) struct FreeformThickenDialog {
    shell: FreeformDialogShell<GuiFreeformThickenRequest>,
    pub(super) body_index: Option<usize>,
    pub(super) body_label: String,
    pub(super) thicken_type: FreeformThickenType,
    pub(super) thickness_text: String,
    pub(super) direction_mode: GuiFreeformThickenDirectionMode,
    pub(super) axis: Option<WorkAxisReference>,
    pub(super) axis_label: String,
    pub(super) reverse: bool,
    pub(super) pick_target: GuiFreeformThickenPickTarget,
}

impl Default for FreeformThickenDialog {
    fn default() -> Self {
        Self {
            shell: FreeformDialogShell::default(),
            body_index: None,
            body_label: String::new(),
            thicken_type: FreeformThickenType::Sharp,
            thickness_text: "2.5 mm".to_string(),
            direction_mode: GuiFreeformThickenDirectionMode::Normal,
            axis: None,
            axis_label: String::new(),
            reverse: false,
            pick_target: GuiFreeformThickenPickTarget::Body,
        }
    }
}

impl DockableWindow for FreeformThickenDialog {}

impl FreeformPanelDialog for FreeformThickenDialog {
    type Request = GuiFreeformThickenRequest;
    const TITLE: &'static str = "Thicken";
    const ADV_POPUP_ID: &'static str = "##freeform-thicken-adv";
    const SIZE: (f32, f32, f32) = (312.0, 340.0, 220.0);
    const ALLOW_PART: bool = false;

    fn shell(&self) -> &FreeformDialogShell<Self::Request> {
        &self.shell
    }

    fn shell_mut(&mut self) -> &mut FreeformDialogShell<Self::Request> {
        &mut self.shell
    }

    fn extra_context_valid(&self, state: &GuiCommandState) -> bool {
        state.active_freeform_feature.is_some()
    }

    fn clear_action(&self) -> GuiShellAction {
        GuiShellAction::FreeformThicken(GuiFreeformThickenAction::Clear)
    }

    fn clear_preview_action(&self) -> Option<GuiShellAction> {
        Some(GuiShellAction::FreeformThicken(
            GuiFreeformThickenAction::ClearPreview,
        ))
    }

    fn preview_action(&self, req: Self::Request) -> GuiShellAction {
        GuiShellAction::FreeformThicken(GuiFreeformThickenAction::Preview(Box::new(req)))
    }

    fn commit_action(&self, req: Self::Request) -> GuiShellAction {
        GuiShellAction::FreeformThicken(GuiFreeformThickenAction::Commit(Box::new(req)))
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = state.freeform_thicken_pick.as_ref() else {
            return;
        };
        if pick.document != self.shell.document.unwrap_or(0)
            || pick.sequence <= self.shell.consumed_pick_seq
        {
            return;
        }
        self.shell.consumed_pick_seq = pick.sequence;
        if let Some((index, label)) = &pick.body {
            self.body_index = Some(*index);
            self.body_label = label.clone();
            if self.direction_mode == GuiFreeformThickenDirectionMode::Axis && self.axis.is_none() {
                self.pick_target = GuiFreeformThickenPickTarget::Axis;
            }
        }
        if let Some((axis_ref, label)) = &pick.axis {
            self.axis = Some(*axis_ref);
            self.axis_label = label.clone();
        }
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformThickenRequest> {
        let direction = match self.direction_mode {
            GuiFreeformThickenDirectionMode::Normal => FreeformThickenDirection::Normal,
            GuiFreeformThickenDirectionMode::Axis => FreeformThickenDirection::Axis(self.axis?),
        };
        Some(GuiFreeformThickenRequest {
            document: state.document?,
            generation: state.document_generation?,
            form_id: state.active_freeform_feature?,
            body_index: self.body_index?,
            thicken_type: self.thicken_type,
            thickness_cm: parse_length_cm(&self.thickness_text)?,
            direction,
            reverse: self.reverse,
        })
    }

    fn is_preview_ready(&self, state: &GuiCommandState, req: &Self::Request) -> bool {
        state
            .freeform_thicken_preview
            .as_ref()
            .is_some_and(|preview| {
                preview.request == *req
                    && matches!(preview.result, GuiFreeformThickenPreview::Ready)
            })
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.draw_controls(ui, state, actions);
    }
}

impl_freeform_shell_methods!(
    FreeformThickenDialog,
    freeform_thicken_pick,
    GuiShellAction::FreeformThicken(GuiFreeformThickenAction::Open)
);
