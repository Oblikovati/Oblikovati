// SPDX-License-Identifier: GPL-2.0-only
//! Properties panel controls for Part Rectangular Pattern (#3918).
use super::types::{
    GuiPatternIrregularRow, GuiPatternSelectionTarget, GuiRectangularPatternPreview,
};
use super::{DraftBoundary, PartRectangularPatternDialog, parse_positive_count};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::rectangular_pattern::{
    PatternBoundaryInclusion, PatternCreationMethod, PatternOrientation, PatternTargetMode,
    RectangularDistribution,
};

const DISTRIBUTIONS: [RectangularDistribution; 3] = [
    RectangularDistribution::Spacing,
    RectangularDistribution::Distance,
    RectangularDistribution::CurveLength,
];
const CREATION_METHODS: [PatternCreationMethod; 3] = [
    PatternCreationMethod::Optimized,
    PatternCreationMethod::Identical,
    PatternCreationMethod::Adjust,
];
const ORIENTATIONS: [PatternOrientation; 2] = [
    PatternOrientation::Identical,
    PatternOrientation::Direction1,
];
const INCLUSIONS: [PatternBoundaryInclusion; 3] = [
    PatternBoundaryInclusion::AllInside,
    PatternBoundaryInclusion::Centroid,
    PatternBoundaryInclusion::OccurrenceBase,
];

