// SPDX-License-Identifier: GPL-2.0-only
//! Authored drawing Break Out operations, depth modes, and document mutations.
use super::{
    DrawingBaseViewDefinition, DrawingCropBoundary, DrawingDocument, DrawingError,
    break_view::view_index, validation::require_label,
};
use serde::{Deserialize, Serialize};

pub const DEFAULT_BREAK_OUT_DEPTH_MM: f64 = 0.0;

/// Depth determination mode for a drawing Break Out operation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingBreakOutDepthMode {
    #[default]
    FromPoint,
    ToSketch,
    ToHole,
    ThroughPart,
}

impl DrawingBreakOutDepthMode {
    /// Display label used in the Break Out form depth-mode combo.
    pub const fn label(self) -> &'static str {
        match self {
            Self::FromPoint => "From Point",
            Self::ToSketch => "To Sketch",
            Self::ToHole => "To Hole",
            Self::ThroughPart => "Through Part",
        }
    }

    /// All canonical depth modes in form display order.
    pub const ALL: [Self; 4] = [
        Self::FromPoint,
        Self::ToSketch,
        Self::ToHole,
        Self::ThroughPart,
    ];

    /// Whether the numeric Depth value field is editable for this mode.
    pub const fn allows_depth_value(self) -> bool {
        matches!(self, Self::FromPoint)
    }
}

/// Authored Break Out operation attached to a drawing view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingBreakOutSpec {
    pub name: String,
    pub boundary: DrawingCropBoundary,
    pub source_sketch: String,
    #[serde(default)]
    pub depth_mode: DrawingBreakOutDepthMode,
    #[serde(default)]
    pub depth_mm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth_point_mm: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_part: Option<String>,
    #[serde(default)]
    pub section_all_parts: bool,
    #[serde(default)]
    pub components_within_section_cut: bool,
}

impl DrawingBreakOutSpec {
    /// Normalize boundary ordering and validate all fields.
    pub fn normalized(mut self) -> Result<Self, DrawingError> {
        self.boundary = self.boundary.normalized()?;
        self.validate()?;
        Ok(self)
    }

    /// Validate naming, boundary geometry, depth mode parameters, and target references.
    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("break out name", &self.name)?;
        require_label("break out source sketch", &self.source_sketch)?;
        self.boundary.validate()?;
        if !self.depth_mm.is_finite() {
            return Err(DrawingError(format!(
                "break out {:?} depth {}: expected finite mm value",
                self.name, self.depth_mm
            )));
        }
        if let Some(pt) = self.depth_point_mm
            && !(pt[0].is_finite() && pt[1].is_finite())
        {
            return Err(DrawingError(format!(
                "break out {:?}: expected finite depth point coordinates",
                self.name
            )));
        }
        if let Some(part) = self.target_part.as_deref() {
            require_label("break out target part", part)?;
        }
        Ok(())
    }
}

/// Editable fields for updating an existing Break Out operation in place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingBreakOutEdit {
    pub depth_mode: Option<DrawingBreakOutDepthMode>,
    pub depth_mm: Option<f64>,
    pub depth_point_mm: Option<Option<[f64; 2]>>,
    pub target_part: Option<Option<String>>,
    pub section_all_parts: Option<bool>,
    pub components_within_section_cut: Option<bool>,
}

/// Return the next unused Break Out name (`Break Out1`, `Break Out2`, ...) on `view`.
pub fn next_break_out_name(view: &DrawingBaseViewDefinition) -> String {
    let mut index = 1usize;
    loop {
        let candidate = format!("Break Out{index}");
        if !view.break_outs.iter().any(|b| b.name == candidate) {
            return candidate;
        }
        index += 1;
    }
}

pub(super) fn validate_break_outs(break_outs: &[DrawingBreakOutSpec]) -> Result<(), DrawingError> {
    for spec in break_outs {
        spec.validate()?;
    }
    Ok(())
}

pub(super) fn sync_break_outs_from_sketch(
    break_outs: &mut [DrawingBreakOutSpec],
    sketch_name: &str,
    boundary: &DrawingCropBoundary,
) {
    for spec in break_outs {
        if spec.source_sketch == sketch_name {
            spec.boundary = boundary.clone();
        }
    }
}

