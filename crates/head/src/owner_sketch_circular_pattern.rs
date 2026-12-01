// SPDX-License-Identifier: GPL-2.0-only
//! State and GUI command routing for 2D Sketch Circular Pattern.
use super::super::*;
use crate::{HeadSketchEdit, sketch_tool::SketchToolState};
use oblikovati_gui::{
    GuiSketchCircularPatternAction, GuiSketchCircularPatternStage, GuiSketchCircularPatternStatus,
};
use oblikovati_model::{
    history::SketchCircularPatternRequest,
    sketch::{
        SketchCircularPatternDefinition, SketchEntityId, SketchPatternBoundary,
        SketchPatternBoundaryMode,
    },
};
use oblikovati_viewport::ViewportSketchPreview;
use std::collections::BTreeSet;

#[path = "owner_sketch_circular_pattern_edit.rs"]
mod edit;
#[path = "owner_sketch_circular_pattern_input.rs"]
mod input;
use edit::{parse_angle_radians, parse_count};

const RANGE_WARNING_TEXT: &str = "The expression evaluates out of the expected range";

pub(crate) struct SketchCircularPatternState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub editing_pattern: Option<SketchEntityId>,
    pub stage: GuiSketchCircularPatternStage,
    pub seed: Vec<SketchEntityId>,
    pub axis: Option<[f64; 2]>,
    pub count_text: String,
    pub count_value: Option<f64>,
    pub count_invalid: bool,
    pub angle_text: String,
    pub angle_radians: Option<f64>,
    pub angle_invalid: bool,
    pub reverse: bool,
    pub associative: bool,
    pub fitted: bool,
    pub symmetric: bool,
    pub expanded: bool,
    pub boundary: Option<SketchPatternBoundary>,
    pub boundary_mode: SketchPatternBoundaryMode,
    pub base_point: Option<[f64; 2]>,
    pub suppressed: BTreeSet<u32>,
    pub range_warning: Option<String>,
    pub preview: Option<ViewportSketchPreview>,
    pub preview_occurrence_count: usize,
    pub excluded_indices: Vec<u32>,
}

impl SketchCircularPatternState {
    pub(crate) fn accepts_geometry(&self) -> bool {
        matches!(self.stage, GuiSketchCircularPatternStage::Geometry)
    }

    pub(super) fn effective_count(&self) -> Option<u32> {
        self.count_value
            .filter(|v| v.is_finite() && *v >= 1.0)
            .map(|v| v.floor() as u32)
    }

    pub(super) fn current_definition(&self) -> Option<SketchCircularPatternDefinition> {
        let center = self.axis?;
        let count_f = self.count_value?;
        let count = self.effective_count()?;
        let sweep_radians = self.angle_radians?;
        if self.seed.is_empty() || self.count_invalid || self.angle_invalid {
            return None;
        }
        let count_value = if (count_f - f64::from(count)).abs() > 1e-9 {
            Some(count_f)
        } else {
            None
        };
        let boundary = self.boundary.as_ref().map(|b| SketchPatternBoundary {
            region: b.region.clone(),
            mode: self.boundary_mode,
            base_point: self.base_point,
        });
        Some(SketchCircularPatternDefinition {
            seed: self.seed.clone(),
            center,
            count,
            sweep_radians,
            suppressed: self.suppressed.clone(),
            count_value,
            fitted: self.fitted,
            reverse: self.reverse,
            symmetric: self.symmetric,
            boundary,
        })
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn sketch_circular_pattern_command(
        &mut self,
        action: GuiSketchCircularPatternAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchCircularPatternAction::Start => self.start_sketch_circular_pattern(),
            GuiSketchCircularPatternAction::Edit { sketch, pattern } => {
                self.edit_sketch_circular_pattern(sketch, pattern)
            }
            GuiSketchCircularPatternAction::SelectBrowserEntry { sketch, pattern } => {
                self.select_circular_pattern_browser_entry(sketch, pattern)
            }
            GuiSketchCircularPatternAction::SelectGeometry => {
                self.set_circular_pattern_stage(GuiSketchCircularPatternStage::Geometry)
            }
            GuiSketchCircularPatternAction::SelectAxis => {
                self.set_circular_pattern_stage(GuiSketchCircularPatternStage::Axis)
            }
            GuiSketchCircularPatternAction::SetCount(text) => self.set_circular_pattern_count(text),
            GuiSketchCircularPatternAction::SetAngle(text) => self.set_circular_pattern_angle(text),
            GuiSketchCircularPatternAction::ToggleReverse => self.toggle_circular_pattern_reverse(),
            GuiSketchCircularPatternAction::SetAssociative(value) => {
                self.mutate_circular_pattern(|tool| tool.associative = value)
            }
            GuiSketchCircularPatternAction::SetFitted(value) => {
                self.mutate_circular_pattern(|tool| tool.fitted = value)
            }
            GuiSketchCircularPatternAction::SetSymmetric(value) => {
                self.mutate_circular_pattern(|tool| tool.symmetric = value)
            }
            GuiSketchCircularPatternAction::ToggleExpanded => {
                self.mutate_circular_pattern(|tool| tool.expanded = !tool.expanded)
            }
            GuiSketchCircularPatternAction::SelectSuppress => {
                self.set_circular_pattern_stage(GuiSketchCircularPatternStage::Suppress)
            }
            GuiSketchCircularPatternAction::SelectBoundary => {
                self.set_circular_pattern_stage(GuiSketchCircularPatternStage::Boundary)
            }
            GuiSketchCircularPatternAction::SetBoundaryMode(mode) => {
                self.set_circular_pattern_boundary_mode(mode)
            }
            GuiSketchCircularPatternAction::SelectBasePoint => {
                self.set_circular_pattern_stage(GuiSketchCircularPatternStage::BasePoint)
            }
            GuiSketchCircularPatternAction::DismissRangeWarning => {
                self.mutate_circular_pattern(|tool| tool.range_warning = None)
            }
            GuiSketchCircularPatternAction::Ok => self.commit_sketch_circular_pattern(),
            GuiSketchCircularPatternAction::Cancel => self.cancel_sketch_circular_pattern(),
        }
    }