impl PartRectangularPatternDialog {
    pub(super) fn draw_input_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if !ui.collapsing_header("Input Geometry", imgui::TreeNodeFlags::DEFAULT_OPEN) {
            return;
        }
        let avail = ui.content_region_avail()[0].max(160.0);
        let half = (avail - 6.0) * 0.5;
        if toggle_button(
            ui,
            "Features##rp-mode-feat",
            self.mode == PatternTargetMode::Features,
            [half, 22.0],
        ) {
            self.mode = PatternTargetMode::Features;
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if toggle_button(
            ui,
            "Solids##rp-mode-solid",
            self.mode == PatternTargetMode::Solid,
            [half, 22.0],
        ) {
            self.mode = PatternTargetMode::Solid;
        }
        let count = self.sources.len();
        let label = if count == 0 {
            if self.mode == PatternTargetMode::Solid {
                "Select Solids##rp-sources".to_string()
            } else {
                "Select Features##rp-sources".to_string()
            }
        } else if count == 1 {
            if self.mode == PatternTargetMode::Solid {
                "1 Solid##rp-sources".to_string()
            } else {
                "1 Feature##rp-sources".to_string()
            }
        } else if self.mode == PatternTargetMode::Solid {
            format!("{count} Solids##rp-sources")
        } else {
            format!("{count} Features##rp-sources")
        };
        let active = self.target == GuiPatternSelectionTarget::Features;
        let clear_w = if count > 0 { 44.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if count > 0 { 4.0 } else { 0.0 }).max(96.0);
        if selector_pill(ui, &label, count > 0, active, [pill_w, 22.0]) {
            self.set_target(GuiPatternSelectionTarget::Features, actions);
        }
        if count > 0 {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##rp-src-clear", [clear_w, 22.0]) {
                self.sources.clear();
            }
        }
    }

    pub(super) fn draw_direction_section(
        &mut self,
        ui: &Ui,
        axis: usize,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let title = if axis == 0 {
            "Direction A"
        } else {
            "Direction B"
        };
        if !ui.collapsing_header(title, imgui::TreeNodeFlags::DEFAULT_OPEN) {
            return;
        }
        let tag = if axis == 0 { "a" } else { "b" };
        let avail = ui.content_region_avail()[0].max(160.0);
        let dir_target = if axis == 0 {
            GuiPatternSelectionTarget::DirectionA
        } else {
            GuiPatternSelectionTarget::DirectionB
        };
        let axis_label = self.direction_axes[axis]
            .map(|dir| dir.label())
            .unwrap_or_else(|| format!("Select {title}"));
        let has_axis = self.direction_axes[axis].is_some();
        let flip_w = 44.0;
        let pill_w = (avail - flip_w - 4.0).max(96.0);
        if selector_pill(
            ui,
            &format!("{axis_label}##rp-dir-{tag}"),
            has_axis,
            self.target == dir_target,
            [pill_w, 22.0],
        ) {
            self.set_target(dir_target, actions);
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            &format!("Flip##rp-flip-{tag}"),
            self.direction_reversed[axis],
            [flip_w, 22.0],
        ) {
            self.direction_reversed[axis] = !self.direction_reversed[axis];
        }
        self.draw_direction_fields(ui, axis, tag);
        self.draw_irregular_rows(ui, axis, tag, actions);
    }

    fn draw_direction_fields(&mut self, ui: &Ui, axis: usize, tag: &str) {
        let count_valid = parse_positive_count(&self.counts[axis]).is_some();
        crate::theme::property_label(ui, &format!("Number {}", if axis == 0 { "A" } else { "B" }));
        let field_w =
            (ui.content_region_avail()[0] - if count_valid { 0.0 } else { 20.0 }).max(80.0);
        let border_col = (!count_valid).then(|| {
            widget_abi::push_style_color(
                ui,
                imgui::StyleColor::Border,
                crate::theme::error_accent(ui),
            )
        });
        let border_w =
            (!count_valid).then(|| ui.push_style_var(imgui::StyleVar::FrameBorderSize(1.5)));
        ui.set_next_item_width(field_w);
        {
            let _numeric = crate::ui_scale::numeric_font(ui);
            ui.input_text(&format!("##rp-count-{tag}"), &mut self.counts[axis])
                .build();
        }
        drop(border_w);
        drop(border_col);
        if !count_valid {
            crate::feature_properties::draw_error_badge(ui, "Count must be >= 1");
        }
        crate::theme::property_label(
            ui,
            &format!("Distribution {}", if axis == 0 { "A" } else { "B" }),
        );
        ui.set_next_item_width(-1.0);
        if let Some(_combo) =
            ui.begin_combo(format!("##rp-dist-{tag}"), self.distribution[axis].label())
        {
            for choice in DISTRIBUTIONS {
                if ui
                    .selectable_config(choice.label())
                    .selected(self.distribution[axis] == choice)
                    .build()
                {
                    self.distribution[axis] = choice;
                }
            }
        }
        crate::theme::property_label(
            ui,
            &format!("Distance {}", if axis == 0 { "A" } else { "B" }),
        );
        ui.set_next_item_width(-1.0);
        {
            let _numeric = crate::ui_scale::numeric_font(ui);
            ui.input_text(&format!("##rp-dist-val-{tag}"), &mut self.distances[axis])
                .build();
        }
        ui.checkbox(format!("Midplane##rp-mid-{tag}"), &mut self.mid_plane[axis]);
    }

    fn draw_irregular_rows(
        &mut self,
        ui: &Ui,
        axis: usize,
        tag: &str,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.same_line_with_spacing(0.0, 8.0);
        if widget_abi::button(
            ui,
            &format!(
                "+ Irregular {}##rp-add-irreg-{tag}",
                if axis == 0 { "A" } else { "B" }
            ),
            [0.0, 22.0],
        ) {
            let row_idx = self.irregular[axis].len();
            self.irregular[axis].push(GuiPatternIrregularRow {
                members: Vec::new(),
                distance: "5 mm".into(),
            });
            self.set_target(
                GuiPatternSelectionTarget::IrregularMember { axis, row: row_idx },
                actions,
            );
        }
        let mut remove_idx = None;
        let row_count = self.irregular[axis].len();
        for idx in 0..row_count {
            let member_count = self.irregular[axis][idx].members.len();
            let member_label = if member_count == 0 {
                format!("Select Members##rp-irreg-mem-{tag}-{idx}")
            } else if member_count == 1 {
                format!("1 Member##rp-irreg-mem-{tag}-{idx}")
            } else {
                format!("{member_count} Members##rp-irreg-mem-{tag}-{idx}")
            };
            let target = GuiPatternSelectionTarget::IrregularMember { axis, row: idx };
            let active = self.target == target;
            if selector_pill(ui, &member_label, member_count > 0, active, [110.0, 22.0]) {
                self.set_target(target, actions);
            }
            ui.same_line_with_spacing(0.0, 4.0);
            ui.set_next_item_width(72.0);
            {
                let _numeric = crate::ui_scale::numeric_font(ui);
                ui.input_text(
                    &format!("##rp-irreg-dist-{tag}-{idx}"),
                    &mut self.irregular[axis][idx].distance,
                )
                .build();
            }
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(
                ui,
                &format!("Remove##rp-irreg-rm-{tag}-{idx}"),
                [52.0, 22.0],
            ) {
                remove_idx = Some(idx);
            }
        }
        if let Some(idx) = remove_idx {
            self.irregular[axis].remove(idx);
            if matches!(
                self.target,
                GuiPatternSelectionTarget::IrregularMember { axis: a, .. } if a == axis
            ) {
                self.set_target(GuiPatternSelectionTarget::Features, actions);
            }
        }
    }

    pub(super) fn draw_extents_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if !ui.collapsing_header("Extents", imgui::TreeNodeFlags::DEFAULT_OPEN) {
            return;
        }
        let avail = ui.content_region_avail()[0].max(160.0);
        let has_boundary = self.boundary.is_some();
        let label = if has_boundary {
            "1 Boundary##rp-boundary"
        } else {
            "Select Boundary##rp-boundary"
        };
        let clear_w = if has_boundary { 44.0 } else { 0.0 };
        let pill_w = (avail - clear_w - if has_boundary { 4.0 } else { 0.0 }).max(96.0);
        if selector_pill(
            ui,
            label,
            has_boundary,
            self.target == GuiPatternSelectionTarget::Boundary,
            [pill_w, 22.0],
        ) {
            self.set_target(GuiPatternSelectionTarget::Boundary, actions);
        }
        if has_boundary {
            ui.same_line_with_spacing(0.0, 4.0);
            if widget_abi::button(ui, "Clear##rp-boundary-clear", [clear_w, 22.0]) {
                self.boundary = None;
                return;
            }
        }
        let Some(boundary) = self.boundary.as_mut() else {
            return;
        };
        draw_boundary_details(ui, boundary, self.target, &mut self.pending_target);
    }

    pub(super) fn draw_advanced_section(&mut self, ui: &Ui, state: &GuiCommandState) {
        if !ui.collapsing_header("Advanced Properties", imgui::TreeNodeFlags::DEFAULT_OPEN) {
            return;
        }
        crate::theme::property_label(ui, "Creation Method");
        ui.set_next_item_width(-1.0);
        if let Some(_combo) = ui.begin_combo("##rp-creation-method", self.creation_method.label()) {
            for choice in CREATION_METHODS {
                if ui
                    .selectable_config(choice.label())
                    .selected(self.creation_method == choice)
                    .build()
                {
                    self.creation_method = choice;
                }
            }
        }
        crate::theme::property_label(ui, "Orientation");
        ui.set_next_item_width(-1.0);
        if let Some(_combo) = ui.begin_combo("##rp-orientation", self.orientation.label()) {
            for choice in ORIENTATIONS {
                if ui
                    .selectable_config(choice.label())
                    .selected(self.orientation == choice)
                    .build()
                {
                    self.orientation = choice;
                }
            }
        }
        if let Some(preview) = &state.rectangular_pattern_preview
            && let GuiRectangularPatternPreview::Failed(msg) = &preview.result
        {
            ui.text_colored(crate::theme::error_accent(ui), msg);
        }
    }
}

