// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Convert to Freeform dialog: Faces, Length/Width spacing, and OK/Cancel (#3918).
use super::FreeformConvertDialog;
use super::types::{GuiFreeformConvertPreview, GuiFreeformConvertSpacing, parse_deviation_mm};
use crate::GuiCommandState;
use crate::declarative::view_models::feature::MAX_BOX_FACES;
use crate::feature_properties::freeform::{draw_count_row, draw_failed_preview, selector_pill};
use crate::freeform_box_dialog::parse_faces_count;
use crate::widget_abi;
use imgui::Ui;

const LABEL_COL_WIDTH: f32 = 84.0;

impl FreeformConvertDialog {
    pub(super) fn draw_controls(&mut self, ui: &Ui, state: &GuiCommandState) {
        ui.align_text_to_frame_padding();
        ui.text("Faces");
        ui.same_line_with_pos(LABEL_COL_WIDTH);
        let avail = ui.content_region_avail()[0].max(110.0);
        let label = if self.face.is_some() {
            format!("{}##ff-convert-faces", self.face_label)
        } else {
            "Select Faces##ff-convert-faces".to_string()
        };
        let _ = selector_pill(
            ui,
            &label,
            self.face.is_some(),
            self.face.is_none(),
            [avail, 22.0],
        );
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
        let failed = state
            .freeform_convert_preview
            .as_ref()
            .and_then(|p| match &p.result {
                GuiFreeformConvertPreview::Failed(msg) => Some(msg.as_str()),
                _ => None,
            });
        draw_failed_preview(ui, failed);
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
    ui.set_next_item_width(ui.content_region_avail()[0].max(100.0));
    let combo_id = format!("##ff-convert-{key}-spacing");
    if let Some(_combo) = ui.begin_combo(&combo_id, spacing.label()) {
        for mode in GuiFreeformConvertSpacing::ALL {
            if ui
                .selectable_config(mode.label())
                .selected(*spacing == mode)
                .build()
            {
                *spacing = mode;
            }
        }
    }
    match *spacing {
        GuiFreeformConvertSpacing::Uniform => {
            let parsed = parse_faces_count(faces_text);
            draw_count_row(
                ui,
                "Faces",
                &format!("##ff-convert-{key}-faces"),
                faces_text,
                parsed,
                (4, 1, MAX_BOX_FACES),
                LABEL_COL_WIDTH,
            );
        }
        GuiFreeformConvertSpacing::Curvature => {
            let valid = parse_deviation_mm(deviation_text).is_some();
            let err = crate::theme::error_accent(ui);
            ui.align_text_to_frame_padding();
            ui.text("Deviation");
            ui.same_line_with_pos(LABEL_COL_WIDTH);
            let _t =
                (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Text, err));
            let _b =
                (!valid).then(|| widget_abi::push_style_color(ui, imgui::StyleColor::Border, err));
            ui.set_next_item_width(ui.content_region_avail()[0].max(80.0));
            ui.input_text(&format!("##ff-convert-{key}-dev"), deviation_text)
                .build();
        }
    }
}
