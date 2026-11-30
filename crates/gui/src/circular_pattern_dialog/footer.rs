// SPDX-License-Identifier: GPL-2.0-only
//! Footer controls, Creation Method menu, failure modal, and formatting helpers for Circular Pattern (#3918).
use super::types::{
    GuiCircularPatternAction, GuiCircularPatternComputeMethod, GuiCircularPatternPickKind,
    GuiCircularPatternPickTarget, GuiCircularPatternPreview,
};
use super::{CircularPatternDialog, EDIT_FAILURE_TITLE};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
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
                GuiShellAction::CircularPattern(GuiCircularPatternAction::Commit(Box::new(
                    req.clone(),
                )))
                .dispatchable(state)
            });
        let failed_edit_cause = (self.editing.is_some() && complete)
            .then(|| {
                state.circular_pattern_preview.as_ref().and_then(|preview| {
                    let req = self.request(state)?;
                    if preview.request != req {
                        return None;
                    }
                    match &preview.result {
                        GuiCircularPatternPreview::Failed(msg) => Some(msg.clone()),
                        _ => None,
                    }
                })
            })
            .flatten();
        let can_ok = ready_request.is_some() || failed_edit_cause.is_some();
        let accepted =
            crate::theme::property_accept(ui, can_ok) || (self.enter_submitted && can_ok);
        if accepted {
            if let Some(req) = ready_request.clone() {
                self.submitted = Some(req.clone());
                self.reopen_after_commit = false;
                actions.push(GuiShellAction::CircularPattern(
                    GuiCircularPatternAction::Commit(Box::new(req)),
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
            actions.push(GuiShellAction::CircularPattern(
                GuiCircularPatternAction::Commit(Box::new(req)),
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
        ui.text("Edit circular pattern failed.");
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
            .and_then(|id| {
                state
                    .browser
                    .as_ref()
                    .and_then(|b| b.features.iter().find(|f| f.id == id))
                    .map(|f| f.name.clone())
            })
            .unwrap_or_else(|| "Circular Pattern1".to_string());
        if let Some(_part_node) = ui.tree_node_config(part_name).push()
            && let Some(_feat_node) = ui.tree_node_config(&feature_name).push()
        {
            ui.text_wrapped(&cause);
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

pub(super) fn selector_pill(
    ui: &Ui,
    label: &str,
    selected: bool,
    active: bool,
    size: [f32; 2],
) -> bool {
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
