// SPDX-License-Identifier: GPL-2.0-only
//! Type, Seat, Fastener, Thread, Behavior, and Dimension controls for Hole Properties.
use super::HoleDialog;
use super::catalog::{
    TAPER_SIZES, TAPER_THREAD_TYPES, TAPPED_SIZES, TAPPED_THREAD_TYPES, default_fastener,
    default_taper_thread, default_tapped_thread, parse_length_mm,
};
use super::types::{GuiHoleSeatKind, GuiHoleTermination};
use crate::declarative::view_models::feature::HoleKind;
use crate::feature_properties::fastener_common as fc;
use crate::feature_properties::feature_controls::{draw_combo_row, numeric_row, toggle_button};
use imgui::Ui;

impl HoleDialog {
    pub(super) fn draw_input_geometry(&mut self, ui: &Ui) {
        fc::draw_input_geometry_positions(ui, &mut self.input_geometry_open, self.face.is_some());
    }

    pub(super) fn draw_type_and_seat(&mut self, ui: &Ui, invalid: bool) {
        let _pad = ui.push_style_var(imgui::StyleVar::FramePadding([2.0, 2.0]));
        let row_w = (ui.content_region_avail()[0] - 9.0).max(160.0);
        ui.text("Type");
        for (idx, (kind, label, share)) in [
            (HoleKind::Simple, "Simple", 0.23_f32),
            (HoleKind::Clearance, "Clearance", 0.32),
            (HoleKind::Tapped, "Tapped", 0.24),
            (HoleKind::TaperTapped, "Taper", 0.21),
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 3.0);
            }
            let selected = self.kind == kind;
            if toggle_button(ui, label, selected, false, [row_w * share, 22.0]) && !selected {
                self.set_hole_kind(kind);
            }
        }
        if let Some(seat) = fc::draw_seat_selector(ui, self.seat, invalid, row_w, 22.0) {
            self.set_seat_kind(seat);
        }
    }

    fn set_hole_kind(&mut self, kind: HoleKind) {
        self.kind = kind;
        match kind {
            HoleKind::Simple => {
                self.fastener = None;
                self.thread = None;
            }
            HoleKind::Clearance => {
                self.thread = None;
                let spec = self.fastener.get_or_insert_with(default_fastener).clone();
                self.apply_clearance_dimensions(&spec);
            }
            HoleKind::Tapped => {
                self.fastener = None;
                let spec = self.thread.get_or_insert_with(default_tapped_thread);
                if !TAPPED_THREAD_TYPES.contains(&spec.profile.as_str()) {
                    *spec = default_tapped_thread();
                }
            }
            HoleKind::TaperTapped => {
                self.fastener = None;
                self.thread = Some(default_taper_thread());
            }
        }
    }

    fn set_seat_kind(&mut self, seat: GuiHoleSeatKind) {
        self.seat = seat;
        match seat {
            GuiHoleSeatKind::None => {}
            GuiHoleSeatKind::Counterbore => {
                if self.seat_diameter.trim().is_empty() {
                    self.seat_diameter = self.diameter.clone();
                }
                if self.seat_depth.trim().is_empty() {
                    self.seat_depth = "2 mm".into();
                }
            }
            GuiHoleSeatKind::Spotface => {
                if parse_length_mm(&self.seat_diameter)
                    .zip(parse_length_mm(&self.diameter))
                    .is_none_or(|(sd, d)| sd <= d)
                {
                    let d = parse_length_mm(&self.diameter).unwrap_or(4.0);
                    self.seat_diameter = format!("{} mm", d + 2.0);
                }
                if self.seat_depth.trim().is_empty() {
                    self.seat_depth = "1 mm".into();
                }
            }
            GuiHoleSeatKind::Countersink => {
                if parse_length_mm(&self.seat_diameter)
                    .zip(parse_length_mm(&self.diameter))
                    .is_none_or(|(sd, d)| sd <= d)
                {
                    let d = parse_length_mm(&self.diameter).unwrap_or(4.0);
                    self.seat_diameter = format!("{} mm", d + 2.0);
                }
                self.seat_angle = "90 deg".into();
            }
        }
    }

    pub(super) fn draw_clearance_controls(&mut self, ui: &Ui) {
        if fc::draw_clearance_fastener_controls(ui, "hole", &mut self.fastener, default_fastener)
            && let Some(spec) = self.fastener.clone()
        {
            self.apply_clearance_dimensions(&spec);
        }
    }

    pub(super) fn draw_thread_controls(&mut self, ui: &Ui) {
        let is_taper = self.kind == HoleKind::TaperTapped;
        let mut spec = self.thread.clone().unwrap_or_else(|| {
            if is_taper {
                default_taper_thread()
            } else {
                default_tapped_thread()
            }
        });
        let types = if is_taper {
            TAPER_THREAD_TYPES
        } else {
            TAPPED_THREAD_TYPES
        };
        draw_combo_row(
            ui,
            "Thread Type",
            "##hole-thread-type",
            &mut spec.profile,
            types,
        );
        let size_rows = if is_taper { TAPER_SIZES } else { TAPPED_SIZES };
        let size_labels: Vec<&str> = size_rows.iter().map(|(s, _, _)| *s).collect();
        let mut current_size = size_rows
            .iter()
            .find(|(_, desig, _)| *desig == spec.designation)
            .map_or(size_rows[0].0, |(s, _, _)| *s)
            .to_owned();
        if draw_combo_row(
            ui,
            "Size",
            "##hole-thread-size",
            &mut current_size,
            &size_labels,
        ) && let Some((_, designation, tap_diam)) =
            size_rows.iter().find(|(s, _, _)| *s == current_size)
        {
            spec.designation = (*designation).into();
            self.diameter = (*tap_diam).into();
        }
        crate::theme::property_label(ui, "Designation");
        ui.text(&spec.designation);
        if !is_taper {
            ui.same_line_with_spacing(0.0, 8.0);
            ui.checkbox("Full Depth", &mut spec.full_depth);
            crate::theme::property_label(ui, "Thread Dir");
            let half = ((ui.content_region_avail()[0] - 4.0) * 0.5).max(40.0);
            if toggle_button(ui, "Right", !spec.left_hand, false, [half, 20.0]) {
                spec.left_hand = false;
            }
            ui.same_line_with_spacing(0.0, 4.0);
            if toggle_button(ui, "Left", spec.left_hand, false, [half, 20.0]) {
                spec.left_hand = true;
            }
        }
        self.thread = Some(spec);
    }

    pub(super) fn draw_behavior(&mut self, ui: &Ui) {
        fc::draw_termination_controls(
            ui,
            "##hole-term",
            &mut self.termination,
            self.termination_surface.as_ref(),
        );
        fc::draw_bool_toggle_row(
            ui,
            "Direction",
            "Default",
            "Flipped",
            &mut self.direction_flipped,
        );
        if self.termination == GuiHoleTermination::Distance {
            fc::draw_bool_toggle_row(
                ui,
                "Drill Point",
                "Flat",
                "Angle",
                &mut self.drill_point_angled,
            );
        }
        ui.checkbox("Extend Start", &mut self.extend_start);
    }

    pub(super) fn draw_dimensions(&mut self, ui: &Ui, local_error: Option<&str>) -> bool {
        let mut enter = false;
        let bad_seat = local_error.is_some_and(|e| e.contains("Seat") || e.contains("Countersink"));
        enter |= numeric_row(
            ui,
            "Diameter",
            &mut self.diameter,
            local_error.is_some_and(|e| e.contains("Hole diameter")),
        );
        if self.termination == GuiHoleTermination::Distance {
            enter |= numeric_row(
                ui,
                "Depth",
                &mut self.depth,
                local_error.is_some_and(|e| e.contains("Hole depth")),
            );
        }
        match self.seat {
            GuiHoleSeatKind::None => {}
            GuiHoleSeatKind::Counterbore | GuiHoleSeatKind::Spotface => {
                enter |= numeric_row(ui, "Seat Diameter", &mut self.seat_diameter, bad_seat);
                enter |= numeric_row(ui, "Seat Depth", &mut self.seat_depth, bad_seat);
            }
            GuiHoleSeatKind::Countersink => {
                enter |= numeric_row(ui, "Seat Diameter", &mut self.seat_diameter, bad_seat);
                enter |= numeric_row(ui, "Seat Angle", &mut self.seat_angle, bad_seat);
            }
        }
        if self.termination == GuiHoleTermination::Distance && self.drill_point_angled {
            enter |= numeric_row(
                ui,
                "Point Angle",
                &mut self.drill_point_angle,
                local_error.is_some_and(|e| e.contains("Drill point")),
            );
        }
        enter
    }
}
