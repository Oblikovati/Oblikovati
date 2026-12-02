// SPDX-License-Identifier: GPL-2.0-only
//! Shape, Type, Seat, Center Marks, End Mill, Behavior, and Dimension controls for Slot Properties.
use super::SlotDialog;
use super::catalog::{default_fastener, parse_length_mm};
use crate::feature_properties::fastener_common as fc;
use crate::feature_properties::feature_controls::{numeric_row, toggle_button};
use crate::{GuiHoleSeatKind, GuiHoleTermination};
use imgui::Ui;
use oblikovati_model::feature::{
    hole::HoleKind,
    slot::{SlotCenterMarks, SlotShape},
};

impl SlotDialog {
    pub(super) fn draw_input_geometry(&mut self, ui: &Ui) {
        fc::draw_input_geometry_positions(ui, &mut self.input_geometry_open, self.face.is_some());
    }

    pub(super) fn draw_shape_type_and_seat(&mut self, ui: &Ui, invalid: bool) {
        let _pad = ui.push_style_var(imgui::StyleVar::FramePadding([2.0, 2.0]));
        let row_w = (ui.content_region_avail()[0] - 9.0).max(160.0);

        let mut is_rect = self.shape == SlotShape::Rectangular;
        fc::draw_bool_toggle_row(ui, "Shape", "Rounded", "Rect", &mut is_rect);
        self.shape = if is_rect {
            SlotShape::Rectangular
        } else {
            SlotShape::Rounded
        };

        let mut is_clearance = self.kind == HoleKind::Clearance;
        fc::draw_bool_toggle_row(ui, "Hole Type", "Simple", "Clearance", &mut is_clearance);
        if is_clearance && self.kind != HoleKind::Clearance {
            self.kind = HoleKind::Clearance;
            let spec = self.fastener.get_or_insert_with(default_fastener).clone();
            self.apply_clearance_dimensions(&spec);
        } else if !is_clearance && self.kind != HoleKind::Simple {
            self.kind = HoleKind::Simple;
            self.fastener = None;
        }

        if let Some(seat) = fc::draw_seat_selector(ui, self.seat, invalid, row_w, 20.0) {
            self.set_seat_kind(seat);
        }
    }

    fn set_seat_kind(&mut self, seat: GuiHoleSeatKind) {
        self.seat = seat;
        let w = parse_length_mm(&self.width).unwrap_or(2.0);
        match seat {
            GuiHoleSeatKind::None => {}
            GuiHoleSeatKind::Counterbore => {
                if parse_length_mm(&self.seat_width).is_none_or(|sw| sw <= w) {
                    self.seat_width = format!("{} mm", w + 2.0);
                }
                if self.seat_depth.trim().is_empty() {
                    self.seat_depth = "2 mm".into();
                }
            }
            GuiHoleSeatKind::Spotface => {
                if parse_length_mm(&self.seat_width).is_none_or(|sw| sw <= w) {
                    self.seat_width = format!("{} mm", w + 2.0);
                }
                if self.seat_depth.trim().is_empty() {
                    self.seat_depth = "1 mm".into();
                }
            }
            GuiHoleSeatKind::Countersink => {
                if parse_length_mm(&self.seat_width).is_none_or(|sw| sw <= w) {
                    self.seat_width = format!("{} mm", w + 2.0);
                }
                self.seat_angle = "90 deg".into();
            }
        }
    }

    pub(super) fn draw_clearance_controls(&mut self, ui: &Ui) {
        if fc::draw_clearance_fastener_controls(ui, "slot", &mut self.fastener, default_fastener)
            && let Some(spec) = self.fastener.clone()
        {
            self.apply_clearance_dimensions(&spec);
        }
    }

    pub(super) fn draw_behavior(&mut self, ui: &Ui) {
        let _pad = ui.push_style_var(imgui::StyleVar::FramePadding([2.0, 2.0]));
        fc::draw_termination_controls(
            ui,
            "##slot-term",
            &mut self.termination,
            self.termination_surface.as_ref(),
        );
        fc::draw_bool_toggle_row(ui, "End Mill", "Flat", "Point", &mut self.end_mill_pointed);

        let row_w = (ui.content_region_avail()[0] - 9.0).max(160.0);
        ui.text("Center Marks");
        for (idx, (mode, label, share)) in [
            (SlotCenterMarks::None, "Off", 0.22_f32),
            (SlotCenterMarks::Center, "Mid", 0.24),
            (SlotCenterMarks::EndCenters, "Ends", 0.27),
            (SlotCenterMarks::All, "All", 0.27),
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 3.0);
            }
            if toggle_button(
                ui,
                label,
                self.center_marks == mode,
                false,
                [row_w * share, 20.0],
            ) {
                self.center_marks = mode;
            }
        }

        ui.checkbox("iMate", &mut self.imate);
        ui.same_line_with_spacing(0.0, 12.0);
        ui.checkbox("Extend Start", &mut self.extend_start);
    }

    pub(super) fn draw_dimensions(&mut self, ui: &Ui, local_error: Option<&str>) -> bool {
        let mut enter = false;
        let bad_len = local_error.is_some_and(|e| e.contains("length"));
        let bad_wid = local_error.is_some_and(|e| e.contains("width"));
        let bad_seat = local_error.is_some_and(|e| e.contains("Seat") || e.contains("Countersink"));
        enter |= numeric_row(ui, "Length", &mut self.length, bad_len);
        enter |= numeric_row(ui, "Width", &mut self.width, bad_wid);
        enter |= numeric_row(
            ui,
            "Rotation",
            &mut self.rotation,
            local_error.is_some_and(|e| e.contains("rotation")),
        );
        if self.termination == GuiHoleTermination::Distance {
            enter |= numeric_row(
                ui,
                "Depth",
                &mut self.depth,
                local_error.is_some_and(|e| e.contains("depth")),
            );
        }
        match self.seat {
            GuiHoleSeatKind::None => {}
            GuiHoleSeatKind::Counterbore => {
                enter |= numeric_row(ui, "Counterbore", &mut self.seat_width, bad_seat);
                enter |= numeric_row(ui, "Seat Depth", &mut self.seat_depth, bad_seat);
            }
            GuiHoleSeatKind::Spotface => {
                enter |= numeric_row(ui, "Spotface", &mut self.seat_width, bad_seat);
                enter |= numeric_row(ui, "Seat Depth", &mut self.seat_depth, bad_seat);
            }
            GuiHoleSeatKind::Countersink => {
                enter |= numeric_row(ui, "Countersink", &mut self.seat_width, bad_seat);
                enter |= numeric_row(ui, "C'sink Angle", &mut self.seat_angle, bad_seat);
            }
        }
        if self.end_mill_pointed {
            enter |= numeric_row(
                ui,
                "Point",
                &mut self.end_mill_angle,
                local_error.is_some_and(|e| e.contains("Point")),
            );
        }
        enter
    }
}
