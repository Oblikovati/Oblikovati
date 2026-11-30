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
                GuiShellAction::Mirror(GuiMirrorAction::Commit(Box::new(req.clone())))
                    .dispatchable(state)
            });
        let failed_edit_cause = (self.editing.is_some() && complete)
            .then(|| {
                state.mirror_preview.as_ref().and_then(|preview| {
                    let req = self.request(state)?;
                    if preview.request != req {
                        return None;
                    }
                    match &preview.result {
                        GuiMirrorPreview::Failed(msg) => Some(msg.clone()),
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
                actions.push(GuiShellAction::Mirror(GuiMirrorAction::Commit(Box::new(
                    req,
                ))));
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
            actions.push(GuiShellAction::Mirror(GuiMirrorAction::Commit(Box::new(
                req,
            ))));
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
        ui.text("Edit Mirror Pattern failed.");
        ui.dummy([380.0, 0.0]);
        ui.separator();
        let part_name = state
            .browser
            .as_ref()
            .map(|b| b.name.as_str())
            .filter(|name| !name.is_empty())
            .unwrap_or("Part16");
        let feature_name = self
            .editing
            .map(|id| feature_display_name(state, id))
            .unwrap_or_else(|| "Mirror1".to_string());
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

fn selector_pill(ui: &Ui, label: &str, selected: bool, active: bool, size: [f32; 2]) -> bool {
    let color = if active {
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
