// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Thicken (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::freeform_box_dialog::parse_length_cm;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::{
    freeform::{FreeformThickenDirection, FreeformThickenType},
    work_axis::WorkAxisReference,
};
pub use types::{
    GuiFreeformThickenAction, GuiFreeformThickenDirectionMode, GuiFreeformThickenPick,
    GuiFreeformThickenPickTarget, GuiFreeformThickenPreview, GuiFreeformThickenPreviewState,
    GuiFreeformThickenRequest,
};

pub(crate) struct FreeformThickenDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) body_index: Option<usize>,
    pub(super) body_label: String,
    pub(super) thicken_type: FreeformThickenType,
    pub(super) thickness_text: String,
    pub(super) direction_mode: GuiFreeformThickenDirectionMode,
    pub(super) axis: Option<WorkAxisReference>,
    pub(super) axis_label: String,
    pub(super) reverse: bool,
    pub(super) pick_target: GuiFreeformThickenPickTarget,
    presets_shown: bool,
    attempted: Option<GuiFreeformThickenRequest>,
    consumed_pick_seq: u64,
}

impl Default for FreeformThickenDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            body_index: None,
            body_label: String::new(),
            thicken_type: FreeformThickenType::Sharp,
            thickness_text: "2.5 mm".to_string(),
            direction_mode: GuiFreeformThickenDirectionMode::Normal,
            axis: None,
            axis_label: String::new(),
            reverse: false,
            pick_target: GuiFreeformThickenPickTarget::Body,
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for FreeformThickenDialog {}

impl FreeformThickenDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Thicken", &self.dock)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none()
            || state.authoring != GuiAuthoringContext::Freeform
            || state.active_freeform_feature.is_none()
        {
            return;
        }
        self.document = state.document;
        self.body_index = None;
        self.body_label.clear();
        self.thicken_type = FreeformThickenType::Sharp;
        self.thickness_text = "2.5 mm".to_string();
        self.direction_mode = GuiFreeformThickenDirectionMode::Normal;
        self.axis = None;
        self.axis_label.clear();
        self.reverse = false;
        self.pick_target = GuiFreeformThickenPickTarget::Body;
        self.attempted = None;
        self.consumed_pick_seq = state
            .freeform_thicken_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::FreeformThicken(
            GuiFreeformThickenAction::Open,
        ));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.attempted = None;
            actions.push(GuiShellAction::FreeformThicken(
                GuiFreeformThickenAction::Clear,
            ));
        }
    }

    pub(super) fn close_after_commit(&mut self) {
        self.document = None;
        self.dock.set_open(false);
        self.attempted = None;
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
        if self.document != state.document
            || state.authoring != GuiAuthoringContext::Freeform
            || state.active_freeform_feature.is_none()
        {
            self.close(actions);
            return;
        }
        self.consume_pick(state);
        let height = 340.0_f32.min((area.bottom - area.top) - 12.0).max(220.0);
        widget_abi::fit_viewport_properties(ui, "Thicken", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Thicken", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Thicken",
                "##freeform-thicken-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_body(ui, state, actions);
            let footer_request = self.current_request(state);
            self.draw_footer(ui, state, footer_request.as_ref(), actions);
        });
        if !open {
            self.close(actions);
            return;
        }
        if self.document.is_some() {
            let next_request = self.current_request(state);
            self.sync_preview(next_request, actions);
        }
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = state.freeform_thicken_pick.as_ref() else {
            return;
        };
        if pick.document != self.document.unwrap_or(0) || pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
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
        let document = state.document?;
        let generation = state.document_generation?;
        let form_id = state.active_freeform_feature?;
        let body_index = self.body_index?;
        let thickness_cm = parse_length_cm(&self.thickness_text)?;
        let direction = match self.direction_mode {
            GuiFreeformThickenDirectionMode::Normal => FreeformThickenDirection::Normal,
            GuiFreeformThickenDirectionMode::Axis => FreeformThickenDirection::Axis(self.axis?),
        };
        Some(GuiFreeformThickenRequest {
            document,
            generation,
            form_id,
            body_index,
            thicken_type: self.thicken_type,
            thickness_cm,
            direction,
            reverse: self.reverse,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformThickenRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        match request {
            Some(req) => actions.push(GuiShellAction::FreeformThicken(
                GuiFreeformThickenAction::Preview(Box::new(req)),
            )),
            None => actions.push(GuiShellAction::FreeformThicken(
                GuiFreeformThickenAction::ClearPreview,
            )),
        }
    }
}