    fn start_sketch_circular_pattern(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_move_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_alias.clear();
        let tool = SketchCircularPatternState {
            edit,
            generation,
            editing_pattern: None,
            stage: GuiSketchCircularPatternStage::Geometry,
            seed: Vec::new(),
            axis: None,
            count_text: "6 ul".to_string(),
            count_value: Some(6.0),
            count_invalid: false,
            angle_text: "360.00 deg".to_string(),
            angle_radians: Some(std::f64::consts::TAU),
            angle_invalid: false,
            reverse: false,
            associative: true,
            fitted: true,
            symmetric: false,
            expanded: false,
            boundary: None,
            boundary_mode: SketchPatternBoundaryMode::Geometry,
            base_point: None,
            suppressed: BTreeSet::new(),
            range_warning: None,
            preview: None,
            preview_occurrence_count: 0,
            excluded_indices: Vec::new(),
        };
        self.sketch_tool = Some(SketchToolState::CircularPattern(Box::new(tool)));
        self.placement_notice("Circular Pattern: Select geometry".into());
        Ok(true)
    }

    fn set_circular_pattern_stage(
        &mut self,
        stage: GuiSketchCircularPatternStage,
    ) -> Result<bool, String> {
        self.mutate_circular_pattern(|tool| tool.stage = stage)
    }

    fn set_circular_pattern_count(&mut self, text: String) -> Result<bool, String> {
        self.mutate_circular_pattern(|tool| {
            tool.count_text = text.clone();
            match parse_count(&text) {
                Some(value) => {
                    tool.count_value = Some(value);
                    tool.count_invalid = false;
                }
                None => {
                    tool.count_value = None;
                    tool.count_invalid = true;
                }
            }
        })
    }

    fn set_circular_pattern_angle(&mut self, text: String) -> Result<bool, String> {
        self.mutate_circular_pattern(|tool| {
            tool.angle_text = text.clone();
            match parse_angle_radians(&text) {
                Some(radians) => {
                    tool.angle_radians = Some(radians);
                    tool.angle_invalid = false;
                }
                None => {
                    tool.angle_radians = None;
                    tool.angle_invalid = true;
                }
            }
        })
    }

    fn toggle_circular_pattern_reverse(&mut self) -> Result<bool, String> {
        self.mutate_circular_pattern(|tool| tool.reverse = !tool.reverse)
    }

    fn set_circular_pattern_boundary_mode(
        &mut self,
        mode: SketchPatternBoundaryMode,
    ) -> Result<bool, String> {
        self.mutate_circular_pattern(|tool| {
            tool.boundary_mode = mode;
            if let Some(boundary) = tool.boundary.as_mut() {
                boundary.mode = mode;
            }
            if mode == SketchPatternBoundaryMode::BasePoint && tool.base_point.is_none() {
                tool.stage = GuiSketchCircularPatternStage::BasePoint;
            }
        })
    }

