// SPDX-License-Identifier: GPL-2.0-only
//! Detail view specification and property edits for drawing views.
use super::{DrawingError, validation::require_label};
use serde::{Deserialize, Serialize};

/// Fence profile drawn on the parent drawing view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DetailFenceShape {
    #[default]
    Circular,
    Rectangular,
}

/// Cutout edge style on the derived detail view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DetailCutoutShape {
    Irregular,
    #[default]
    Smooth,
}

/// Authored parameters for a detail view derived from a parent view on the same sheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawingDetailSpec {
    pub identifier: String,
    #[serde(default)]
    pub fence_shape: DetailFenceShape,
    #[serde(default)]
    pub cutout_shape: DetailCutoutShape,
    /// Fence center offset from the parent view center in parent-view sheet millimetres.
    pub fence_center_mm: [f64; 2],
    /// Positive fence half-extents in parent-view sheet millimetres (`[r, r]` for circular).
    pub fence_extents_mm: [f64; 2],
    #[serde(default)]
    pub attach_fence: bool,
    #[serde(default)]
    pub full_boundary: bool,
    #[serde(default)]
    pub connection_line: bool,
    #[serde(default)]
    pub scale_from_base: bool,
}

impl DrawingDetailSpec {
    /// Enforce cutout/boundary/connection invariants and validate geometry fields.
    pub fn normalized(mut self) -> Result<Self, DrawingError> {
        if self.cutout_shape == DetailCutoutShape::Irregular {
            self.full_boundary = false;
            self.connection_line = false;
        }
        if !self.full_boundary {
            self.connection_line = false;
        }
        self.validate()?;
        Ok(self)
    }

    pub(super) fn validate(&self) -> Result<(), DrawingError> {
        require_label("detail identifier", &self.identifier)?;
        if !self.fence_center_mm.iter().all(|v| v.is_finite())
            || !self
                .fence_extents_mm
                .iter()
                .all(|v| v.is_finite() && *v > 0.)
        {
            return Err(DrawingError(format!(
                "detail {:?} fence center {:?}, extents {:?}: expected finite center and positive extents",
                self.identifier, self.fence_center_mm, self.fence_extents_mm
            )));
        }
        Ok(())
    }
}

/// Editable detail-fence and cutout properties for an existing detail view.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawingDetailPropertiesEdit {
    pub fence_shape: Option<DetailFenceShape>,
    pub cutout_shape: Option<DetailCutoutShape>,
    pub fence_extents_mm: Option<[f64; 2]>,
    pub attach_fence: Option<bool>,
    pub full_boundary: Option<bool>,
    pub connection_line: Option<bool>,
}

/// Return the next alphabetic detail identifier not yet used on the sheet (`A`, `B`, ..., `Z`, `AA`, ...).
pub fn next_detail_identifier<'a>(existing: impl Iterator<Item = &'a str>) -> String {
    let used: std::collections::BTreeSet<&str> = existing.collect();
    for index in 0..702usize {
        let candidate = alphabetic_identifier(index);
        if !used.contains(candidate.as_str()) {
            return candidate;
        }
    }
    "A".into()
}

fn alphabetic_identifier(index: usize) -> String {
    if index < 26 {
        return ((b'A' + index as u8) as char).to_string();
    }
    let adjusted = index - 26;
    let first = (b'A' + (adjusted / 26) as u8) as char;
    let second = (b'A' + (adjusted % 26) as u8) as char;
    format!("{first}{second}")
}

#[cfg(test)]
#[path = "detail_tests.rs"]
mod tests;
