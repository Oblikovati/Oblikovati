// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Surface Extend (#3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::{
    ExtendSurfaceExtent, ExtendSurfaceMethod, ExtendSurfaceTermination,
};
use crate::{GuiCommandState, GuiShellAction};
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiExtendSurfaceAction, GuiExtendSurfaceEditSeed, GuiExtendSurfaceExtentMode,
    GuiExtendSurfacePick, GuiExtendSurfacePreview, GuiExtendSurfacePreviewState,
    GuiExtendSurfaceRequest,
};

pub(super) const PANEL_WINDOW_TITLE: &str = "Extend Surface";
const DEFAULT_DISTANCE_TEXT: &str = "5 mm";

pub(crate) struct ExtendSurfaceDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) target_body: Option<Vec<u8>>,
    pub(super) edges: Vec<Vec<u8>>,
    pub(super) edge_chain: bool,
    pub(super) extent_mode: GuiExtendSurfaceExtentMode,
    pub(super) distance_text: String,
    pub(super) termination: Option<ExtendSurfaceTermination>,
    pub(super) picking_termination: bool,
    pub(super) method: ExtendSurfaceMethod,
    preview_hidden: bool,
    presets_shown: bool,
    pub(super) input_geometry_open: bool,
    pub(super) more_open: bool,
    attempted: Option<GuiExtendSurfaceRequest>,
    pub(super) submitted: Option<GuiExtendSurfaceRequest>,
    consumed_pick: Option<GuiExtendSurfacePick>,
}

impl Default for ExtendSurfaceDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            target_body: None,
            edges: Vec::new(),
            edge_chain: true,
            extent_mode: GuiExtendSurfaceExtentMode::Distance,
            distance_text: DEFAULT_DISTANCE_TEXT.to_string(),
            termination: None,
            picking_termination: false,
            method: ExtendSurfaceMethod::Extend,
            preview_hidden: false,
            presets_shown: false,
            input_geometry_open: true,
            more_open: true,
            attempted: None,
            submitted: None,
            consumed_pick: None,
        }
    }
}

impl crate::dockable_window::DockableWindow for ExtendSurfaceDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    ExtendSurfaceDialog,
    PANEL_WINDOW_TITLE
);

crate::feature_properties::part_dialog_macros::impl_part_simple_sync_and_preview! {
    ExtendSurfaceDialog,
    sync_fn: synchronize,
    shell_variant: ExtendSurface,
    action: GuiExtendSurfaceAction
}

impl ExtendSurfaceDialog {
    pub(super) fn set_picking_termination(
        &mut self,
        enabled: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.picking_termination != enabled {
            self.picking_termination = enabled;
            actions.push(GuiShellAction::ExtendSurface(
                GuiExtendSurfaceAction::SetPickTermination(enabled),
            ));
        }
    }