fn draw_boundary_details(
    ui: &Ui,
    boundary: &mut DraftBoundary,
    current_target: GuiPatternSelectionTarget,
    pending_target: &mut Option<GuiPatternSelectionTarget>,
) {
    crate::theme::property_label(ui, "Offset");
    ui.set_next_item_width(-1.0);
    {
        let _numeric = crate::ui_scale::numeric_font(ui);
        ui.input_text("##rp-boundary-offset", &mut boundary.offset)
            .build();
    }
    crate::theme::property_label(ui, "Inclusion");
    ui.set_next_item_width(-1.0);
    if let Some(_combo) = ui.begin_combo("##rp-boundary-inclusion", boundary.inclusion.label()) {
        for choice in INCLUSIONS {
            if ui
                .selectable_config(choice.label())
                .selected(boundary.inclusion == choice)
                .build()
            {
                boundary.inclusion = choice;
                if choice == PatternBoundaryInclusion::OccurrenceBase {
                    *pending_target = Some(GuiPatternSelectionTarget::OccurrenceBase);
                }
            }
        }
    }
    if boundary.inclusion == PatternBoundaryInclusion::OccurrenceBase {
        crate::theme::property_label(ui, "Occurrence Base");
        let has_point = boundary.occurrence_base.is_some();
        let point_label = if has_point {
            "1 Point##rp-occ-base"
        } else {
            "Select Point##rp-occ-base"
        };
        let avail = ui.content_region_avail()[0].max(120.0);
        if selector_pill(
            ui,
            point_label,
            has_point,
            current_target == GuiPatternSelectionTarget::OccurrenceBase,
            [avail, 22.0],
        ) {
            *pending_target = Some(GuiPatternSelectionTarget::OccurrenceBase);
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
