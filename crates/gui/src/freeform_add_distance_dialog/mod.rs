// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Add Distance (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use oblikovati_model::feature::work_plane::WorkPlaneReference;
pub use types::{
    GuiFreeformAddDistanceAction, GuiFreeformAddDistancePick, GuiFreeformAddDistancePickTarget,
    GuiFreeformAddDistancePreview, GuiFreeformAddDistancePreviewState,
    GuiFreeformAddDistanceRequest, GuiFreeformDistanceAnnotation, GuiFreeformEntityFilter,
};

pub(crate) struct FreeformAddDistanceDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) entity_point_cm: Option<[f64; 3]>,
    pub(super) entity_label: String,
    pub(super) plane: Option<WorkPlaneReference>,
    pub(super) plane_label: String,
    pub(super) pick_target: GuiFreeformAddDistancePickTarget,
    pub(super) filter: GuiFreeformEntityFilter,
    presets_shown: bool,
    attempted: Option<GuiFreeformAddDistanceRequest>,
    consumed_pick_seq: u64,
}

impl Default for FreeformAddDistanceDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            entity_point_cm: None,
            entity_label: String::new(),
            plane: None,
            plane_label: String::new(),
            pick_target: GuiFreeformAddDistancePickTarget::Entity,
            filter: GuiFreeformEntityFilter::All,
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl crate::dockable_window::DockableWindow for FreeformAddDistanceDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    FreeformAddDistanceDialog,
    "Add Distance"
);

impl FreeformAddDistanceDialog {
    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.entity_point_cm = None;
        self.entity_label.clear();
        self.plane = None;
        self.plane_label.clear();
        self.pick_target = GuiFreeformAddDistancePickTarget::Entity;
        self.filter = GuiFreeformEntityFilter::All;
        self.attempted = None;
        self.consumed_pick_seq = state
            .freeform_add_distance_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::AddDistance(
            GuiFreeformAddDistanceAction::Open,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.attempted = None;
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::AddDistance(
                GuiFreeformAddDistanceAction::Clear,
            )));
        }
    }

    pub(super) fn reset_for_next_selection(&mut self) {
        self.entity_point_cm = None;
        self.entity_label.clear();
        self.plane = None;
        self.plane_label.clear();
        self.pick_target = GuiFreeformAddDistancePickTarget::Entity;
        self.attempted = None;
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = state.freeform_add_distance_pick.as_ref() else {
            return;
        };
        if pick.document != self.document.unwrap_or(0) || pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        if let Some((point_cm, label)) = &pick.entity {
            self.entity_point_cm = Some(*point_cm);
            self.entity_label = label.clone();
        }
        if let Some((plane, label)) = &pick.plane {
            self.plane = Some(plane.clone());
            self.plane_label = label.clone();
        }
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformAddDistanceRequest> {
        let document = state.document?;
        let generation = state.document_generation?;
        let entity_point_cm = self.entity_point_cm?;
        let plane = self.plane.clone()?;
        Some(GuiFreeformAddDistanceRequest {
            document,
            generation,
            entity_point_cm,
            entity_label: self.entity_label.clone(),
            plane,
            plane_label: self.plane_label.clone(),
            filter: self.filter,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformAddDistanceRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        if let Some(req) = request {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::AddDistance(
                GuiFreeformAddDistanceAction::Preview(Box::new(req)),
            )));
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_panel!(
    FreeformAddDistanceDialog,
    |this, ui, state, ctx, actions| {
        let (area, icons) = ctx;
        if this.document != state.document || state.authoring != GuiAuthoringContext::Freeform {
            this.close(actions);
            return;
        }
        this.consume_pick(state);
        let height = 228.0_f32.min((area.bottom - area.top) - 12.0).max(180.0);
        widget_abi::fit_viewport_properties(ui, "Add Distance", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        FreeformAddDistanceDialog::dockable_window(ui, "Add Distance", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Add Distance",
                "##freeform-add-distance-adv",
                &mut this.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            this.draw_body(ui, state, actions);
            let footer_request = this.current_request(state);
            this.draw_footer(ui, state, footer_request.as_ref(), actions);
        });
        if !open {
            this.close(actions);
            return;
        }
        if this.document.is_some() {
            let next_request = this.current_request(state);
            this.sync_preview(next_request, actions);
        }
    }
);
