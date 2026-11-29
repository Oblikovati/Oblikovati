// SPDX-License-Identifier: GPL-2.0-only
//! Controls for Part Pattern Circular Pattern: Input Geometry, Distribution, Orientation,
//! Irregular Angles, Extents, Creation Method, footer, and failure modal (#3918).
use super::footer::{selector_pill, toggle_button};
use super::types::{
    GuiCircularPatternInclusion, GuiCircularPatternOrientation, GuiCircularPatternPickTarget,
    GuiCircularPatternPreview, GuiCircularPatternSpacing,
};
use super::{CircularPatternDialog, IrregularRowDraft};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl CircularPatternDialog {
    pub(super) fn draw_body_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_input_geometry(ui, actions);
        ui.spacing();
        self.draw_placement_controls(ui);
        ui.spacing();
        self.draw_orientation_controls(ui, actions);
        ui.spacing();
        self.draw_irregular_angles(ui, actions);
        ui.spacing();
        self.draw_extents_section(ui, actions);
        ui.spacing();
        self.draw_output_controls(ui);
        if let Some(preview) = &state.circular_pattern_preview
            && let GuiCircularPatternPreview::Failed(msg) = &preview.result
            && self.editing.is_none()
        {
            ui.spacing();
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }

    fn draw_input_geometry(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if !ui.collapsing_header("Input Geometry", imgui::TreeNodeFlags::DEFAULT_OPEN) {
            return;
        }
        crate::theme::property_label(ui, "Features");
        let has_features = !self.sources.is_empty();
        let feat_label = match self.sources.len() {
            0 => "Select Features##cp-features-pill".to_string(),
            1 => "1 Feature##cp-features-pill".to_string(),
            n => format!("{n} Features##cp-features-pill"),
        };
        let avail = ui.content_region_avail()[0];
        let clear_w = if has_features { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_features { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            &feat_label,
            has_features,
            self.pick_target == GuiCircularPatternPickTarget::Features,
            [pill_w, 22.0],
        ) {
            self.set_pick_target(GuiCircularPatternPickTarget::Features, actions);
        }
        if has_features {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##cp-features-clear", [clear_w, 22.0]) {
                self.sources.clear();
                self.set_pick_target(GuiCircularPatternPickTarget::Features, actions);
            }
        }

        ui.spacing();
        crate::theme::property_label(ui, "Rotation Axis");
        let has_axis = self.axis_ref.is_some() || self.axis_direction.is_some();
        let axis_label = if has_axis {
            format!("{}##cp-axis-pill", self.axis_label)
        } else {
            "Select Axis##cp-axis-pill".to_string()
        };
        let clear_w = if has_axis { 46.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_axis { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            &axis_label,
            has_axis,
            self.pick_target == GuiCircularPatternPickTarget::RotationAxis,
            [pill_w, 22.0],
        ) {
            self.set_pick_target(GuiCircularPatternPickTarget::RotationAxis, actions);
        }
        if has_axis {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##cp-axis-clear", [clear_w, 22.0]) {
                self.axis_ref = None;
                self.axis_origin = None;
                self.axis_direction = None;
                self.axis_label.clear();
                self.set_pick_target(GuiCircularPatternPickTarget::RotationAxis, actions);
            }
        }
    }

    fn draw_placement_controls(&mut self, ui: &Ui) {
        crate::theme::property_label(ui, "Count");
        let count_valid = self.parsed_count().is_some();
        let _err_border = (!count_valid).then(|| {
            widget_abi::push_style_color(ui, imgui::StyleColor::Border, [0.92, 0.25, 0.25, 1.0])
        });
        ui.set_next_item_width(ui.content_region_avail()[0].max(120.0));
        let count_submitted = ui
            .input_text("##cp-count", &mut self.count_text)
            .enter_returns_true(true)
            .build();
        if count_submitted {
            self.enter_submitted = true;
        }
        drop(_err_border);
        if !count_valid {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], "! Invalid count (must be >= 1)");
        }

        ui.spacing();
        crate::theme::property_label(ui, "Angle");
        ui.set_next_item_width(ui.content_region_avail()[0].max(120.0));
        ui.input_text("##cp-angle", &mut self.angle_text).build();

        ui.spacing();
        crate::theme::property_label(ui, "Distribution");
        let avail = ui.content_region_avail()[0].max(160.0);
        let half = ((avail - 4.0) * 0.5).max(76.0);
        if toggle_button(
            ui,
            "Incremental##cp-dist-0",
            self.spacing == GuiCircularPatternSpacing::Between,
            [half, 22.0],
        ) {
            self.spacing = GuiCircularPatternSpacing::Between;
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Fitted##cp-dist-1",
            self.spacing != GuiCircularPatternSpacing::Between,
            [half, 22.0],
        ) {
            self.spacing = GuiCircularPatternSpacing::Sweep;
        }
    }

    fn draw_orientation_controls(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        crate::theme::property_label(ui, "Orientation");
        let avail = ui.content_region_avail()[0].max(160.0);
        let half = ((avail - 4.0) * 0.5).max(76.0);
        if toggle_button(
            ui,
            "Rotational##cp-orient-0",
            self.orientation == GuiCircularPatternOrientation::Rotational,
            [half, 22.0],
        ) {
            self.orientation = GuiCircularPatternOrientation::Rotational;
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Fixed##cp-orient-1",
            self.orientation == GuiCircularPatternOrientation::Fixed,
            [half, 22.0],
        ) {
            self.orientation = GuiCircularPatternOrientation::Fixed;
            self.set_pick_target(GuiCircularPatternPickTarget::BasePoint, actions);
        }

        if self.orientation == GuiCircularPatternOrientation::Fixed {
            ui.spacing();
            crate::theme::property_label(ui, "Base Point");
            let has_pt = self.base_point.is_some();
            let pt_label = if has_pt {
                "1 Point##cp-base-point-pill"
            } else {
                "Select Point##cp-base-point-pill"
            };
            if selector_pill(
                ui,
                pt_label,
                has_pt,
                self.pick_target == GuiCircularPatternPickTarget::BasePoint,
                [avail, 22.0],
            ) {
                self.set_pick_target(GuiCircularPatternPickTarget::BasePoint, actions);
            }
        }
    }

    fn draw_irregular_angles(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Irregular Angles");
        let avail = ui.content_region_avail()[0].max(180.0);
        if widget_abi::button(ui, "+ Add Irregular Angle##cp-add-irregular", [avail, 22.0]) {
            let row_idx = self.irregular_rows.len();
            self.irregular_rows.push(IrregularRowDraft {
                member_index: None,
                angle_text: String::new(),
            });
            self.set_pick_target(
                GuiCircularPatternPickTarget::IrregularMember(row_idx),
                actions,
            );
        }
        let mut remove_idx = None;
        for idx in 0..self.irregular_rows.len() {
            ui.spacing();
            let row_w = ui.content_region_avail()[0].max(180.0);
            let has_member = self.irregular_rows[idx].member_index.is_some();
            let member_label = if has_member {
                format!("1 Member##cp-irreg-member-{idx}")
            } else {
                format!("Select Members##cp-irreg-member-{idx}")
            };
            let active = self.pick_target == GuiCircularPatternPickTarget::IrregularMember(idx);
            let pill_w = (row_w * 0.48).max(96.0);
            if selector_pill(ui, &member_label, has_member, active, [pill_w, 22.0]) {
                self.set_pick_target(GuiCircularPatternPickTarget::IrregularMember(idx), actions);
            }
            ui.same_line_with_spacing(0.0, 4.0);
            let remove_w = 24.0;
            let field_w = (row_w - pill_w - remove_w - 8.0).max(60.0);
            ui.set_next_item_width(field_w);
            ui.input_text(
                format!("##cp-irreg-angle-{idx}"),
                &mut self.irregular_rows[idx].angle_text,
            )
            .build();
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, &format!("x##cp-irreg-del-{idx}"), [remove_w, 22.0]) {
                remove_idx = Some(idx);
            }
        }
        if let Some(idx) = remove_idx {
            self.irregular_rows.remove(idx);
            self.set_pick_target(GuiCircularPatternPickTarget::Features, actions);
        }
    }

    fn draw_extents_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let toggle = if self.extents_expanded {
            "v Extents##cp-extents-toggle"
        } else {
            "> Extents##cp-extents-toggle"
        };
        if widget_abi::button(ui, toggle, [110.0, 22.0]) {
            self.extents_expanded = !self.extents_expanded;
        }
        if !self.extents_expanded {
            return;
        }
        ui.spacing();
        crate::theme::property_label(ui, "Boundary");
        let has_boundary = self.boundary_face.is_some();
        let b_label = if has_boundary {
            "1 Boundary##cp-boundary-pill"
        } else {
            "Select Boundary##cp-boundary-pill"
        };
        let b_avail = ui.content_region_avail()[0].max(110.0);
        let clear_w = if has_boundary { 44.0 } else { 0.0 };
        let pill_w = (b_avail - clear_w - if has_boundary { 4.0 } else { 0.0 }).max(80.0);
        if selector_pill(
            ui,
            b_label,
            has_boundary,
            self.pick_target == GuiCircularPatternPickTarget::Boundary,
            [pill_w, 22.0],
        ) {
            self.set_pick_target(GuiCircularPatternPickTarget::Boundary, actions);
        }
        if has_boundary {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##cp-boundary-clear", [clear_w, 22.0]) {
                self.boundary_face = None;
                self.boundary_label.clear();
                self.occurrence_base = None;
                self.occurrence_base_label.clear();
            }
        }

        ui.spacing();
        let _ext_disabled = ui.begin_disabled(!has_boundary);
        crate::theme::property_label(ui, "Offset");
        ui.set_next_item_width(ui.content_region_avail()[0].max(90.0));
        ui.input_text("##cp-extents-offset", &mut self.offset_text)
            .build();

        ui.spacing();
        ui.text("Inclusion");
        let full_w = ui.content_region_avail()[0].max(180.0);
        let btn_w = ((full_w - 8.0) / 3.0).max(56.0);
        for (idx, choice) in [
            GuiCircularPatternInclusion::Centroid,
            GuiCircularPatternInclusion::Entire,
            GuiCircularPatternInclusion::BasePoint,
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            if toggle_button(
                ui,
                &format!("{}##cp-incl-{idx}", choice.label()),
                self.inclusion == choice,
                [btn_w, 22.0],
            ) {
                self.inclusion = choice;
                if choice == GuiCircularPatternInclusion::BasePoint {
                    self.set_pick_target(GuiCircularPatternPickTarget::OccurrenceBase, actions);
                }
            }
        }
        drop(_ext_disabled);

        if has_boundary && self.inclusion == GuiCircularPatternInclusion::BasePoint {
            ui.spacing();
            crate::theme::property_label(ui, "Occurrence Base");
            let has_base = self.occurrence_base.is_some();
            let base_label = if has_base {
                "1 Point##cp-occ-base-pill"
            } else {
                "Select Point##cp-occ-base-pill"
            };
            let base_w = ui.content_region_avail()[0].max(100.0);
            if selector_pill(
                ui,
                base_label,
                has_base,
                self.pick_target == GuiCircularPatternPickTarget::OccurrenceBase,
                [base_w, 22.0],
            ) {
                self.set_pick_target(GuiCircularPatternPickTarget::OccurrenceBase, actions);
            }
        }
    }
}