impl DrawingDocument {
    /// Add a Break Out operation to `view_name` on `sheet_index`. Assigns a default name if empty.
    pub fn add_view_break_out(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        mut spec: DrawingBreakOutSpec,
    ) -> Result<String, DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        if spec.name.trim().is_empty() {
            spec.name = next_break_out_name(&sheet.views[idx]);
        }
        let spec = spec.normalized()?;
        if !sheet.views[idx]
            .sketches
            .iter()
            .any(|s| s.name == spec.source_sketch)
        {
            return Err(DrawingError(format!(
                "break out source sketch {:?}: not found on view {view_name:?}",
                spec.source_sketch
            )));
        }
        if sheet.views[idx]
            .break_outs
            .iter()
            .any(|b| b.name == spec.name)
        {
            return Err(DrawingError(format!(
                "break out {:?}: already exists on view {view_name:?}",
                spec.name
            )));
        }
        let name = spec.name.clone();
        sheet.views[idx].break_outs.push(spec);
        Ok(name)
    }

    /// Update an existing Break Out operation on `view_name` in place.
    pub fn edit_view_break_out(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        break_out_name: &str,
        edit: DrawingBreakOutEdit,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        let entry = sheet.views[idx]
            .break_outs
            .iter_mut()
            .find(|b| b.name == break_out_name)
            .ok_or_else(|| {
                DrawingError(format!(
                    "break out {break_out_name:?}: not found on view {view_name:?}"
                ))
            })?;
        let mut updated = entry.clone();
        if let Some(mode) = edit.depth_mode {
            updated.depth_mode = mode;
        }
        if let Some(depth_mm) = edit.depth_mm {
            updated.depth_mm = depth_mm;
        }
        if let Some(point) = edit.depth_point_mm {
            updated.depth_point_mm = point;
        }
        if let Some(part) = edit.target_part {
            updated.target_part = part;
        }
        if let Some(section_all) = edit.section_all_parts {
            updated.section_all_parts = section_all;
        }
        if let Some(within) = edit.components_within_section_cut {
            updated.components_within_section_cut = within;
        }
        updated.validate()?;
        *entry = updated;
        Ok(())
    }

    /// Delete an existing Break Out operation from `view_name`.
    pub fn remove_view_break_out(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        break_out_name: &str,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        let Some(pos) = sheet.views[idx]
            .break_outs
            .iter()
            .position(|b| b.name == break_out_name)
        else {
            return Err(DrawingError(format!(
                "break out {break_out_name:?}: not found on view {view_name:?}"
            )));
        };
        sheet.views[idx].break_outs.remove(pos);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawing::{
        DrawingBaseViewDefinition, DrawingViewSketchEntity, DrawingViewSketchSpec,
    };
    use oblikovati_api::types::BASE_VIEW_FRONT;

    fn sample_drawing_with_circle_sketch() -> (DrawingDocument, String) {
        let mut doc = DrawingDocument::new();
        doc.set_model_reference("part.opd").unwrap();
        doc.add_base_view_definition(
            0,
            DrawingBaseViewDefinition::new("VIEW1", BASE_VIEW_FRONT, 1.0, [140.0, 140.0]).unwrap(),
        )
        .unwrap();
        let sketch_name = doc
            .add_view_sketch(
                0,
                "VIEW1",
                DrawingViewSketchSpec {
                    name: String::new(),
                    entities: vec![DrawingViewSketchEntity::Circle {
                        center_mm: [0.0, 0.0],
                        radius_mm: 15.0,
                    }],
                },
            )
            .unwrap();
        (doc, sketch_name)
    }

    #[test]
    fn add_edit_and_remove_break_out_round_trips() {
        let (mut doc, sketch) = sample_drawing_with_circle_sketch();
        let name = doc
            .add_view_break_out(
                0,
                "VIEW1",
                DrawingBreakOutSpec {
                    name: String::new(),
                    boundary: DrawingCropBoundary::Circular {
                        center_mm: [0.0, 0.0],
                        radius_mm: 15.0,
                    },
                    source_sketch: sketch.clone(),
                    depth_mode: DrawingBreakOutDepthMode::ThroughPart,
                    depth_mm: 0.0,
                    depth_point_mm: None,
                    target_part: Some("VIEW1".into()),
                    section_all_parts: false,
                    components_within_section_cut: false,
                },
            )
            .unwrap();
        assert_eq!(name, "Break Out1");
        assert_eq!(doc.sheets()[0].views[0].break_outs.len(), 1);
        doc.edit_view_break_out(
            0,
            "VIEW1",
            &name,
            DrawingBreakOutEdit {
                depth_mode: Some(DrawingBreakOutDepthMode::FromPoint),
                depth_mm: Some(5.0),
                depth_point_mm: Some(Some([2.0, 3.0])),
                ..Default::default()
            },
        )
        .unwrap();
        let edited = &doc.sheets()[0].views[0].break_outs[0];
        assert_eq!(edited.depth_mode, DrawingBreakOutDepthMode::FromPoint);
        assert_eq!(edited.depth_mm, 5.0);
        assert_eq!(edited.depth_point_mm, Some([2.0, 3.0]));
        doc.remove_view_break_out(0, "VIEW1", &name).unwrap();
        assert!(doc.sheets()[0].views[0].break_outs.is_empty());
    }
}