    fn mutate_circular_pattern(
        &mut self,
        mutate: impl FnOnce(&mut SketchCircularPatternState),
    ) -> Result<bool, String> {
        let Some(SketchToolState::CircularPattern(mut tool)) = self.sketch_tool.take() else {
            return Ok(false);
        };
        mutate(&mut tool);
        self.rebuild_circular_pattern_preview(&mut tool);
        self.sketch_tool = Some(SketchToolState::CircularPattern(tool));
        Ok(true)
    }

    fn cancel_sketch_circular_pattern(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::CircularPattern(_))) {
            return Ok(false);
        }
        self.retire_sketch_tool()?;
        self.placement_notice("Ready".into());
        Ok(true)
    }

    fn commit_sketch_circular_pattern(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::CircularPattern(mut tool)) = self.sketch_tool.take() else {
            return Ok(false);
        };
        if tool.count_invalid
            || tool.count_value.is_none()
            || tool.angle_invalid
            || tool.angle_radians.is_none()
        {
            tool.range_warning = Some(RANGE_WARNING_TEXT.to_string());
            self.sketch_tool = Some(SketchToolState::CircularPattern(tool));
            return Ok(true);
        }
        let Some(mut def) = tool.current_definition() else {
            self.sketch_tool = Some(SketchToolState::CircularPattern(tool));
            return Ok(false);
        };
        if def.symmetric && def.effective_count() % 2 == 1 {
            def.reverse = false;
        }
        let angle_expr = format!("{:.6} deg", def.sweep_radians.to_degrees());
        let request = SketchCircularPatternRequest {
            seed: def.seed,
            center: def.center,
            count: def.count,
            count_value: def.count_value,
            angle: angle_expr,
            fitted: def.fitted,
            reverse: def.reverse,
            symmetric: def.symmetric,
            associative: tool.associative,
            boundary: def.boundary,
            suppressed: def.suppressed,
        };
        let edit = tool.edit;
        let outcome = if let Some(pattern_id) = tool.editing_pattern {
            self.files
                .commands(edit.document)
                .map_err(|cause| cause.to_string())?
                .run_projected(
                    "Edit circular sketch pattern",
                    |snapshot, ids| {
                        snapshot.edit_circular_pattern_from_expressions(
                            edit.sketch,
                            pattern_id,
                            request,
                            ids,
                        )
                    },
                    |_, _| Ok(()),
                )
                .map_err(|cause| cause.to_string())
        } else {
            self.files
                .commands(edit.document)
                .map_err(|cause| cause.to_string())?
                .run_projected(
                    "Create circular sketch pattern",
                    |snapshot, ids| {
                        snapshot.create_circular_pattern_from_expressions(edit.sketch, request, ids)
                    },
                    |_, _| Ok(()),
                )
                .map_err(|cause| cause.to_string())
        };
        if let Err(cause) = outcome {
            self.sketch_tool = Some(SketchToolState::CircularPattern(tool));
            return Err(cause);
        }
        let _ = self.clear_geometric_picks(edit);
        self.placement_notice("Ready".into());
        Ok(true)
    }

    pub(in crate::owner) fn gui_sketch_circular_pattern_status(
        &self,
    ) -> Option<GuiSketchCircularPatternStatus> {
        let Some(SketchToolState::CircularPattern(tool)) = &self.sketch_tool else {
            return None;
        };
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return None;
        }
        let has_axis = tool.axis.is_some();
        let has_boundary = tool.boundary.is_some();
        let needs_base_point = has_boundary
            && tool.boundary_mode == SketchPatternBoundaryMode::BasePoint
            && tool.base_point.is_none();
        let ok_enabled = !tool.seed.is_empty() && has_axis && !needs_base_point;
        let direction_arrow_count = if !has_axis {
            0
        } else if tool.symmetric {
            2
        } else {
            1
        };
        Some(GuiSketchCircularPatternStatus {
            stage: tool.stage,
            editing_pattern: tool.editing_pattern,
            selection_count: tool.seed.len(),
            has_axis,
            count_text: tool.count_text.clone(),
            count_invalid: tool.count_invalid,
            angle_text: tool.angle_text.clone(),
            angle_invalid: tool.angle_invalid,
            reverse: tool.reverse,
            associative: tool.associative,
            fitted: tool.fitted,
            symmetric: tool.symmetric,
            expanded: tool.expanded,
            has_boundary,
            boundary_mode: tool.boundary_mode,
            has_base_point: tool.base_point.is_some(),
            ok_enabled,
            range_warning: tool.range_warning.clone(),
            suppressed_indices: tool.suppressed.iter().copied().collect(),
            excluded_indices: tool.excluded_indices.clone(),
            preview_occurrence_count: tool.preview_occurrence_count,
            direction_arrow_count,
        })
    }
}
