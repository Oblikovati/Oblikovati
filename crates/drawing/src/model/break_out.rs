// SPDX-License-Identifier: GPL-2.0-only
//! Authored drawing Break Out operations, depth modes, and document mutations.
use super::{
    DrawingBaseViewDefinition, DrawingCropBoundary, DrawingDocument, DrawingError,
    break_view::view_index, validation::require_label, view_items::replace_named,
};
use serde::{Deserialize, Serialize};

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
    /// The related view that shows the hole or the sketch at the depth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth_view: Option<String>,
    /// The sketch of `depth_view` whose first curve gives the depth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth_sketch: Option<String>,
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
        self.validate_optional_fields()
    }

    fn validate_optional_fields(&self) -> Result<(), DrawingError> {
        if self
            .depth_point_mm
            .is_some_and(|pt| !pt[0].is_finite() || !pt[1].is_finite())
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

fn check_break_out_target(
    view: &DrawingBaseViewDefinition,
    view_name: &str,
    spec: &DrawingBreakOutSpec,
) -> Result<(), DrawingError> {
    if !view.sketches.iter().any(|s| s.name == spec.source_sketch) {
        return Err(DrawingError(format!(
            "break out source sketch {:?}: not found on view {view_name:?}",
            spec.source_sketch
        )));
    }
    if view.break_outs.iter().any(|b| b.name == spec.name) {
        return Err(DrawingError(format!(
            "break out {:?}: already exists on view {view_name:?}",
            spec.name
        )));
    }
    Ok(())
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
        check_break_out_target(&sheet.views[idx], view_name, &spec)?;
        let name = spec.name.clone();
        sheet.views[idx].break_outs.push(spec);
        Ok(name)
    }

    /// Give a break-out of a view new values. The name of `spec` tells which one changes.
    /// Example: `drawing.replace_view_break_out(0, "VIEW1", DrawingBreakOutSpec { depth_mm: 5.0, ..spec })?`.
    pub fn replace_view_break_out(
        &mut self,
        sheet_index: usize,
        view_name: &str,
        spec: DrawingBreakOutSpec,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, view_name)?;
        let spec = spec.normalized()?;
        let items = &mut sheet.views[idx].break_outs;
        replace_named(items, |item| &item.name, view_name, spec)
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
#[path = "break_out_tests.rs"]
mod tests;
