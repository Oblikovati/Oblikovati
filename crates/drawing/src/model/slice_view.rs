// SPDX-License-Identifier: GPL-2.0-only
//! Authored drawing Slice operations defined by a view sketch in a related view.
use super::{
    DrawingBaseViewDefinition, DrawingDocument, DrawingError, break_view::view_index,
    validation::require_label, view_items::replace_named,
};
use serde::{Deserialize, Serialize};

const MIN_SLICE_LINE_MM: f64 = 1e-4;

/// Authored Slice operation attached to a target drawing view, driven by a sketch in a related view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingSliceSpec {
    pub name: String,
    pub source_view: String,
    pub source_sketch: String,
    pub slice_line_mm: [[f64; 2]; 2],
    #[serde(default)]
    pub slice_whole_part: bool,
}

impl DrawingSliceSpec {
    pub(super) fn is_cut_by(&self, view: &str, sketch: &str) -> bool {
        self.source_view == view && self.source_sketch == sketch
    }

    /// Validate naming, related source view/sketch labels, and slice-line geometry.
    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("slice name", &self.name)?;
        require_label("slice source view", &self.source_view)?;
        require_label("slice source sketch", &self.source_sketch)?;
        let [start, end] = self.slice_line_mm;
        if ![start, end].into_iter().flatten().all(f64::is_finite) {
            return Err(DrawingError(format!(
                "slice {:?}: expected finite slice-line coordinates",
                self.name
            )));
        }
        let len = (end[0] - start[0]).hypot(end[1] - start[1]);
        if len < MIN_SLICE_LINE_MM {
            return Err(DrawingError(format!(
                "slice {:?} length {len}: expected non-zero slice line",
                self.name
            )));
        }
        Ok(())
    }
}

/// Return the next unused Slice name (`Slice1`, `Slice2`, ...) on `view`.
pub fn next_slice_name(view: &DrawingBaseViewDefinition) -> String {
    let mut index = 1usize;
    loop {
        let candidate = format!("Slice{index}");
        if !view.slices.iter().any(|s| s.name == candidate) {
            return candidate;
        }
        index += 1;
    }
}

/// Return true when `candidate` is a related view of `target` (parent, child, or sibling under a shared parent).
pub fn are_related_views(
    views: &[DrawingBaseViewDefinition],
    target: &str,
    candidate: &str,
) -> bool {
    if target == candidate {
        return false;
    }
    let Some(t) = views.iter().find(|v| v.name == target) else {
        return false;
    };
    let Some(c) = views.iter().find(|v| v.name == candidate) else {
        return false;
    };
    t.parent_view.as_deref() == Some(candidate)
        || c.parent_view.as_deref() == Some(target)
        || (t.parent_view.is_some() && t.parent_view == c.parent_view)
}

pub(super) fn validate_slices(slices: &[DrawingSliceSpec]) -> Result<(), DrawingError> {
    for spec in slices {
        spec.validate()?;
    }
    Ok(())
}

fn check_slice_target(
    views: &[DrawingBaseViewDefinition],
    idx: usize,
    view_name: &str,
    spec: &DrawingSliceSpec,
) -> Result<(), DrawingError> {
    if !are_related_views(views, view_name, &spec.source_view) {
        return Err(DrawingError(format!(
            "slice source view {:?}: expected a view related to {view_name:?}",
            spec.source_view
        )));
    }
    check_slice_sketch_and_name(views, idx, view_name, spec)
}

fn check_slice_sketch_and_name(
    views: &[DrawingBaseViewDefinition],
    idx: usize,
    view_name: &str,
    spec: &DrawingSliceSpec,
) -> Result<(), DrawingError> {
    if !has_source_sketch(views, spec) {
        return Err(DrawingError(format!(
            "slice source sketch {:?}: not found on related view {:?}",
            spec.source_sketch, spec.source_view
        )));
    }
    if views[idx].slices.iter().any(|s| s.name == spec.name) {
        return Err(DrawingError(format!(
            "slice {:?}: already exists on view {view_name:?}",
            spec.name
        )));
    }
    Ok(())
}

fn has_source_sketch(views: &[DrawingBaseViewDefinition], spec: &DrawingSliceSpec) -> bool {
    views
        .iter()
        .find(|v| v.name == spec.source_view)
        .is_some_and(|v| v.sketches.iter().any(|s| s.name == spec.source_sketch))
}

impl DrawingDocument {
    /// Add a Slice operation to `view_name` on `sheet_index`. Assigns a default name if empty.
    pub fn add_view_slice(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        mut spec: DrawingSliceSpec,
    ) -> Result<String, DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        if spec.name.trim().is_empty() {
            spec.name = next_slice_name(&sheet.views[idx]);
        }
        spec.validate()?;
        check_slice_target(&sheet.views, idx, view_name, &spec)?;
        let name = spec.name.clone();
        sheet.views[idx].slices.push(spec);
        Ok(name)
    }

    /// Give a slice of a view new values. The name of `spec` tells which one changes.
    /// Example: `drawing.replace_view_slice(0, "VIEW1", spec)?` with the name of a slice of the view.
    pub fn replace_view_slice(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        spec: DrawingSliceSpec,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        spec.validate()?;
        let items = &mut sheet.views[idx].slices;
        replace_named(items, |item| &item.name, view_name, spec)
    }

    /// Delete an existing Slice operation from `view_name`.
    pub fn remove_view_slice(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        slice_name: &str,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        let Some(pos) = sheet.views[idx]
            .slices
            .iter()
            .position(|s| s.name == slice_name)
        else {
            return Err(DrawingError(format!(
                "slice {slice_name:?}: not found on view {view_name:?}"
            )));
        };
        sheet.views[idx].slices.remove(pos);
        Ok(())
    }
}

#[cfg(test)]
#[path = "slice_view_tests.rs"]
mod tests;
