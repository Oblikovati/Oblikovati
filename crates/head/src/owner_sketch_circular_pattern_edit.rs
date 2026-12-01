// SPDX-License-Identifier: GPL-2.0-only
//! Edit-pattern hydration, browser selection, and expression parsing for 2D Sketch Circular Pattern.
use super::super::super::*;
use super::SketchCircularPatternState;
use crate::sketch_tool::SketchToolState;
use oblikovati_gui::GuiSketchCircularPatternStage;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityId, SketchPatternBoundaryMode},
};
use oblikovati_session::selection::SelectionClickMode;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn edit_sketch_circular_pattern(
        &mut self,
        sketch: DocumentSketchId,
        pattern_id: SketchEntityId,
    ) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        if edit.sketch != sketch {
            return Err(format!(
                "edit circular pattern {pattern_id:?}: expected active sketch {sketch:?}"
            ));
        }
        self.require_move_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_alias.clear();
        // Entering Edit Pattern invalidates any pending redo branch (matches scenario 08).
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .clear_redo();
        let pattern = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let placed = session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .map_err(|cause| cause.to_string())?;
            placed
                .geometry()
                .circular_patterns()
                .iter()
                .find(|row| row.id == pattern_id)
                .cloned()
                .ok_or_else(|| {
                    format!("circular pattern {pattern_id:?}: expected a recorded pattern")
                })?
        };
        let def = pattern.definition;
        let display_count = def.display_count();
        let angle_deg = def.sweep_radians.abs().to_degrees();
        let reverse = def.reverse || def.sweep_radians < 0.0;
        let boundary_mode = def
            .boundary
            .as_ref()
            .map_or(SketchPatternBoundaryMode::Geometry, |b| b.mode);
        let base_point = def.boundary.as_ref().and_then(|b| b.base_point);
        let mut tool = SketchCircularPatternState {
            edit,
            generation,
            editing_pattern: Some(pattern_id),
            stage: GuiSketchCircularPatternStage::Geometry,
            seed: def.seed,
            axis: Some(def.center),
            count_text: format_count(display_count),
            count_value: Some(display_count),
            count_invalid: false,
            angle_text: format!("{angle_deg:.2} deg"),
            angle_radians: Some(def.sweep_radians.abs()),
            angle_invalid: false,
            reverse,
            associative: true,
            fitted: def.fitted,
            symmetric: def.symmetric,
            expanded: false,
            boundary: def.boundary,
            boundary_mode,
            base_point,
            suppressed: def.suppressed,
            range_warning: None,
            preview: None,
            preview_occurrence_count: 0,
            excluded_indices: Vec::new(),
        };
        self.rebuild_circular_pattern_preview(&mut tool);
        self.sketch_tool = Some(SketchToolState::CircularPattern(Box::new(tool)));
        self.placement_notice("Edit Circular Pattern".into());
        Ok(true)
    }

    pub(super) fn select_circular_pattern_browser_entry(
        &mut self,
        sketch: DocumentSketchId,
        pattern_id: SketchEntityId,
    ) -> Result<bool, String> {
        let edit = self
            .active_sketch_edit()
            .filter(|e| e.sketch == sketch)
            .ok_or_else(|| {
                format!("select circular pattern {pattern_id:?}: expected active sketch")
            })?;
        let entities = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let placed = session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .map_err(|cause| cause.to_string())?;
            let pattern = placed
                .geometry()
                .circular_patterns()
                .iter()
                .find(|row| row.id == pattern_id)
                .ok_or_else(|| {
                    format!("circular pattern {pattern_id:?}: expected a recorded pattern")
                })?;
            let mut list = pattern.definition.seed.clone();
            for member in &pattern.members {
                list.extend(member.entities.iter().copied());
            }
            list
        };
        self.clear_geometric_picks(edit)?;
        for entity in entities {
            self.store_sketch_click(edit, Some(entity), SelectionClickMode::Toggle)?;
        }
        Ok(true)
    }
}

pub(super) fn format_count(value: f64) -> String {
    let rounded = value.round();
    if (value - rounded).abs() < 1e-6 {
        format!("{} ul", rounded as u32)
    } else {
        format!("{value} ul")
    }
}

pub(super) fn parse_count(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let without_unit = trimmed
        .strip_suffix("ul")
        .or_else(|| trimmed.strip_suffix("UL"))
        .unwrap_or(trimmed)
        .trim();
    if without_unit.is_empty() {
        return None;
    }
    let normalized = without_unit.replace(',', ".");
    let value: f64 = normalized.parse().ok()?;
    (value.is_finite() && value >= 1.0).then_some(value)
}

pub(super) fn parse_angle_radians(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let without_unit = trimmed
        .strip_suffix("deg")
        .or_else(|| trimmed.strip_suffix("DEG"))
        .or_else(|| trimmed.strip_suffix('°'))
        .unwrap_or(trimmed)
        .trim();
    if without_unit.is_empty() {
        return None;
    }
    let normalized = without_unit.replace(',', ".");
    let degrees: f64 = normalized.parse().ok()?;
    (degrees.is_finite() && degrees >= 0.0).then(|| degrees.to_radians())
}