    pub(super) fn parsed_distance_cm(&self) -> Option<f64> {
        let cm = parse_distance_cm(&self.distance_text)?;
        (cm.is_finite() && cm > 0.0).then_some(cm)
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiExtendSurfaceRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiExtendSurfaceRequest {
            document,
            generation,
            feature: self.editing,
            target_body: self.target_body.clone(),
            edges: self.edges.clone(),
            edge_chain: self.edge_chain,
            extent_mode: self.extent_mode,
            distance: self.parsed_distance_cm(),
            termination: self.termination.clone(),
            method: self.method,
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(pick) = &state.extend_surface_pick else {
            return;
        };
        if self.consumed_pick.as_ref() == Some(pick) {
            return;
        }
        self.consumed_pick = Some(pick.clone());
        if let Some(termination) = &pick.termination {
            self.termination = Some(termination.clone());
            self.set_picking_termination(false, actions);
            return;
        }
        let Some(target_body) = &pick.target_body else {
            return;
        };
        if self.target_body.as_ref() != Some(target_body) {
            self.target_body = Some(target_body.clone());
            self.edges = pick.edges.clone();
            return;
        }
        for edge in &pick.edges {
            if !self.edges.iter().any(|existing| existing == edge) {
                self.edges.push(edge.clone());
            }
        }
    }
}

use crate::feature_properties::part_dialog::{format_mm_distance, parse_distance_cm};

crate::feature_properties::part_dialog_macros::impl_part_close!(
    ExtendSurfaceDialog,
    GuiShellAction::ExtendSurface(GuiExtendSurfaceAction::Clear),
    |this| {
        this.editing = None;
        this.attempted = None;
        this.submitted = None;
        this.picking_termination = false;
    }
);

crate::feature_properties::part_dialog_macros::impl_part_panel!(
    ExtendSurfaceDialog,
    sync: synchronize,
    |this, ui, state, ctx, actions| {
        let (area, icons) = ctx;
        this.consume_picks(state, actions);
        let (mut presets_shown, mut preview_hidden) = (this.presets_shown, this.preview_hidden);
        let open = crate::feature_properties::part_dialog::draw_part_properties_window::<ExtendSurfaceDialog>(
            ui,
            (area, icons),
            PANEL_WINDOW_TITLE,
            "Extend Surface",
            "##extend-surface-adv",
            (280.0, 520.0, 360.0),
            &mut presets_shown,
            &mut preview_hidden,
            |ui| {
                let body_h = (ui.content_region_avail()[1] - 44.0).max(160.0);
                ui.child_window("##extend-surface-body")
                    .size([0.0, body_h])
                    .build(|| {
                        this.draw_input_geometry(ui, actions);
                        ui.separator();
                        this.draw_extents_controls(ui, actions);
                        ui.separator();
                        this.draw_more_controls(ui);
                        this.draw_status_error(ui, state);
                    });
                this.refresh_preview(state, actions);
                ui.separator();
                this.draw_footer_controls(ui, state, actions);
            },
        );
        this.presets_shown = presets_shown;
        this.preview_hidden = preview_hidden;
        if !open {
            this.close(actions);
        }
    }
);

crate::feature_properties::part_dialog_macros::impl_part_open!(
    ExtendSurfaceDialog,
    with_actions,
    |this, state, edit, actions| {
        this.preview_hidden = false;
        this.consumed_pick = state.extend_surface_pick.clone();
        this.input_geometry_open = true;
        this.more_open = true;
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.extend_surface_edits.get(&id))
        {
            this.target_body = Some(seed.target_body.clone());
            this.edges = seed.edges.clone();
            this.edge_chain = seed.edge_chain;
            this.method = seed.method;
            match &seed.extent {
                ExtendSurfaceExtent::Distance(cm) => {
                    this.extent_mode = GuiExtendSurfaceExtentMode::Distance;
                    this.distance_text = format_mm_distance(*cm);
                    this.termination = None;
                    this.picking_termination = false;
                }
                ExtendSurfaceExtent::To(target) => {
                    this.extent_mode = GuiExtendSurfaceExtentMode::To;
                    this.distance_text = DEFAULT_DISTANCE_TEXT.to_string();
                    this.termination = Some(target.clone());
                    this.picking_termination = false;
                }
            }
            actions.push(GuiShellAction::ExtendSurface(
                GuiExtendSurfaceAction::SetEdgeChain(this.edge_chain),
            ));
            actions.push(GuiShellAction::ExtendSurface(
                GuiExtendSurfaceAction::SetPickTermination(this.picking_termination),
            ));
            return;
        }
        this.target_body = None;
        this.edges.clear();
        this.edge_chain = true;
        this.extent_mode = GuiExtendSurfaceExtentMode::Distance;
        this.distance_text = DEFAULT_DISTANCE_TEXT.to_string();
        this.termination = None;
        this.picking_termination = false;
        this.method = ExtendSurfaceMethod::Extend;
        actions.push(GuiShellAction::ExtendSurface(
            GuiExtendSurfaceAction::SetEdgeChain(this.edge_chain),
        ));
        actions.push(GuiShellAction::ExtendSurface(
            GuiExtendSurfaceAction::SetPickTermination(false),
        ));
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_distance_parsing_match_extend_surface_spec() {
        let mut dialog = ExtendSurfaceDialog::default();
        assert!(dialog.edge_chain);
        assert_eq!(dialog.extent_mode, GuiExtendSurfaceExtentMode::Distance);
        assert_eq!(dialog.distance_text, "5 mm");
        assert_eq!(dialog.parsed_distance_cm(), Some(0.5));
        assert_eq!(dialog.method, ExtendSurfaceMethod::Extend);

        dialog.distance_text = "10 mm".into();
        assert_eq!(dialog.parsed_distance_cm(), Some(1.0));
        dialog.distance_text = "0 mm".into();
        assert!(dialog.parsed_distance_cm().is_none());
        dialog.distance_text = "-5 mm".into();
        assert!(dialog.parsed_distance_cm().is_none());
        assert_eq!(format_mm_distance(1.0), "10 mm");
    }
}
