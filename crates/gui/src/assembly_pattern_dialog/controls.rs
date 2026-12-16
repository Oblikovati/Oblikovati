// SPDX-License-Identifier: GPL-2.0-only
//! UI controls for the Pattern Component / Edit Component Pattern dialog.
use super::{ActiveSelector, AssemblyPatternDialog};
use crate::declarative::view_models::assembly_dialogs::{
    GuiAssemblyCircularOrientation as AssemblyCircularOrientation,
    GuiAssemblyCircularPositioning as AssemblyCircularPositioning,
    GuiAssemblyPatternMode as AssemblyPatternMode,
};
use imgui::Ui;

impl AssemblyPatternDialog {
    pub(super) fn draw_contents(
        &mut self,
        ui: &Ui,
        commit_requested: &mut bool,
        cancel_requested: &mut bool,
    ) {
        self.draw_component_selector(ui);
        ui.separator();
        self.draw_mode_buttons(ui);
        ui.separator();
        match self.mode {
            AssemblyPatternMode::Associative => self.draw_associative_controls(ui),
            AssemblyPatternMode::Rectangular => self.draw_rectangular_controls(ui),
            AssemblyPatternMode::Circular => self.draw_circular_controls(ui),
        }
        ui.separator();
        self.draw_footer(ui, commit_requested, cancel_requested);
    }

    fn draw_component_selector(&mut self, ui: &Ui) {
        let active = self.active_selector == ActiveSelector::Component;
        let clicked = ui
            .selectable_config("Components")
            .selected(active)
            .size([96., 0.])
            .build();
        crate::accessibility::record_button(ui, "Components", true);
        if clicked {
            self.active_selector = ActiveSelector::Component;
        }
        ui.same_line();
        if self.seed_occurrence.is_empty() {
            ui.text_disabled("Select component");
        } else {
            ui.text(&self.seed_occurrence);
        }
    }

