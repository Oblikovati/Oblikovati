// SPDX-License-Identifier: GPL-2.0-only
//! Controls for Part Pattern Sketch Driven Pattern: Input Geometry, Placement,
//! Output Geometry, Creation Method, footer, and failure recovery modal (#3918).
use super::types::{
    GuiSketchDrivenPatternAction, GuiSketchDrivenPatternComputeMethod,
    GuiSketchDrivenPatternOrientation, GuiSketchDrivenPatternPickTarget,
    GuiSketchDrivenPatternPreview,
};
use super::{EDIT_FAILURE_TITLE, SketchDrivenPatternDialog};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl SketchDrivenPatternDialog {
    pub(super) fn draw_input_geometry(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::theme::property_label(ui, "Input Geometry");
        self.draw_feature_selector(ui, state, actions);
        ui.spacing();
        self.draw_sketch_point_selector(ui, actions);
        ui.spacing();
        self.draw_base_point_selector(ui, actions);
    }

    fn draw_feature_selector(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.text("Features");
        let has_features = !self.sources.is_empty();
        let label = if !has_features {
            "Select Features##sdp-features-pill".to_string()
        } else {
            let names: Vec<String> = self
                .sources
                .iter()
                .map(|id| feature_display_name(state, *id))
                .collect();
            format!("{}##sdp-features-pill", names.join(", "))
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_features { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_features { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            &label,
            has_features,
            self.pick_target == GuiSketchDrivenPatternPickTarget::Features,
            !has_features,
            [pill_w, 22.0],
        ) {
            self.set_pick_target(GuiSketchDrivenPatternPickTarget::Features, actions);
        }
        if has_features {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##sdp-features-clear", [clear_w, 22.0]) {
                self.sources.clear();
                self.set_pick_target(GuiSketchDrivenPatternPickTarget::Features, actions);
            }
        }
    }

    fn draw_sketch_point_selector(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Sketch Point");
        let count = self.points.len();
        let has_points = self.point_sketch.is_some() && count > 0;
        let label = if !has_points {
            "Select Sketch Point##sdp-points-pill".to_string()
        } else if count == 1 {
            "1 Point##sdp-points-pill".to_string()
        } else {
            format!("{count} Points##sdp-points-pill")
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_points { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_points { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            &label,
            has_points,
            self.pick_target == GuiSketchDrivenPatternPickTarget::SketchPoints,
            !has_points,
            [pill_w, 22.0],
        ) {
            self.set_pick_target(GuiSketchDrivenPatternPickTarget::SketchPoints, actions);
        }
        if has_points {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##sdp-points-clear", [clear_w, 22.0]) {
                self.point_sketch = None;
                self.points.clear();
                self.set_pick_target(GuiSketchDrivenPatternPickTarget::SketchPoints, actions);
            }
        }
    }

    fn draw_base_point_selector(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Base Point");
        let has_base = self.base_point.is_some();
        let label = match &self.base_point_label {
            Some(text) if has_base => format!("{text}##sdp-base-pill"),
            _ if has_base => "1 Point##sdp-base-pill".to_string(),
            _ => "Select Base Point##sdp-base-pill".to_string(),
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_base { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_base { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            &label,
            has_base,
            self.pick_target == GuiSketchDrivenPatternPickTarget::BasePoint,
            false,
            [pill_w, 22.0],
        ) {
            self.set_pick_target(GuiSketchDrivenPatternPickTarget::BasePoint, actions);
        }
        if has_base {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##sdp-base-clear", [clear_w, 22.0]) {
                self.base_point = None;
                self.base_point_label = None;
            }
        }
    }

    pub(super) fn draw_placement(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        crate::theme::property_label(ui, "Placement");
        ui.text("Orientation");
        let avail = ui.content_region_avail()[0].max(160.0);
        let half = ((avail - 4.0) * 0.5).max(76.0);
        if toggle_button(
            ui,
            "Identical##sdp-orient-identical",
            self.orientation == GuiSketchDrivenPatternOrientation::Identical,
            [half, 22.0],
        ) {
            self.orientation = GuiSketchDrivenPatternOrientation::Identical;
            if self.pick_target == GuiSketchDrivenPatternPickTarget::ReferenceFace {
                self.set_pick_target(GuiSketchDrivenPatternPickTarget::Features, actions);
            }
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Reference Face##sdp-orient-ref",
            self.orientation == GuiSketchDrivenPatternOrientation::ReferenceFace,
            [half, 22.0],
        ) {
            self.orientation = GuiSketchDrivenPatternOrientation::ReferenceFace;
            if self.reference_face.is_none() {
                self.set_pick_target(GuiSketchDrivenPatternPickTarget::ReferenceFace, actions);
            }
        }

        if self.orientation == GuiSketchDrivenPatternOrientation::ReferenceFace {
            ui.spacing();
            ui.text("Reference Face");
            let has_face = self.reference_face.is_some();
            let label = match &self.reference_face_label {
                Some(text) if has_face => format!("{text}##sdp-ref-face-pill"),
                _ if has_face => "1 Face##sdp-ref-face-pill".to_string(),
                _ => "Select Reference Face##sdp-ref-face-pill".to_string(),
            };
            let row_w = ui.content_region_avail()[0];
            let clear_w = if has_face { 46.0 } else { 0.0 };
            let pill_w = (row_w - clear_w - if has_face { 4.0 } else { 0.0 }).max(80.0);
            if selector_pill(
                ui,
                &label,
                has_face,
                self.pick_target == GuiSketchDrivenPatternPickTarget::ReferenceFace,
                !has_face,
                [pill_w, 22.0],
            ) {
                self.set_pick_target(GuiSketchDrivenPatternPickTarget::ReferenceFace, actions);
            }
            if has_face {
                ui.same_line_with_spacing(0.0, 4.0);
                if widget_abi::button(ui, "Clear##sdp-ref-face-clear", [clear_w, 22.0]) {
                    self.reference_face = None;
                    self.reference_face_label = None;
                    self.set_pick_target(GuiSketchDrivenPatternPickTarget::ReferenceFace, actions);
                }
            }
        }
    }

    pub(super) fn draw_output_geometry(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        crate::theme::property_label(ui, "Output Geometry");
        ui.text("Solids");
        let has_solid = self.target_body.is_some();
        let solid_label = match &self.target_body_label {
            Some(name) if has_solid => format!("{name}##sdp-solids-pill"),
            _ if has_solid => "1 Solid##sdp-solids-pill".to_string(),
            _ => "Select Solid##sdp-solids-pill".to_string(),
        };
        if selector_pill(
            ui,
            &solid_label,
            has_solid,
            self.pick_target == GuiSketchDrivenPatternPickTarget::Solids,
            false,
            [ui.content_region_avail()[0].max(160.0), 22.0],
        ) {
            self.set_pick_target(GuiSketchDrivenPatternPickTarget::Solids, actions);
        }

        ui.spacing();
        let method_header = format!(
            "Creation Method: {}##sdp-method-toggle",
            self.compute_method.label()
        );
        if widget_abi::button(
            ui,
            &method_header,
            [ui.content_region_avail()[0].max(160.0), 22.0],
        ) {
            self.method_expanded = !self.method_expanded;
        }
        if !self.method_expanded {
            return;
        }
        let avail = ui.content_region_avail()[0].max(180.0);
        let btn_w = ((avail - 8.0) / 3.0).max(56.0);
        for (idx, method) in [
            GuiSketchDrivenPatternComputeMethod::Optimized,
            GuiSketchDrivenPatternComputeMethod::Identical,
            GuiSketchDrivenPatternComputeMethod::Adjust,
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            if toggle_button(
                ui,
                &format!("{}##sdp-compute-{idx}", method.label()),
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
            "Edit Sketch Driven Pattern failed.",
            self.editing,
            "Part1",
            "Sketch Driven Pattern1",
            &mut self.edit_failure,
            &mut self.edit_failure_open,
        )
    }
}

crate::feature_properties::part_dialog_macros::impl_part_commit_footer! {
    dialog: SketchDrivenPatternDialog,
    shell_variant: SketchDrivenPattern,
    action: GuiSketchDrivenPatternAction,
    preview_field: sketch_driven_pattern_preview,
    preview_ty: GuiSketchDrivenPatternPreview,
    error_field: edit_failure,
    complete: |this| this.has_required_selections(),
    enter_submitted: |_| false
}

use crate::feature_properties::part_dialog::feature_display_name;

fn selector_pill(
    ui: &Ui,
    label: &str,
    selected: bool,
    active: bool,
    missing_required: bool,
    size: [f32; 2],
) -> bool {
    let color = if missing_required && !active {
        [0.56, 0.22, 0.22, 1.0]
    } else if active {
        [0.24, 0.44, 0.78, 1.0]
    } else if selected {
        [0.20, 0.34, 0.56, 1.0]
    } else {
        [0.28, 0.28, 0.31, 1.0]
    };
    let _bg = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
}

fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    let color = selected.then(|| {
        widget_abi::push_style_color(ui, imgui::StyleColor::Button, [0.26, 0.36, 0.68, 1.0])
    });
    let clicked = widget_abi::button(ui, label, size);
    drop(color);
    clicked
}
