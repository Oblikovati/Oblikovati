// SPDX-License-Identifier: GPL-2.0-only
//! Controls for Part Pattern Mirror: mode switch, feature/solid/surface/plane selectors,
//! Creation Method options, footer, and Edit Mirror Pattern Failure modal (#3918).
use super::types::{
    GuiMirrorAction, GuiMirrorComputeMethod, GuiMirrorMode, GuiMirrorOriginPlane,
    GuiMirrorPickTarget, GuiMirrorPlaneRef, GuiMirrorPreview, GuiMirrorSolidOperation,
};
use super::{EDIT_FAILURE_TITLE, MirrorDialog};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl MirrorDialog {
    pub(super) fn draw_mode_selector(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let avail = ui.content_region_avail()[0].max(160.0);
        let half = ((avail - 4.0) * 0.5).max(76.0);
        if toggle_button(
            ui,
            "Mirror Features##mirror-mode-features",
            self.mode == GuiMirrorMode::Features,
            [half, 24.0],
        ) && self.mode != GuiMirrorMode::Features
        {
            self.switch_mode(GuiMirrorMode::Features, actions);
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Mirror Solid##mirror-mode-solid",
            self.mode == GuiMirrorMode::Solid,
            [half, 24.0],
        ) && self.mode != GuiMirrorMode::Solid
        {
            self.switch_mode(GuiMirrorMode::Solid, actions);
        }
    }

    pub(super) fn draw_selection_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.mode {
            GuiMirrorMode::Features => self.draw_feature_selector(ui, state, actions),
            GuiMirrorMode::Solid => self.draw_solid_selector(ui, actions),
        }
        ui.spacing();
        self.draw_plane_selector(ui, actions);
        if self.mode == GuiMirrorMode::Solid {
            ui.spacing();
            self.draw_solid_options(ui, state, actions);
        } else {
            ui.spacing();
            self.draw_feature_options(ui);
        }
    }

    fn draw_feature_selector(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::theme::property_label(ui, "Features");
        let has_features = !self.sources.is_empty();
        let label = if !has_features {
            "Select Features##mirror-features-pill".to_string()
        } else {
            let names: Vec<String> = self
                .sources
                .iter()
                .map(|id| feature_display_name(state, *id))
                .collect();
            format!("{}##mirror-features-pill", names.join(", "))
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_features { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_features { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            &label,
            has_features,
            self.pick_target == GuiMirrorPickTarget::Features,
            [pill_w, 22.0],
        ) {
            self.set_pick_target(GuiMirrorPickTarget::Features, actions);
        }
        if has_features {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##mirror-features-clear", [clear_w, 22.0]) {
                self.sources.clear();
                self.set_pick_target(GuiMirrorPickTarget::Features, actions);
            }
        }
    }

    fn draw_solid_selector(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        crate::theme::property_label(ui, "Solids");
        let has_solid = self.target_body.is_some();
        let label = match &self.target_body_label {
            Some(name) if has_solid => format!("{name}##mirror-solids-pill"),
            _ => "Select Solid##mirror-solids-pill".to_string(),
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_solid { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_solid { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            &label,
            has_solid,
            self.pick_target == GuiMirrorPickTarget::Solids,
            [pill_w, 22.0],
        ) {
            self.set_pick_target(GuiMirrorPickTarget::Solids, actions);
        }
        if has_solid {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##mirror-solids-clear", [clear_w, 22.0]) {
                self.target_body = None;
                self.target_body_label = None;
                self.set_pick_target(GuiMirrorPickTarget::Solids, actions);
            }
        }
    }

    fn draw_plane_selector(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        crate::theme::property_label(ui, "Mirror Plane");
        let has_plane = self.plane_ref.is_some() || self.plane_normal.is_some();
        let label = if has_plane {
            format!("{}##mirror-plane-pill", self.plane_label)
        } else {
            "Select Mirror Plane##mirror-plane-pill".to_string()
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_plane { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_plane { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            &label,
            has_plane,
            self.pick_target == GuiMirrorPickTarget::MirrorPlane,
            [pill_w, 22.0],
        ) {
            self.set_pick_target(GuiMirrorPickTarget::MirrorPlane, actions);
        }
        if has_plane {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##mirror-plane-clear", [clear_w, 22.0]) {
                self.plane_ref = None;
                self.plane_origin = None;
                self.plane_normal = None;
                self.plane_label.clear();
            }
        }
        // Origin plane shortcut buttons (YZ Plane, XZ Plane, XY Plane).
        let row_w = ui.content_region_avail()[0].max(168.0);
        let btn_w = ((row_w - 8.0) / 3.0).max(52.0);
        for (idx, plane) in [
            GuiMirrorOriginPlane::Yz,
            GuiMirrorOriginPlane::Xz,
            GuiMirrorOriginPlane::Xy,
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let selected = self.plane_ref == Some(GuiMirrorPlaneRef::Origin(plane));
            if toggle_button(
                ui,
                &format!("{}##mirror-origin-{idx}", plane.label()),
                selected,
                [btn_w, 22.0],
            ) {
                self.select_origin_plane(plane);
            }
        }
    }

    fn draw_solid_options(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.checkbox("Remove Original", &mut self.remove_original);
        if !self.remove_original {
            let avail = ui.content_region_avail()[0].max(160.0);
            let half = ((avail - 4.0) * 0.5).max(76.0);
            if toggle_button(
                ui,
                "New Solid##mirror-solid-new",
                self.solid_operation == GuiMirrorSolidOperation::NewSolid,
                [half, 22.0],
            ) {
                self.solid_operation = GuiMirrorSolidOperation::NewSolid;
            }
            ui.same_line_with_spacing(0.0, 4.0);
            if toggle_button(
                ui,
                "Join##mirror-solid-join",
                self.solid_operation == GuiMirrorSolidOperation::Join,
                [half, 22.0],
            ) {
                self.solid_operation = GuiMirrorSolidOperation::Join;
            }
        }
        ui.spacing();
        let active = self.pick_target == GuiMirrorPickTarget::Surfaces;
        let has_surfaces = !self.included_surfaces.is_empty();
        let surf_label = if !has_surfaces {
            "Include Work/Surface Features##mirror-surfaces-btn".to_string()
        } else {
            let names: Vec<String> = self
                .included_surfaces
                .iter()
                .map(|id| feature_display_name(state, *id))
                .collect();
            format!(
                "Include Work/Surface Features ({})##mirror-surfaces-btn",
                names.join(", ")
            )
        };
        if selector_pill(
            ui,
            &surf_label,
            has_surfaces,
            active,
            [ui.content_region_avail()[0].max(160.0), 22.0],
        ) {
            let next = if active {
                GuiMirrorPickTarget::Solids
            } else {
                GuiMirrorPickTarget::Surfaces
            };
            self.set_pick_target(next, actions);
        }
    }

    fn draw_feature_options(&mut self, ui: &Ui) {
        let toggle_label = if self.options_expanded {
            "v More##mirror-more"
        } else {
            ">> More##mirror-more"
        };
        if widget_abi::button(ui, toggle_label, [88.0, 22.0]) {
            self.options_expanded = !self.options_expanded;
        }
        if !self.options_expanded {
            return;
        }
        ui.spacing();
        ui.text("Creation Method");
        let avail = ui.content_region_avail()[0].max(180.0);
        let btn_w = ((avail - 8.0) / 3.0).max(56.0);
        for (idx, method) in [
            GuiMirrorComputeMethod::Optimized,
            GuiMirrorComputeMethod::Identical,
            GuiMirrorComputeMethod::Adjust,
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            if toggle_button(
                ui,
                &format!("{}##mirror-compute-{idx}", method.label()),
                self.compute_method == method,
                [btn_w, 22.0],
            ) {
                self.compute_method = method;
            }
        }
    }

    pub(super) fn draw_edit_failure_modal(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
        crate::feature_properties::part_dialog::draw_pattern_edit_failure_modal(
            ui,
            state,
            EDIT_FAILURE_TITLE,
            "Edit Mirror Pattern failed.",
            self.editing,
            "Part16",
            "Mirror1",
            &mut self.edit_failure,
            &mut self.edit_failure_open,
        )
    }
}

crate::feature_properties::part_dialog_macros::impl_part_commit_footer! {
    dialog: MirrorDialog,
    shell_variant: Mirror,
    action: GuiMirrorAction,
    preview_field: mirror_preview,
    preview_ty: GuiMirrorPreview,
    error_field: edit_failure,
    complete: |this| this.has_required_selections(),
    enter_submitted: |_| false
}

use crate::feature_properties::part_dialog::{
    feature_display_name, feature_selector_pill as selector_pill,
};

fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    let color = selected.then(|| {
        widget_abi::push_style_color(ui, imgui::StyleColor::Button, [0.26, 0.36, 0.68, 1.0])
    });
    let clicked = widget_abi::button(ui, label, size);
    drop(color);
    clicked
}