    fn draw_mode_buttons(&mut self, ui: &Ui) {
        for (idx, (label, mode)) in [
            ("Associative", AssemblyPatternMode::Associative),
            ("Rectangular", AssemblyPatternMode::Rectangular),
            ("Circular", AssemblyPatternMode::Circular),
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line();
            }
            let clicked = ui
                .selectable_config(label)
                .selected(self.mode == mode)
                .size([90., 0.])
                .build();
            crate::accessibility::record_button(ui, label, true);
            if clicked {
                self.mode = mode;
                self.active_selector = match mode {
                    AssemblyPatternMode::Associative => ActiveSelector::FeaturePattern,
                    AssemblyPatternMode::Rectangular => ActiveSelector::ColumnDirection,
                    AssemblyPatternMode::Circular => ActiveSelector::CircularAxis,
                };
            }
        }
    }

    fn draw_associative_controls(&mut self, ui: &Ui) {
        ui.text("Feature Pattern Select");
        crate::accessibility::record_list_item(ui, "Feature Pattern Select", true);
        let active = self.active_selector == ActiveSelector::FeaturePattern;
        let clicked = ui
            .selectable_config("Select Feature Pattern")
            .selected(active)
            .size([180., 0.])
            .build();
        crate::accessibility::record_button(ui, "Select Feature Pattern", true);
        if clicked {
            self.active_selector = ActiveSelector::FeaturePattern;
        }
    }

    fn draw_rectangular_controls(&mut self, ui: &Ui) {
        ui.text("Column");
        let col_active = self.active_selector == ActiveSelector::ColumnDirection;
        let col_clicked = ui
            .selectable_config("Column Direction")
            .selected(col_active)
            .size([130., 0.])
            .build();
        crate::accessibility::record_button(ui, "Column Direction", true);
        if col_clicked {
            self.active_selector = ActiveSelector::ColumnDirection;
        }
        ui.same_line();
        match self.column_axis {
            Some(axis) => ui.text(axis.label()),
            None => ui.text_disabled("Select direction"),
        }
        let col_en = self.column_axis.is_some();
        let col_disabled = ui.begin_disabled(!col_en);
        ui.set_next_item_width(90.);
        ui.input_text("Column Count", &mut self.column_count_text)
            .build();
        crate::accessibility::record_input(ui, "Column Count", col_en);
        ui.set_next_item_width(110.);
        ui.input_text("Column Spacing", &mut self.column_spacing_text)
            .build();
        crate::accessibility::record_input(ui, "Column Spacing", col_en);
        drop(col_disabled);

        ui.separator();
        ui.text("Row");
        let row_active = self.active_selector == ActiveSelector::RowDirection;
        let row_clicked = ui
            .selectable_config("Row Direction")
            .selected(row_active)
            .size([130., 0.])
            .build();
        crate::accessibility::record_button(ui, "Row Direction", true);
        if row_clicked {
            self.active_selector = ActiveSelector::RowDirection;
        }
        ui.same_line();
        match self.row_axis {
            Some(axis) => ui.text(axis.label()),
            None => ui.text_disabled("Select direction"),
        }
        let row_en = self.row_axis.is_some();
        let row_disabled = ui.begin_disabled(!row_en);
        ui.set_next_item_width(90.);
        ui.input_text("Row Count", &mut self.row_count_text).build();
        crate::accessibility::record_input(ui, "Row Count", row_en);
        ui.set_next_item_width(110.);
        ui.input_text("Row Spacing", &mut self.row_spacing_text)
            .build();
        crate::accessibility::record_input(ui, "Row Spacing", row_en);
        drop(row_disabled);
    }

    fn draw_circular_controls(&mut self, ui: &Ui) {
        let picking_radius = self.active_selector == ActiveSelector::RadiusPoint;
        ui.text("Placement");
        crate::accessibility::record_list_item(ui, "Placement", !picking_radius);
        let placement_disabled = ui.begin_disabled(picking_radius);
        let axis_active = self.active_selector == ActiveSelector::CircularAxis;
        let axis_clicked = ui
            .selectable_config("Axis")
            .selected(axis_active)
            .size([80., 0.])
            .build();
        crate::accessibility::record_button(ui, "Axis", !picking_radius);
        if axis_clicked {
            self.active_selector = ActiveSelector::CircularAxis;
        }
        ui.same_line();
        match self.circular_axis {
            Some(axis) => ui.text(axis.label()),
            None => ui.text_disabled("Select axis"),
        }
        ui.same_line();
        let axis_en = self.circular_axis.is_some() && !picking_radius;
        let flip_disabled = ui.begin_disabled(self.circular_axis.is_none());
        if crate::accessibility::button(ui, "Flip Direction", [0., 0.], axis_en) {
            self.circular_reversed = !self.circular_reversed;
        }
        drop(flip_disabled);

        let fields_disabled = ui.begin_disabled(self.circular_axis.is_none());
        ui.set_next_item_width(90.);
        ui.input_text("Count", &mut self.circular_count_text)
            .build();
        crate::accessibility::record_input(ui, "Count", axis_en);
        ui.set_next_item_width(110.);
        ui.input_text("Angle", &mut self.circular_angle_text)
            .build();
        crate::accessibility::record_input(ui, "Angle", axis_en);
        drop(fields_disabled);

        crate::accessibility::radio_button(
            ui,
            "Incremental",
            &mut self.circular_positioning,
            AssemblyCircularPositioning::Incremental,
            !picking_radius,
        );
        ui.same_line();
        crate::accessibility::radio_button(
            ui,
            "Fitted",
            &mut self.circular_positioning,
            AssemblyCircularPositioning::Fitted,
            !picking_radius,
        );
        drop(placement_disabled);

        ui.separator();
        ui.text("Orientation");
        crate::accessibility::record_list_item(ui, "Orientation", true);
        crate::accessibility::radio_button(
            ui,
            "Rotational",
            &mut self.circular_orientation,
            AssemblyCircularOrientation::Rotational,
            true,
        );
        ui.same_line();
        crate::accessibility::radio_button(
            ui,
            "Fixed",
            &mut self.circular_orientation,
            AssemblyCircularOrientation::Fixed,
            true,
        );
        let radius_en = self.circular_orientation == AssemblyCircularOrientation::Fixed;
        let radius_disabled = ui.begin_disabled(!radius_en);
        if crate::accessibility::button(ui, "Radius Point", [110., 0.], radius_en) {
            self.active_selector = ActiveSelector::RadiusPoint;
        }
        ui.same_line();
        if let Some(point) = &self.circular_radius_point {
            ui.text(point);
        } else {
            ui.text_disabled("Select point");
        }
        drop(radius_disabled);
    }

    fn draw_footer(&mut self, ui: &Ui, commit_requested: &mut bool, cancel_requested: &mut bool) {
        let ok_en = self.can_commit();
        let ok_disabled = ui.begin_disabled(!ok_en);
        if crate::accessibility::button(ui, "OK", [68., 0.], ok_en) {
            *commit_requested = true;
        }
        drop(ok_disabled);
        ui.same_line();
        if crate::accessibility::button(ui, "Cancel", [68., 0.], true) {
            *cancel_requested = true;
        }
        ui.same_line();
        let _ = crate::accessibility::button(ui, "Help", [56., 0.], true);
    }
}

