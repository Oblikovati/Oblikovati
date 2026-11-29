// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Convert to Freeform dialog: Faces, Length/Width spacing, and OK/Cancel (#3918).
use super::FreeformConvertDialog;
use super::types::{
    GuiFreeformConvertAction, GuiFreeformConvertPreview, GuiFreeformConvertRequest,
    GuiFreeformConvertSpacing, parse_deviation_mm,
};
use crate::freeform_box_dialog::parse_faces_count;
use crate::widget_abi;
use crate::{GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::freeform::MAX_BOX_FACES;

const LABEL_COL_WIDTH: f32 = 84.0;

impl FreeformConvertDialog {
    pub(super) fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState) {
        self.draw_faces_selector(ui);
        ui.spacing();
        draw_direction_section(
            ui,
            "Length",
            "len",
            &mut self.length_spacing,
            &mut self.length_faces_text,
            &mut self.length_deviation_text,
        );
        ui.spacing();
        draw_direction_section(
            ui,
            "Width",
            "wid",
            &mut self.width_spacing,
            &mut self.width_faces_text,
            &mut self.width_deviation_text,
        );
        if let Some(preview) = &state.freeform_convert_preview
            && let GuiFreeformConvertPreview::Failed(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }

    fn draw_faces_selector(&self, ui: &Ui) {
        ui.align_text_to_frame_padding();
        ui.text("Faces");
        ui.same_line_with_pos(LABEL_COL_WIDTH);
        let avail = ui.content_region_avail()[0].max(110.0);
        let label = if self.face.is_some() {
            format!("{}##ff-convert-faces", self.face_label)
        } else {
            "Select Faces##ff-convert-faces".to_string()
        };
        let color = if self.face.is_some() {
            [0.24, 0.44, 0.66, 0.9]
        } else {
            ui.style_color(imgui::StyleColor::ButtonActive)
        };
        let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
        let _ = widget_abi::button(ui, &label, [avail, 22.0]);
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        request: Option<&GuiFreeformConvertRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.separator();
        let ready = request.is_some_and(|req| {
            state
                .freeform_convert_preview
                .as_ref()
                .is_some_and(|preview| {
                    preview.request == *req
                        && matches!(preview.result, GuiFreeformConvertPreview::Ready)
                })
        });
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
        {
            let _disabled = ui.begin_disabled(!ready);
            if widget_abi::button(ui, "OK", [btn_w, 24.0])
                && let Some(req) = request.cloned()
            {
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::Convert(
                    GuiFreeformConvertAction::Commit(Box::new(req)),
                )));
                self.close_after_commit();
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if widget_abi::button(ui, "Cancel", [btn_w, 24.0]) {
            self.close(actions);
        }
    }
}

fn draw_direction_section(
    ui: &Ui,
    title: &str,
    key: &str,
    spacing: &mut GuiFreeformConvertSpacing,
    faces_text: &mut String,
    deviation_text: &mut String,
) {
    ui.align_text_to_frame_padding();
    ui.text(title);
    ui.same_line_with_pos(LABEL_COL_WIDTH);
    let combo_w = ui.content_region_avail()[0].max(100.0);
    ui.set_next_item_width(combo_w);
    let combo_id = format!("##ff-convert-{key}-spacing");
    if let Some(_combo) = ui.begin_combo(&combo_id, spacing.label()) {
        for mode in GuiFreeformConvertSpacing::ALL {
            let selected = *spacing == mode;
            if ui
                .selectable_config(mode.label())
                .selected(selected)
                .build()
            {
                *spacing = mode;
            }
        }
    }
    match *spacing {
        GuiFreeformConvertSpacing::Uniform => {
            draw_faces_row(ui, &format!("##ff-convert-{key}-faces"), faces_text);
        }
        GuiFreeformConvertSpacing::Curvature => {
            draw_deviation_row(ui, &format!("##ff-convert-{key}-dev"), deviation_text);
        }
    }
}

fn draw_faces_row(ui: &Ui, id: &str, value: &mut String) {
    let parsed = parse_faces_count(value);
    let valid = parsed.is_some();
    ui.align_text_to_frame_padding();
    ui.text("Faces");
    ui.same_line_with_pos(LABEL_COL_WIDTH);
    let avail = ui.content_region_avail()[0].max(96.0);
    let step_w = 22.0;
    let field_w = (avail - step_w * 2.0 - 8.0).max(40.0);
    let err = crate::theme::error_accent(ui);
    let _t = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
    ui.set_next_item_width(field_w);
    ui.input_text(id, value).build();
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, &format!("-{id}-dec"), [step_w, 22.0]) {
        let next = parsed.unwrap_or(4).saturating_sub(1).max(1);
        *value = next.to_string();
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if widget_abi::button(ui, &format!("+{id}-inc"), [step_w, 22.0]) {
        let next = (parsed.unwrap_or(4) + 1).min(MAX_BOX_FACES);
        *value = next.to_string();
    }
}

fn draw_deviation_row(ui: &Ui, id: &str, value: &mut String) {
    let valid = parse_deviation_mm(value).is_some();
    let err = crate::theme::error_accent(ui);
    ui.align_text_to_frame_padding();
    ui.text("Deviation");
    ui.same_line_with_pos(LABEL_COL_WIDTH);
    let _t = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
    let _b = (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Border, err));
    ui.set_next_item_width(ui.content_region_avail()[0].max(80.0));
    ui.input_text(id, value).build();
}
