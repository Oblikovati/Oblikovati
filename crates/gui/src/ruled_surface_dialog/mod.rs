// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel for Part Surface Ruled Surface (#3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::{RuledSurfaceType, RuledSurfaceVector};
use crate::icons::GuiRibbonIcons;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_foundation::{DatumFeatureId as FeatureId, WorkAxisReference};
pub use types::{
    GuiRuledSurfaceAction, GuiRuledSurfaceArrow, GuiRuledSurfaceEditSeed, GuiRuledSurfacePick,
    GuiRuledSurfacePickTarget, GuiRuledSurfacePreview, GuiRuledSurfacePreviewState,
    GuiRuledSurfaceRequest,
};

pub(super) const PANEL_WINDOW_TITLE: &str = "Ruled Surface";
const ARROW_COLOR: [f32; 4] = [1.0, 0.78, 0.16, 1.0];
const ARROW_FLIPPED_COLOR: [f32; 4] = [0.22, 0.82, 0.98, 1.0];

pub(crate) struct RuledSurfaceDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) target_body: Option<Vec<u8>>,
    pub(super) edges: Vec<Vec<u8>>,
    pub(super) ruled_type: RuledSurfaceType,
    pub(super) distance_text: String,
    pub(super) angle_text: String,
    pub(super) flip: bool,
    pub(super) automatic_edge_chain: bool,
    pub(super) vector: Option<RuledSurfaceVector>,
    pub(super) pick_target: GuiRuledSurfacePickTarget,
    preview_hidden: bool,
    presets_shown: bool,
    attempted: Option<GuiRuledSurfaceRequest>,
    pub(super) submitted: Option<GuiRuledSurfaceRequest>,
    pub(super) apply_keep_open: bool,
    consumed_pick: Option<GuiRuledSurfacePick>,
}

impl Default for RuledSurfaceDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            target_body: None,
            edges: Vec::new(),
            ruled_type: RuledSurfaceType::Normal,
            distance_text: "10 mm".to_string(),
            angle_text: "0 deg".to_string(),
            flip: false,
            automatic_edge_chain: true,
            vector: None,
            pick_target: GuiRuledSurfacePickTarget::Edges,
            preview_hidden: false,
            presets_shown: false,
            attempted: None,
            submitted: None,
            apply_keep_open: false,
            consumed_pick: None,
        }
    }
}

impl crate::dockable_window::DockableWindow for RuledSurfaceDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    RuledSurfaceDialog,
    PANEL_WINDOW_TITLE
);

crate::feature_properties::part_dialog_macros::impl_part_simple_sync_and_preview! {
    RuledSurfaceDialog,
    sync_fn: synchronize,
    shell_variant: RuledSurface,
    action: GuiRuledSurfaceAction,
    reopen_field: apply_keep_open,
    reopen_with_actions: |this: &mut RuledSurfaceDialog, state, actions| {
        this.reset_after_apply(state, actions);
    }
}

impl RuledSurfaceDialog {
    fn reset_after_apply(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.editing = None;
        self.target_body = None;
        self.edges.clear();
        self.vector = None;
        self.flip = false;
        self.pick_target = GuiRuledSurfacePickTarget::Edges;
        self.attempted = None;
        self.submitted = None;
        self.consumed_pick = state.ruled_surface_pick.clone();
        actions.push(GuiShellAction::RuledSurface(GuiRuledSurfaceAction::Open));
        self.sync_owner_flags(actions);
    }

    pub(super) fn sync_owner_flags(&self, actions: &mut Vec<GuiShellAction>) {
        actions.push(GuiShellAction::RuledSurface(
            GuiRuledSurfaceAction::SetAutomaticEdgeChain(self.automatic_edge_chain),
        ));
        actions.push(GuiShellAction::RuledSurface(
            GuiRuledSurfaceAction::SetPickTarget(self.pick_target),
        ));
    }

    pub(super) fn parsed_distance_cm(&self) -> Option<f64> {
        let cm = parse_distance_cm(&self.distance_text)?;
        (cm.is_finite() && cm > 0.0).then_some(cm)
    }