pub(crate) fn forward_origin_pick(
    state: &crate::GuiCommandState,
    picked_axis: Option<oblikovati_foundation::WorkAxisReference>,
    row: usize,
    actions: &mut Vec<crate::GuiShellAction>,
) {
    crate::browser_assembly_relationships::forward_origin_pick(state, row, actions);
    if !state.assembly_pattern_active {
        return;
    }
    use crate::declarative::view_models::assembly_dialogs::GuiAssemblyPatternAxis as AssemblyPatternAxis;
    use oblikovati_foundation::WorkAxisReference::{OriginX, OriginY, OriginZ};
    if let Some(axis) = picked_axis {
        let pattern_axis = match axis {
            OriginX => Some(AssemblyPatternAxis::X),
            OriginY => Some(AssemblyPatternAxis::Y),
            OriginZ => Some(AssemblyPatternAxis::Z),
            _ => None,
        };
        if let Some(pattern_axis) = pattern_axis {
            actions.push(crate::GuiShellAction::AssemblyPattern(
                crate::GuiAssemblyPatternAction::PickOriginAxis(pattern_axis),
            ));
        }
    } else if *crate::browser::ORIGIN_ROWS.get(row).unwrap_or(&"") == "Center Point" {
        actions.push(crate::GuiShellAction::AssemblyPattern(
            crate::GuiAssemblyPatternAction::PickOriginCenter,
        ));
    }
}

pub(crate) fn draw_viewport_overlay(ui: &Ui, request: &crate::GuiFrameRequest) {
    let Some(arrow) = request
        .commands
        .assembly_pattern_preview
        .as_ref()
        .and_then(|p| p.circular_arrow)
    else {
        return;
    };
    let scale = request.layout_scale();
    let center = match arrow.center_pixel {
        Some([px, py]) => [px as f32 / scale[0], py as f32 / scale[1]],
        None => [
            request.extent[0] as f32 / (2.0 * scale[0]),
            request.extent[1] as f32 / (2.0 * scale[1]),
        ],
    };
    let list = ui.get_background_draw_list();
    let color = [0.18, 0.56, 1.0, 0.95];
    let radius = 44.0_f32;
    let segments = 18_usize;
    let start_angle = -std::f32::consts::FRAC_PI_3;
    let end_angle = std::f32::consts::FRAC_PI_3;
    let mut prev = [
        center[0] + radius * start_angle.cos(),
        center[1] + radius * start_angle.sin(),
    ];
    for step in 1..=segments {
        let t = step as f32 / segments as f32;
        let angle = start_angle + (end_angle - start_angle) * t;
        let next = [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ];
        list.add_line(prev, next, color).thickness(2.5).build();
        prev = next;
    }
    let tip_angle = if arrow.reversed {
        end_angle
    } else {
        start_angle
    };
    let tip = [
        center[0] + radius * tip_angle.cos(),
        center[1] + radius * tip_angle.sin(),
    ];
    let dir_y = if arrow.reversed { 1.0_f32 } else { -1.0_f32 };
    let wing_left = [tip[0] - 8.0, tip[1] - dir_y * 10.0];
    let wing_right = [tip[0] + 5.0, tip[1] - dir_y * 10.0];
    list.add_triangle(tip, wing_left, wing_right, color)
        .filled(true)
        .build();
}

pub(super) fn format_mm(mm: f64) -> String {
    if (mm - mm.round()).abs() < 1e-6 {
        format!("{} mm", mm.round() as i64)
    } else {
        format!("{mm:.2} mm")
    }
}

pub(super) fn format_deg(deg: f64) -> String {
    if (deg - deg.round()).abs() < 1e-6 {
        format!("{} deg", deg.round() as i64)
    } else {
        format!("{deg:.2} deg")
    }
}

pub(super) fn parse_count(text: &str) -> Option<u32> {
    text.trim().parse::<u32>().ok().filter(|&n| n >= 1)
}

pub(super) fn parse_positive_mm(text: &str) -> Option<f64> {
    let cleaned = text.trim().trim_end_matches("mm").trim();
    cleaned
        .parse::<f64>()
        .ok()
        .filter(|&v| v.is_finite() && v > 0.0)
}

pub(super) fn parse_positive_deg(text: &str) -> Option<f64> {
    let cleaned = text
        .trim()
        .trim_end_matches("deg")
        .trim_end_matches('°')
        .trim();
    cleaned
        .parse::<f64>()
        .ok()
        .filter(|&v| v.is_finite() && v > 0.0)
}
