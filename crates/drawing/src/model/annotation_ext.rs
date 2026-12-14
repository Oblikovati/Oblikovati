// SPDX-License-Identifier: GPL-2.0-only
//! Extended drawing markup annotations for wire API parity (CoG, center marks,
//! balloons, hole tables, hole notes, chamfer notes, and bend notes).
use super::{DrawingError, validation::require_label};
use serde::{Deserialize, Serialize};

/// Kind of extended drawing markup annotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingMarkupKind {
    CoG,
    CenterMark,
    Balloon,
    HoleTable,
    HoleNotes,
    ChamferNote,
    BendNote,
}

impl DrawingMarkupKind {
    /// Canonical Go/API wire spelling for `DrawingAnnotationInfo.kind`.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_drawing::model::DrawingMarkupKind;
    /// assert_eq!(DrawingMarkupKind::Balloon.wire_spelling(), "balloon");
    /// ```
    pub fn wire_spelling(self) -> &'static str {
        match self {
            Self::CoG => "cog",
            Self::CenterMark => "centerMark",
            Self::Balloon => "balloon",
            Self::HoleTable => "holeTable",
            Self::HoleNotes => "holeNote",
            Self::ChamferNote => "chamferNote",
            Self::BendNote => "bendNote",
        }
    }
}

/// Persisted extended drawing markup annotation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingMarkupAnnotation {
    pub name: String,
    // Renamed to avoid colliding with `DrawingAnnotationDefinition`'s `#[serde(tag = "kind")]`
    // during `.odd` YAML/JSON round-trip serialization (#4301).
    #[serde(rename = "markupKind")]
    pub kind: DrawingMarkupKind,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub view_name: String,
    #[serde(default)]
    pub position_mm: [f64; 2],
    #[serde(default)]
    pub leader_mm: [f64; 2],
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tag: String,
    #[serde(default)]
    pub item: i64,
    #[serde(default)]
    pub curve_count: usize,
    #[serde(default)]
    pub row_count: usize,
    #[serde(default)]
    pub thread_count: usize,
}

impl DrawingMarkupAnnotation {
    /// Validate finite coordinates and nonempty name.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_drawing::model::DrawingMarkupAnnotation;
    /// fn check(ann: &DrawingMarkupAnnotation) {
    ///     let _ = ann.validate();
    /// }
    /// ```
    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("annotation name", &self.name)?;
        for value in self
            .position_mm
            .iter()
            .chain(self.leader_mm.iter())
            .copied()
        {
            if !value.is_finite() {
                return Err(DrawingError(format!(
                    "annotation {:?}: expected finite sheet coordinates",
                    self.name
                )));
            }
        }
        if self.tag.contains('\0') || self.view_name.contains('\0') {
            return Err(DrawingError(format!(
                "annotation {:?}: expected text without NUL",
                self.name
            )));
        }
        Ok(())
    }
}
