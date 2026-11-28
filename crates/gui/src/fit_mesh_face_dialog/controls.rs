// SPDX-License-Identifier: GPL-2.0-only
//! Controls for Part Surface Fit Mesh Face: Mesh Facets, Face Type, Brush Size, Tolerance, and OK/Apply/Cancel (#3918).
use super::types::{GuiFitMeshFaceAction, GuiFitMeshFacePreview};
use super::{FitMeshFaceDialog, sliders};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::fit_mesh_face::FitMeshFaceType;

const TOL_MENU_POPUP: &str = "##fit-mesh-tol-menu";

impl FitMeshFaceDialog {
    pub(super) fn draw_mesh_facets_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Selection");
        let count = self.facets.len();
        let has_facets = count > 0;
        let caption = match count {
            0 => "Mesh Facets##fit-mesh-facets-pill".to_string(),
            1 => "Mesh Facets: 1 Facet##fit-mesh-facets-pill".to_string(),
            n => format!("Mesh Facets: {n} Facets##fit-mesh-facets-pill"),
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_facets { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_facets { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            &caption,
            has_facets,
            self.selecting_facets,
            [pill_w, 22.0],
        ) {
            self.selecting_facets = true;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::FitMeshFace(
                GuiFitMeshFaceAction::SetSelectingFacets(true),
            ));
        }
        if has_facets {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##fit-mesh-facets-clear", [clear_w, 22.0]) {
                self.facets.clear();
                self.target_body = None;
                self.selecting_facets = true;
                actions.push(GuiShellAction::FitMeshFace(
                    GuiFitMeshFaceAction::SetSelectingFacets(true),
                ));
            }
        }
    }

    pub(super) fn draw_face_type_section(&mut self, ui: &Ui) {
        let heading = format!("Face Type: {}", self.face_type.label());
        ui.text(&heading);
        let avail = ui.content_region_avail()[0];
        let cols = 4usize;
        let btn_w = ((avail - 3.0 * 4.0) / cols as f32).floor().max(44.0);
        for (idx, kind) in FitMeshFaceType::ALL.into_iter().enumerate() {
            if idx > 0 && idx % cols != 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let selected = self.face_type == kind;
            let label = format!("{}##fit-mesh-type-{idx}", kind.short_label());
            if toggle_button(ui, &label, selected, [btn_w, 22.0]) {
                self.face_type = kind;
            }
            if ui.is_item_hovered() {
                ui.tooltip_text(kind.label());
            }
        }
    }

    pub(super) fn draw_brush_size_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        crate::theme::property_label(ui, "Brush Size");
        let parsed = self.parsed_brush_size();
        let valid = parsed.is_some();
        let err_color = crate::theme::error_accent(ui);
        let text_tok =
            (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err_color));
        let border_tok = (!valid)
            .then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Border, err_color));
        let border_w = (!valid).then(|| ui.push_style_var(imgui::StyleVar::FrameBorderSize(1.5)));
        ui.set_next_item_width(ui.content_region_avail()[0].max(80.0));
        if ui
            .input_text("##fit-mesh-brush-size", &mut self.brush_text)
            .build()
            && let Some(size) = self.parsed_brush_size()
        {
            actions.push(GuiShellAction::FitMeshFace(
                GuiFitMeshFaceAction::SetBrushSize(size),
            ));
        }
        drop(border_w);
        drop(border_tok);
        drop(text_tok);

        let frac = sliders::brush_size_to_fraction(parsed.unwrap_or(1));
        if let Some(new_frac) = sliders::draw_track_slider(ui, c"##fit-mesh-brush-slider", frac) {
            let new_size = sliders::fraction_to_brush_size(new_frac);
            self.brush_text = new_size.to_string();
            actions.push(GuiShellAction::FitMeshFace(
                GuiFitMeshFaceAction::SetBrushSize(new_size),
            ));
        }
    }

    pub(super) fn draw_tolerance_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        crate::theme::property_label(ui, "Tolerance");
        let parsed_cm = self.parsed_tolerance_cm();
        let valid = parsed_cm.is_some();
        let err_color = crate::theme::error_accent(ui);
        let menu_w = 24.0;
        let field_w = (ui.content_region_avail()[0] - menu_w - 4.0).max(80.0);

        let text_tok =
            (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err_color));
        let border_tok = (!valid)
            .then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Border, err_color));
        let border_w = (!valid).then(|| ui.push_style_var(imgui::StyleVar::FrameBorderSize(1.5)));
        ui.set_next_item_width(field_w);
        if ui
            .input_text("##fit-mesh-tolerance", &mut self.tolerance_text)
            .build()
            && let Some(tol_cm) = self.parsed_tolerance_cm()
        {
            actions.push(GuiShellAction::FitMeshFace(
                GuiFitMeshFaceAction::SetTolerance(tol_cm),
            ));
        }
        if ui.is_item_active() {
            self.selecting_facets = false;
        }
        drop(border_w);
        drop(border_tok);
        drop(text_tok);

        ui.same_line_with_spacing(0.0, 4.0);
        if widget_abi::button(ui, "v##fit-mesh-tol-dropdown", [menu_w, 22.0]) {
            widget_abi::release_keyboard_focus(ui);
            ui.open_popup(TOL_MENU_POPUP);
        }
        if let Some(_popup) = ui.begin_popup(TOL_MENU_POPUP) {
            let mut chosen: Option<String> = None;
            for entry in &self.recent_tolerances {
                if ui.menu_item(entry) {
                    chosen = Some(entry.clone());
                }
            }
            if let Some(value) = chosen {
                widget_abi::release_keyboard_focus(ui);
                self.tolerance_text = value;
                if let Some(tol_cm) = self.parsed_tolerance_cm() {
                    actions.push(GuiShellAction::FitMeshFace(
                        GuiFitMeshFaceAction::SetTolerance(tol_cm),
                    ));
                }
            }
        }

        let current_mm = parsed_cm.map_or(0.0010, |cm| cm * 10.0);
        let frac = sliders::tolerance_mm_to_fraction(current_mm);
        if let Some(new_frac) = sliders::draw_track_slider(ui, c"##fit-mesh-tol-slider", frac) {
            let new_mm = sliders::fraction_to_tolerance_mm(new_frac);
            self.tolerance_text = sliders::format_slider_tolerance_mm(new_mm);
            actions.push(GuiShellAction::FitMeshFace(
                GuiFitMeshFaceAction::SetTolerance(new_mm * 0.1),
            ));
        }
    }

    pub(super) fn draw_status_error(&self, ui: &Ui, state: &GuiCommandState) {
        if let Some(preview) = &state.fit_mesh_face_preview
            && let GuiFitMeshFacePreview::Failed(msg) = &preview.result
        {
            ui.spacing();
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let ready_request = self.request(state).filter(|req| {
            GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::Commit(Box::new(req.clone())))
                .dispatchable(state)
        });
        let can_commit = ready_request.is_some();
        if crate::theme::property_accept(ui, can_commit)
            && let Some(req) = ready_request.clone()
        {
            self.record_recent_tolerance();
            self.reopen_after_commit = false;
            self.submitted = Some(req.clone());
            actions.push(GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::Commit(
                Box::new(req),
            )));
        }
        ui.same_line_with_spacing(0.0, 6.0);
        let _apply_disabled = ui.begin_disabled(!can_commit);
        if widget_abi::button(ui, "Apply##fit-mesh-apply", [64.0, 0.0])
            && let Some(req) = ready_request
        {
            self.record_recent_tolerance();
            self.reopen_after_commit = true;
            self.submitted = Some(req.clone());
            actions.push(GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::Commit(
                Box::new(req),
            )));
        }
        drop(_apply_disabled);
        ui.same_line_with_spacing(0.0, 6.0);
        if crate::theme::property_cancel(ui)
            || (!widget_abi::any_popup_open(ui) && ui.is_key_pressed_no_repeat(imgui::Key::Escape))
        {
            self.close(actions);
        }
    }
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