    pub(super) fn parsed_angle_deg(&self) -> Option<f64> {
        let deg = parse_angle_deg(&self.angle_text)?;
        (deg.is_finite() && (-180.0..=180.0).contains(&deg)).then_some(deg)
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiRuledSurfaceRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiRuledSurfaceRequest {
            document,
            generation,
            feature: self.editing,
            target_body: self.target_body.clone(),
            edges: self.edges.clone(),
            ruled_type: self.ruled_type,
            distance: self.parsed_distance_cm(),
            angle_deg: self.parsed_angle_deg(),
            flip: self.flip,
            automatic_edge_chain: self.automatic_edge_chain,
            vector: if self.ruled_type == RuledSurfaceType::Sweep {
                self.vector.clone()
            } else {
                None
            },
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState, picked_axis: Option<WorkAxisReference>) {
        if self.ruled_type == RuledSurfaceType::Sweep
            && let Some(axis) = picked_axis
        {
            self.vector = Some(RuledSurfaceVector::from_work_axis_reference(axis));
        }
        let Some(pick) = &state.ruled_surface_pick else {
            return;
        };
        if self.consumed_pick.as_ref() == Some(pick) {
            return;
        }
        self.consumed_pick = Some(pick.clone());
        match pick.target {
            GuiRuledSurfacePickTarget::Edges => {
                let Some(body) = &pick.target_body else {
                    return;
                };
                if self.target_body.as_ref() != Some(body) {
                    self.target_body = Some(body.clone());
                    self.edges = pick.edges.clone();
                } else {
                    for edge in &pick.edges {
                        if !self.edges.iter().any(|existing| existing == edge) {
                            self.edges.push(edge.clone());
                        }
                    }
                }
            }
            GuiRuledSurfacePickTarget::Vector => {
                if let Some(vec) = &pick.vector {
                    self.vector = Some(vec.clone());
                }
            }
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons, picked_axis): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
            Option<WorkAxisReference>,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state, actions);
        if self.document.is_none() {
            return;
        }
        self.consume_picks(state, picked_axis);
        if let Some(preview) = &state.ruled_surface_preview
            && let Some(arrow) = preview.arrow
            && !self.preview_hidden
        {
            draw_direction_arrow(ui, arrow);
        }
        let (mut presets_shown, mut preview_hidden) = (self.presets_shown, self.preview_hidden);
        let open = crate::feature_properties::part_dialog::draw_part_properties_window::<Self>(
            ui,
            (area, icons),
            PANEL_WINDOW_TITLE,
            PANEL_WINDOW_TITLE,
            "##ruled-surface-adv",
            (280.0, 580.0, 440.0),
            &mut presets_shown,
            &mut preview_hidden,
            |ui| {
                let body_h = (ui.content_region_avail()[1] - 44.0).max(160.0);
                ui.child_window("##ruled-surface-body")
                    .size([0.0, body_h])
                    .build(|| {
                        self.draw_body(ui, state, actions);
                    });
                self.refresh_preview(state, actions);
                ui.separator();
                self.draw_footer_controls(ui, state, actions);
            },
        );
        self.presets_shown = presets_shown;
        self.preview_hidden = preview_hidden;
        if !open {
            self.close(actions);
        }
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.draw_type_controls(ui, actions);
        ui.separator();
        self.draw_edge_controls(ui, actions);
        if self.ruled_type == RuledSurfaceType::Sweep {
            ui.separator();
            self.draw_vector_controls(ui, actions);
        }
        ui.separator();
        self.draw_dimension_controls(ui);
        if let Some(preview) = &state.ruled_surface_preview
            && let GuiRuledSurfacePreview::Failed(msg) = &preview.result
        {
            ui.spacing();
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }
}

fn draw_direction_arrow(ui: &Ui, arrow: GuiRuledSurfaceArrow) {
    let (Some(origin_px), Some(tip_px)) = (arrow.origin_pixel, arrow.tip_pixel) else {
        return;
    };
    let scale = ui.io().display_framebuffer_scale;
    let sx = if scale[0] > 0.0 { scale[0] } else { 1.0 };
    let sy = if scale[1] > 0.0 { scale[1] } else { 1.0 };
    let origin = [origin_px[0] as f32 / sx, origin_px[1] as f32 / sy];
    let tip = [tip_px[0] as f32 / sx, tip_px[1] as f32 / sy];
    let color = if arrow.flipped {
        ARROW_FLIPPED_COLOR
    } else {
        ARROW_COLOR
    };
    let list = ui.get_background_draw_list();
    list.add_line(origin, tip, color).thickness(3.0).build();
    let dx = tip[0] - origin[0];
    let dy = tip[1] - origin[1];
    let len = dx.hypot(dy);
    if len > 4.0 {
        let ux = dx / len;
        let uy = dy / len;
        let px = -uy;
        let py = ux;
        let base = [tip[0] - ux * 11.0, tip[1] - uy * 11.0];
        let left = [base[0] + px * 5.5, base[1] + py * 5.5];
        let right = [base[0] - px * 5.5, base[1] - py * 5.5];
        list.add_triangle(tip, left, right, color)
            .filled(true)
            .build();
    }
}

pub(super) use crate::feature_properties::part_dialog::{format_mm_distance, parse_distance_cm};

pub(super) fn parse_angle_deg(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let num_str = lower
        .strip_suffix("deg")
        .or_else(|| lower.strip_suffix("degrees"))
        .or_else(|| lower.strip_suffix("degree"))
        .or_else(|| trimmed.strip_suffix('°'))
        .unwrap_or(trimmed)
        .trim();
    let val = num_str.parse::<f64>().ok()?;
    val.is_finite().then_some(val)
}

pub(super) fn format_deg_angle(deg: f64) -> String {
    if (deg - deg.round()).abs() < 1.0e-6 {
        format!("{} deg", deg.round() as i64)
    } else {
        let formatted = format!("{deg:.3}");
        let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
        format!("{trimmed} deg")
    }
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    RuledSurfaceDialog,
    GuiShellAction::RuledSurface(GuiRuledSurfaceAction::Clear),
    |this| {
        this.editing = None;
        this.attempted = None;
        this.submitted = None;
        this.apply_keep_open = false;
    }
);

crate::feature_properties::part_dialog_macros::impl_part_open!(
    RuledSurfaceDialog,
    with_actions,
    |this, state, edit, actions| {
        this.apply_keep_open = false;
        this.preview_hidden = false;
        this.consumed_pick = state.ruled_surface_pick.clone();
        this.pick_target = GuiRuledSurfacePickTarget::Edges;

        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.ruled_surface_edits.get(&id))
        {
            this.target_body = Some(seed.target_body.clone());
            this.edges = seed.edges.clone();
            this.ruled_type = seed.ruled_type;
            this.distance_text = format_mm_distance(seed.distance);
            this.angle_text = format_deg_angle(seed.angle_deg);
            this.flip = seed.flip;
            this.automatic_edge_chain = seed.automatic_edge_chain;
            this.vector = seed.vector.clone();
            this.sync_owner_flags(actions);
            return;
        }
        this.target_body = None;
        this.edges.clear();
        this.ruled_type = RuledSurfaceType::Normal;
        this.distance_text = "10 mm".to_string();
        this.angle_text = "0 deg".to_string();
        this.flip = false;
        this.automatic_edge_chain = true;
        this.vector = None;
        this.sync_owner_flags(actions);
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_and_angle_validation_match_ruled_surface_rules() {
        let mut dialog = RuledSurfaceDialog::default();
        assert_eq!(dialog.parsed_distance_cm(), Some(1.0));
        assert_eq!(dialog.parsed_angle_deg(), Some(0.0));
        dialog.distance_text = "0".into();
        assert!(dialog.parsed_distance_cm().is_none());
        dialog.distance_text = "-1".into();
        assert!(dialog.parsed_distance_cm().is_none());
        dialog.distance_text = "1".into();
        assert_eq!(dialog.parsed_distance_cm(), Some(0.1));
        dialog.distance_text = "20".into();
        assert_eq!(dialog.parsed_distance_cm(), Some(2.0));
        dialog.angle_text = "15".into();
        assert_eq!(dialog.parsed_angle_deg(), Some(15.0));
        dialog.angle_text = "180".into();
        assert_eq!(dialog.parsed_angle_deg(), Some(180.0));
        assert_eq!(format_deg_angle(180.0), "180 deg");
        dialog.angle_text = "181".into();
        assert!(dialog.parsed_angle_deg().is_none());
    }
}
