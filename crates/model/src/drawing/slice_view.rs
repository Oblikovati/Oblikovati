// SPDX-License-Identifier: GPL-2.0-only
//! Authored drawing Slice operations defined by a view sketch in a related view.
use super::{
    DrawingBaseViewDefinition, DrawingDocument, DrawingError, DrawingViewSketchEntity,
    DrawingViewSketchSpec, break_view::view_index, validation::require_label,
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
    /// Validate naming, related source view/sketch labels, and slice-line geometry.
    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("slice name", &self.name)?;
        require_label("slice source view", &self.source_view)?;
        require_label("slice source sketch", &self.source_sketch)?;
        let [start, end] = self.slice_line_mm;
        if !(start[0].is_finite()
            && start[1].is_finite()
            && end[0].is_finite()
            && end[1].is_finite())
        {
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

/// Editable fields for updating an existing Slice operation in place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrawingSliceEdit {
    pub slice_whole_part: Option<bool>,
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

/// Extract the first non-degenerate slice-line segment from a view-owned sketch.
pub fn extract_slice_line(sketch: &DrawingViewSketchSpec) -> Option<[[f64; 2]; 2]> {
    sketch.entities.iter().find_map(|entity| match *entity {
        DrawingViewSketchEntity::Line { start_mm, end_mm } => {
            let len = (end_mm[0] - start_mm[0]).hypot(end_mm[1] - start_mm[1]);
            (len >= MIN_SLICE_LINE_MM).then_some([start_mm, end_mm])
        }
        _ => None,
    })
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
        if !are_related_views(&sheet.views, view_name, &spec.source_view) {
            return Err(DrawingError(format!(
                "slice source view {:?}: expected a view related to {view_name:?}",
                spec.source_view
            )));
        }
        let has_sketch = sheet
            .views
            .iter()
            .find(|v| v.name == spec.source_view)
            .is_some_and(|v| v.sketches.iter().any(|s| s.name == spec.source_sketch));
        if !has_sketch {
            return Err(DrawingError(format!(
                "slice source sketch {:?}: not found on related view {:?}",
                spec.source_sketch, spec.source_view
            )));
        }
        if sheet.views[idx].slices.iter().any(|s| s.name == spec.name) {
            return Err(DrawingError(format!(
                "slice {:?}: already exists on view {view_name:?}",
                spec.name
            )));
        }
        let name = spec.name.clone();
        sheet.views[idx].slices.push(spec);
        Ok(name)
    }

    /// Update an existing Slice operation on `view_name` in place.
    pub fn edit_view_slice(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        slice_name: &str,
        edit: DrawingSliceEdit,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        let entry = sheet.views[idx]
            .slices
            .iter_mut()
            .find(|s| s.name == slice_name)
            .ok_or_else(|| {
                DrawingError(format!(
                    "slice {slice_name:?}: not found on view {view_name:?}"
                ))
            })?;
        let mut updated = entry.clone();
        if let Some(whole) = edit.slice_whole_part {
            updated.slice_whole_part = whole;
        }
        updated.validate()?;
        *entry = updated;
        Ok(())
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
mod tests {
    use super::*;
    use oblikovati_api::types::{BASE_VIEW_FRONT, BASE_VIEW_TOP};

    fn sample_related_views_with_line_sketch() -> (DrawingDocument, String) {
        let mut doc = DrawingDocument::new();
        doc.set_model_reference("part.opd").unwrap();
        doc.add_base_view_definition(
            0,
            DrawingBaseViewDefinition::new("VIEW1", BASE_VIEW_FRONT, 1.0, [140.0, 120.0]).unwrap(),
        )
        .unwrap();
        doc.add_base_view_definition(
            0,
            DrawingBaseViewDefinition::new_projected(
                "VIEW2",
                "VIEW1",
                BASE_VIEW_TOP,
                1.0,
                [140.0, 210.0],
            )
            .unwrap(),
        )
        .unwrap();
        let sketch_name = doc
            .add_view_sketch(
                0,
                "VIEW2",
                DrawingViewSketchSpec {
                    name: String::new(),
                    entities: vec![DrawingViewSketchEntity::Line {
                        start_mm: [-20.0, 0.0],
                        end_mm: [20.0, 0.0],
                    }],
                },
            )
            .unwrap();
        (doc, sketch_name)
    }

    #[test]
    fn add_edit_and_remove_slice_round_trips() {
        let (mut doc, sketch) = sample_related_views_with_line_sketch();
        let name = doc
            .add_view_slice(
                0,
                "VIEW1",
                DrawingSliceSpec {
                    name: String::new(),
                    source_view: "VIEW2".into(),
                    source_sketch: sketch,
                    slice_line_mm: [[-20.0, 0.0], [20.0, 0.0]],
                    slice_whole_part: false,
                },
            )
            .unwrap();
        assert_eq!(name, "Slice1");
        assert_eq!(doc.sheets()[0].views[0].slices.len(), 1);
        doc.edit_view_slice(
            0,
            "VIEW1",
            &name,
            DrawingSliceEdit {
                slice_whole_part: Some(true),
            },
        )
        .unwrap();
        assert!(doc.sheets()[0].views[0].slices[0].slice_whole_part);
        doc.remove_view_slice(0, "VIEW1", &name).unwrap();
        assert!(doc.sheets()[0].views[0].slices.is_empty());
    }

    #[test]
    fn rejects_slice_from_same_view_or_zero_length_line() {
        let (mut doc, sketch) = sample_related_views_with_line_sketch();
        let err = doc
            .add_view_slice(
                0,
                "VIEW2",
                DrawingSliceSpec {
                    name: String::new(),
                    source_view: "VIEW2".into(),
                    source_sketch: sketch.clone(),
                    slice_line_mm: [[-20.0, 0.0], [20.0, 0.0]],
                    slice_whole_part: false,
                },
            )
            .unwrap_err();
        assert!(err.0.contains("related"));
        let err = doc
            .add_view_slice(
                0,
                "VIEW1",
                DrawingSliceSpec {
                    name: String::new(),
                    source_view: "VIEW2".into(),
                    source_sketch: sketch,
                    slice_line_mm: [[5.0, 5.0], [5.0, 5.0]],
                    slice_whole_part: false,
                },
            )
            .unwrap_err();
        assert!(err.0.contains("non-zero"));
    }
}
