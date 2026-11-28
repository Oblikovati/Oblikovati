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

    pub(super) fn draw_footer_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        popup_active: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let complete = self.has_required_selections();
        let ready_request = complete
            .then(|| self.request(state))
            .flatten()
            .filter(|req| {
                GuiShellAction::SketchDrivenPattern(GuiSketchDrivenPatternAction::Commit(Box::new(
                    req.clone(),
                )))
                .dispatchable(state)
            });
        let failed_edit_cause = (self.editing.is_some() && complete)
            .then(|| {
                state
                    .sketch_driven_pattern_preview
                    .as_ref()
                    .and_then(|preview| {
                        let req = self.request(state)?;
                        if preview.request != req {
                            return None;
                        }
                        match &preview.result {
                            GuiSketchDrivenPatternPreview::Failed(msg) => Some(msg.clone()),
                            _ => None,
                        }
                    })
            })
            .flatten();
        let can_ok = ready_request.is_some() || failed_edit_cause.is_some();
        if crate::theme::property_accept(ui, can_ok) {
            if let Some(req) = ready_request.clone() {
                self.submitted = Some(req.clone());
                self.reopen_after_commit = false;
                actions.push(GuiShellAction::SketchDrivenPattern(
                    GuiSketchDrivenPatternAction::Commit(Box::new(req)),
                ));
            } else if let Some(cause) = failed_edit_cause {
                self.edit_failure = Some(cause);
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if crate::theme::property_cancel(ui)
            || (!popup_active
                && ui.is_window_focused()
                && ui.is_key_pressed_no_repeat(imgui::Key::Escape))
        {
            self.close(actions);
            return;
        }
        let plus_w = 28.0;
        let right = ui.window_content_region_max()[0] - plus_w;
        if right > ui.cursor_pos()[0] + 6.0 {
            ui.same_line_with_spacing(0.0, 0.0);
            ui.set_cursor_pos([right, ui.cursor_pos()[1]]);
        } else {
            ui.same_line_with_spacing(0.0, 6.0);
        }
        let _disabled = ui.begin_disabled(ready_request.is_none());
        if widget_abi::button(ui, "+", [plus_w, 0.0])
            && let Some(req) = ready_request
        {
            self.submitted = Some(req.clone());
            self.reopen_after_commit = true;
            actions.push(GuiShellAction::SketchDrivenPattern(
                GuiSketchDrivenPatternAction::Commit(Box::new(req)),
            ));
        }
    }

    pub(super) fn draw_edit_failure_modal(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
        if self.edit_failure.is_some() && !self.edit_failure_open {
            ui.open_popup(EDIT_FAILURE_TITLE);
        }
        self.edit_failure_open = self.edit_failure.is_some();
        let Some(_popup) = ui
            .modal_popup_config(EDIT_FAILURE_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return false;
        };
        let Some(cause) = self.edit_failure.clone() else {
            ui.close_current_popup();
            return false;
        };
        ui.text("Edit Sketch Driven Pattern failed.");
        ui.dummy([380.0, 0.0]);
        ui.separator();
        let part_name = state
            .browser
            .as_ref()
            .map(|b| b.name.as_str())
            .filter(|name| !name.is_empty())
            .unwrap_or("Part1");
        let feature_name = self
            .editing
            .map(|id| feature_display_name(state, id))
            .unwrap_or_else(|| "Sketch Driven Pattern1".to_string());
        if let Some(_part_node) = ui.tree_node_config(part_name).push()
            && let Some(_feat_node) = ui.tree_node_config(&feature_name).push()
        {
            let detail = if cause
                .to_ascii_lowercase()
                .contains("one or more feature occurrences failed to execute")
            {
                "One or more feature occurrences failed to execute."
            } else {
                cause.as_str()
            };
            ui.text_wrapped(detail);
        }
        ui.spacing();
        if widget_abi::button(ui, "Edit", [64.0, 28.0]) {
            self.edit_failure = None;
            self.edit_failure_open = false;
            ui.close_current_popup();
            return false;
        }
        ui.same_line_with_spacing(0.0, 6.0);
        let cancel = widget_abi::button(ui, "Cancel", [68.0, 28.0])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        if cancel {
            self.edit_failure = None;
            self.edit_failure_open = false;
            ui.close_current_popup();
            return true;
        }
        false
    }
}

fn feature_display_name(
    state: &GuiCommandState,
    id: oblikovati_model::feature::FeatureId,
) -> String {
    state
        .browser
        .as_ref()
        .and_then(|b| b.features.iter().find(|f| f.id == id))
        .map(|f| f.name.clone())
        .unwrap_or_else(|| format!("Feature{}", id.0))
}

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
