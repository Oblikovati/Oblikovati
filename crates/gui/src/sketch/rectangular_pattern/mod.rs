// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Rectangular Pattern dockable dialog, selection stages, and preview synchronization.
mod controls;
pub mod types;
pub(crate) mod validation;

use crate::declarative::view_models::sketch::{
    GuiSketchPatternBoundaryInclusion as SketchPatternBoundaryInclusion,
    GuiSketchRectangularPatternBoundary as SketchRectangularPatternBoundary,
    GuiSketchRectangularPatternOptions as SketchRectangularPatternOptions,
    GuiSketchRectangularPatternRequest as SketchRectangularPatternRequest, axis_factor,
};
use crate::dockable_window::DockableWindow;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_foundation::SketchLocalEntityId as SketchEntityId;
use std::collections::BTreeSet;
use types::{GuiSketchPatternPickMode, GuiSketchPatternPickPayload};
use validation::{
    format_count, format_spacing, normalize_spacing_expression, parse_count,
    parse_numeric_length_prefix, spacing_is_valid,
};

pub(crate) use controls::ribbon_button;
pub(crate) use types::draw_overlay;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PatternToolStage {
    #[default]
    Geometry,
    Direction1,
    Direction2,
    Boundary,
    OccurrenceBasePoint,
    Suppress,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InvalidField {
    Count(usize),
    Spacing(usize),
}

#[derive(Default)]
pub(crate) struct RectangularPatternDialog {
    pub(super) document: Option<u64>,
    dock_state: crate::dockable_lifecycle::DockableState,
    pub(super) stage: PatternToolStage,
    pub(super) seed: Vec<SketchEntityId>,
    pub(super) dir_enabled: [bool; 2],
    pub(super) count_text: [String; 2],
    pub(super) spacing: [String; 2],
    pub(super) reverse: [bool; 2],
    pub(super) symmetric: [bool; 2],
    pub(super) directions: [[f64; 2]; 2],
    pub(super) associative: bool,
    pub(super) fitted: bool,
    pub(super) suppressed: BTreeSet<[u32; 2]>,
    pub(super) boundary: SketchRectangularPatternBoundary,
    pub(super) options_expanded: bool,
    pub(super) range_warning_open: bool,
    pub(super) last_invalid_field: Option<InvalidField>,
    pub(super) focus_field: Option<InvalidField>,
    pub(super) boundary_context_pos: Option<[f32; 2]>,
    pub(super) edit: Option<crate::GuiBrowserRectangularPattern>,
    last_preview: Option<SketchRectangularPatternRequest>,
    last_pick_mode: Option<GuiSketchPatternPickMode>,
    last_pick_seq: u64,
    pub(super) pending: Option<Option<(u64, bool)>>,
}

impl DockableWindow for RectangularPatternDialog {}

impl RectangularPatternDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Rectangular Pattern", &self.dock_state)
    }

    fn set_document(&mut self, document: Option<u64>) {
        self.document = document;
        self.dock_state.set_open(document.is_some());
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        self.set_document(state.document);
        let preselected: Vec<SketchEntityId> = state
            .sketch_selection
            .entities
            .iter()
            .map(|(_, id)| *id)
            .collect();
        let has_preselected = !preselected.is_empty();
        self.seed = preselected;
        self.stage = PatternToolStage::Geometry;
        self.dir_enabled = [has_preselected, false];
        self.count_text = ["2".into(), "1".into()];
        self.spacing = ["10 mm".into(), "10 mm".into()];
        self.reverse = [false; 2];
        self.symmetric = [false; 2];
        self.directions = [[1., 0.], [0., 1.]];
        self.associative = true;
        self.fitted = false;
        self.suppressed.clear();
        self.boundary = SketchRectangularPatternBoundary::default();
        self.options_expanded = false;
        self.range_warning_open = false;
        self.last_invalid_field = None;
        self.focus_field = None;
        self.boundary_context_pos = None;
        self.edit = None;
        self.last_preview = None;
        self.last_pick_mode = None;
        self.last_pick_seq = state
            .sketch_pattern_ui
            .pick
            .as_ref()
            .map_or(0, |p| p.sequence);
        self.pending = None;
    }

    pub(crate) fn open_edit(
        &mut self,
        state: &GuiCommandState,
        sketch: oblikovati_foundation::DocumentSketchId,
        pattern: SketchEntityId,
    ) {
        let Some(row) = state.browser.as_ref().and_then(|browser| {
            browser
                .rectangular_patterns
                .iter()
                .find(|row| row.sketch == sketch && row.pattern.id == pattern)
        }) else {
            return;
        };
        let Ok(spacing) = &row.spacing else {
            return;
        };
        let def = &row.pattern.definition;
        self.set_document(state.document);
        self.seed = def.seed.clone();
        self.stage = PatternToolStage::Geometry;
        let dir2_active = def.options.direction2_enabled || def.counts[1] > 1;
        self.dir_enabled = [true, dir2_active];
        // Scenario 10 observation: reopening a count-one Direction 1 pattern shows 2 and previews another column.
        let display_c0 = if def.counts[0] == 1 { 2 } else { def.counts[0] };
        self.count_text = [
            format_count(display_c0, def.options.count_values.map(|c| c[0])),
            if dir2_active {
                format_count(def.counts[1], def.options.count_values.map(|c| c[1]))
            } else {
                "1".into()
            },
        ];
        self.spacing = [format_spacing(&spacing[0]), format_spacing(&spacing[1])];
        self.associative = true;
        self.fitted = def.fitted;
        self.symmetric = def.options.symmetric;
        self.directions = def.directions;
        self.reverse = [false; 2];
        for axis in 0..2 {
            let mut negative_axis = [0.; 2];
            negative_axis[axis] = -1.;
            if self.directions[axis] == negative_axis {
                self.directions[axis] = self.directions[axis].map(|value| -value);
                self.reverse[axis] = true;
            }
        }
        self.suppressed = def.suppressed.clone();
        self.boundary = def.options.boundary.clone().unwrap_or_default();
        self.options_expanded = false;
        self.range_warning_open = false;
        self.last_invalid_field = None;
        self.focus_field = None;
        self.boundary_context_pos = None;
        self.edit = Some(row.clone());
        self.last_preview = None;
        self.last_pick_mode = None;
        self.last_pick_seq = state
            .sketch_pattern_ui
            .pick
            .as_ref()
            .map_or(0, |p| p.sequence);
        self.pending = None;
    }

    pub(crate) fn sync_before_docking(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document != state.document
            || state.authoring != GuiAuthoringContext::Sketch
            || self
                .edit
                .as_ref()
                .is_some_and(|row| state.active_sketch != Some(row.sketch))
        {
            self.close(actions);
        }
        self.observe_result(state, actions);
        self.consume_pick(state);
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.sketch_pattern_ui.pick else {
            return;
        };
        if pick.sequence <= self.last_pick_seq {
            return;
        }
        self.last_pick_seq = pick.sequence;
        match &pick.payload {
            GuiSketchPatternPickPayload::Geometry(id) => {
                if !self.seed.contains(id) {
                    self.seed.push(*id);
                }
            }
            GuiSketchPatternPickPayload::Direction1 { direction, .. } => {
                self.directions[0] = *direction;
                self.reverse[0] = false;
                if !self.dir_enabled[0] {
                    self.dir_enabled[0] = true;
                    self.count_text[0] = "2".into();
                    self.spacing[0] = "10 mm".into();
                }
            }
            GuiSketchPatternPickPayload::Direction2 { direction, .. } => {
                self.directions[1] = *direction;
                self.reverse[1] = false;
                if !self.dir_enabled[1] {
                    self.dir_enabled[1] = true;
                    self.count_text[1] = "2".into();
                    self.spacing[1] = "10 mm".into();
                }
            }
            GuiSketchPatternPickPayload::Boundary(region) => {
                if !region.is_empty() && !self.boundary.regions.contains(region) {
                    self.boundary.regions.push(region.clone());
                }
            }
            GuiSketchPatternPickPayload::OccurrenceBasePoint { entity, position } => {
                self.boundary.base_point = Some(*position);
                self.boundary.base_point_entity = Some(*entity);
            }
            GuiSketchPatternPickPayload::Suppress(index) => {
                if *index != [0, 0] && !self.suppressed.remove(index) {
                    self.suppressed.insert(*index);
                }
            }
            GuiSketchPatternPickPayload::BoundaryContextMenu(pos) => {
                self.boundary_context_pos = Some(*pos);
            }
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync_before_docking(state, actions);
        if self.document.is_none() {
            return;
        }
        Self::fit_dockable(ui, "Rectangular Pattern", [1020., 60.], [360., 640.]);
        let mut open = true;
        Self::dockable_window(ui, "Rectangular Pattern", &mut open).build(|| {
            self.draw_contents(ui, state, actions);
        });
        if !open {
            self.close(actions);
        }
    }

    pub(super) fn can_click_ok(&self) -> bool {
        if self.seed.is_empty() || !self.dir_enabled[0] {
            return false;
        }
        if !self.boundary.regions.is_empty()
            && self.boundary.inclusion == SketchPatternBoundaryInclusion::OccurrenceBasePoints
            && self.boundary.base_point.is_none()
        {
            return false;
        }
        true
    }

    pub(super) fn first_invalid_field(&self) -> Option<InvalidField> {
        for axis in 0..2 {
            if !self.dir_enabled[axis] {
                continue;
            }
            if parse_count(&self.count_text[axis]).is_none() {
                return Some(InvalidField::Count(axis));
            }
            if !spacing_is_valid(&self.spacing[axis]) {
                return Some(InvalidField::Spacing(axis));
            }
        }
        None
    }

    pub(super) fn current_suppress_offsets(&self) -> Vec<([u32; 2], [f64; 2])> {
        let c0 = parse_count(&self.count_text[0]).map_or(1, |p| p.integer);
        let c1 = if self.dir_enabled[1] {
            parse_count(&self.count_text[1]).map_or(1, |p| p.integer)
        } else {
            1
        };
        let s0 = parse_numeric_length_prefix(&self.spacing[0]).unwrap_or(10.0) / 10.0;
        let s1 = parse_numeric_length_prefix(&self.spacing[1]).unwrap_or(10.0) / 10.0;
        let mut dirs = self.directions;
        for (axis, dir) in dirs.iter_mut().enumerate() {
            if self.reverse[axis] {
                *dir = dir.map(|v| -v);
            }
        }
        let mut out = Vec::new();
        for col in 0..c0 {
            for row in 0..c1 {
                if [col, row] == [0, 0] {
                    continue;
                }
                let f0 = axis_factor(col, c0, self.fitted, self.symmetric[0], None);
                let f1 = axis_factor(row, c1, self.fitted, self.symmetric[1], None);
                let dx = dirs[0][0] * s0 * f0 + dirs[1][0] * s1 * f1;
                let dy = dirs[0][1] * s0 * f0 + dirs[1][1] * s1 * f1;
                out.push(([col, row], [dx, dy]));
            }
        }
        out
    }

    pub(crate) fn request(
        &self,
        state: &GuiCommandState,
    ) -> Option<SketchRectangularPatternRequest> {
        if !self.can_click_ok() || self.first_invalid_field().is_some() {
            return None;
        }
        let p0 = parse_count(&self.count_text[0])?;
        let p1 = if self.dir_enabled[1] {
            parse_count(&self.count_text[1])?
        } else {
            validation::ParsedCount {
                value: 1.0,
                integer: 1,
                is_fractional: false,
            }
        };
        let counts = [p0.integer, p1.integer];
        let seed = if !self.seed.is_empty() {
            self.seed.clone()
        } else {
            state
                .sketch_selection
                .entities
                .iter()
                .map(|(_, id)| *id)
                .collect()
        };
        if seed.is_empty() {
            return None;
        }
        let mut directions = self.directions;
        for (axis, direction) in directions.iter_mut().enumerate() {
            if self.reverse[axis] {
                *direction = direction.map(|value| -value);
            }
        }
        let spacing = [
            normalize_spacing_expression(&self.spacing[0]),
            normalize_spacing_expression(&self.spacing[1]),
        ];
        if spacing.iter().any(|s| s.is_empty()) {
            return None;
        }
        let count_values = if p0.is_fractional || p1.is_fractional {
            Some([p0.value, p1.value])
        } else {
            None
        };
        let boundary = if self.boundary.regions.is_empty() {
            None
        } else {
            Some(self.boundary.clone())
        };
        let suppressed = self
            .suppressed
            .iter()
            .copied()
            .filter(|idx| *idx != [0, 0] && idx[0] < counts[0] && idx[1] < counts[1])
            .collect();
        Some(SketchRectangularPatternRequest {
            seed,
            counts,
            directions,
            spacing,
            fitted: self.fitted,
            suppressed,
            associative: self.associative,
            options: SketchRectangularPatternOptions {
                symmetric: self.symmetric,
                direction2_enabled: self.dir_enabled[1],
                count_values,
                boundary,
                boundary_excluded: BTreeSet::new(),
            },
        })
    }

    pub(super) fn update_preview(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mode = self.pick_mode();
        if self.last_pick_mode != mode {
            self.last_pick_mode = mode.clone();
            actions.push(GuiShellAction::SketchPatternPickMode(mode));
        }
        let request = self.request(state);
        if self.last_preview != request {
            self.last_preview = request.clone();
            actions.push(match (self.edit.as_ref(), request) {
                (Some(row), Some(request)) => GuiShellAction::PreviewSketchPatternEdit {
                    pattern: row.pattern.id,
                    request,
                },
                (_, request) => GuiShellAction::PreviewSketchPattern(request),
            });
        }
    }

    fn observe_result(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if !self
            .pending
            .is_some_and(|before| before != state.sketch_pattern_created)
        {
            return;
        }
        if state
            .sketch_pattern_created
            .is_some_and(|(_, success)| success)
        {
            self.close(actions);
        } else {
            self.pending = None;
        }
    }

    pub(super) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.is_some() {
            self.set_document(None);
            actions.push(GuiShellAction::PreviewSketchPattern(None));
            actions.push(GuiShellAction::SketchPatternPickMode(None));
        }
        self.last_preview = None;
        self.last_pick_mode = None;
        self.edit = None;
        self.pending = None;
        self.range_warning_open = false;
        self.boundary_context_pos = None;
    }
}

#[cfg(test)]
mod tests;
