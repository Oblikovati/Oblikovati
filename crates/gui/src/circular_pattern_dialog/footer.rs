// SPDX-License-Identifier: GPL-2.0-only
//! Footer controls, Creation Method menu, failure modal, and formatting helpers for Circular Pattern (#3918).
use super::types::{
    GuiCircularPatternAction, GuiCircularPatternComputeMethod, GuiCircularPatternPickKind,
    GuiCircularPatternPickTarget, GuiCircularPatternPreview,
};
use super::{CircularPatternDialog, EDIT_FAILURE_TITLE};
use crate::GuiCommandState;
use crate::widget_abi;
use imgui::Ui;

impl CircularPatternDialog {
    pub(super) fn consume_picks(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.circular_pattern_pick else {
            return;
        };
        if self.consumed_pick.as_ref() == Some(pick) {
            return;
        }
        self.consumed_pick = Some(pick.clone());
        match &pick.kind {
            GuiCircularPatternPickKind::Feature(id) => {
                if !self.sources.contains(id) {
                    self.sources.push(*id);
                }
            }
            GuiCircularPatternPickKind::Axis {
                axis_ref,
                origin,
                direction,
                label,
            } => {
                self.axis_ref = Some(*axis_ref);
                self.axis_origin = Some(*origin);
                self.axis_direction = Some(*direction);
                self.axis_label = label.clone();
            }
            GuiCircularPatternPickKind::Point { point_ref, label } => match self.pick_target {
                GuiCircularPatternPickTarget::OccurrenceBase => {
                    self.occurrence_base = Some(*point_ref);
                    self.occurrence_base_label = label.clone();
                }
                _ => {
                    self.base_point = Some(*point_ref);
                    self.base_point_label = label.clone();
                }
            },
            GuiCircularPatternPickKind::IrregularMember {
                row,
                member_index,
                angle_degrees,
            } => {
                if let Some(entry) = self.irregular_rows.get_mut(*row) {
                    entry.member_index = Some(*member_index);
                    entry.angle_text = format_degrees(*angle_degrees);
                }
            }
            GuiCircularPatternPickKind::BoundaryFace { face_key, label } => {
                self.boundary_face = Some(face_key.clone());
                self.boundary_label = label.clone();
                self.extents_expanded = true;
            }
        }
    }
    pub(super) fn draw_output_controls(&mut self, ui: &Ui) {
        crate::theme::property_label(ui, "Creation Method");
        ui.set_next_item_width(ui.content_region_avail()[0].max(140.0));
        if let Some(_combo) = ui.begin_combo("##cp-creation-method", self.compute_method.label()) {
            for method in [
                GuiCircularPatternComputeMethod::Optimized,
                GuiCircularPatternComputeMethod::Identical,
                GuiCircularPatternComputeMethod::Adjust,
            ] {
                let selected = self.compute_method == method;
                if ui
                    .selectable_config(method.label())
                    .selected(selected)
                    .build()
                {
                    self.compute_method = method;
                }
            }
        }
    }

    pub(super) fn draw_edit_failure_modal(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
        crate::feature_properties::part_dialog::draw_pattern_edit_failure_modal(
            ui,
            state,
            EDIT_FAILURE_TITLE,
            "Edit circular pattern failed.",
            self.editing,
            "Part1",
            "Circular Pattern1",
            &mut self.edit_failure,
            &mut self.edit_failure_open,
        )
    }
}

crate::feature_properties::part_dialog_macros::impl_part_commit_footer! {
    dialog: CircularPatternDialog,
    shell_variant: CircularPattern,
    action: GuiCircularPatternAction,
    preview_field: circular_pattern_preview,
    preview_ty: GuiCircularPatternPreview,
    error_field: edit_failure,
    complete: |this| this.has_required_selections(),
    enter_submitted: |this| this.enter_submitted
}

pub(super) use crate::feature_properties::part_dialog::feature_selector_pill as selector_pill;

pub(super) fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    let color = selected.then(|| {
        widget_abi::push_style_color(ui, imgui::StyleColor::Button, [0.26, 0.36, 0.68, 1.0])
    });
    let clicked = widget_abi::button(ui, label, size);
    drop(color);
    clicked
}

pub(super) fn parse_number_prefix(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let token = trimmed.split_whitespace().next().unwrap_or("");
    let numeric = token
        .trim_end_matches("deg")
        .trim_end_matches("mm")
        .trim_end_matches("cm")
        .trim_end_matches('°');
    numeric.parse::<f64>().ok()
}

pub(super) fn format_degrees(deg: f64) -> String {
    if (deg - deg.round()).abs() < 1e-6 {
        format!("{} deg", deg.round() as i64)
    } else {
        format!("{deg:.2} deg")
    }
}

pub(super) fn format_mm(mm: f64) -> String {
    if (mm - mm.round()).abs() < 1e-6 {
        format!("{} mm", mm.round() as i64)
    } else {
        format!("{mm:.2} mm")
    }
}
