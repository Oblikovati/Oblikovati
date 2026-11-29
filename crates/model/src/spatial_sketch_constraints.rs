// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch geometric constraints and length annotations.
use std::collections::BTreeSet;

use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D Coincident relation tying a spatial sketch point to a spatial curve (line).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchCoincident {
    pub id: SketchEntityId,
    pub point: SketchEntityId,
    pub curve: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

/// An explicit length dimension annotation displayed alongside a spatial line.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchLengthAnnotation {
    pub line: SketchEntityId,
    /// Display length in millimeters (e.g. `20.0`).
    pub value_mm: f64,
}

impl SpatialSketchLengthAnnotation {
    /// Compare authored annotation values by their exact bits; example: `a.same_recipe(&b)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.line == other.line && self.value_mm.to_bits() == other.value_mm.to_bits()
    }
}

pub(super) fn validate_constraints(
    constraints: &[SpatialSketchCoincident],
    annotations: &[SpatialSketchLengthAnnotation],
    point_ids: &BTreeSet<SketchEntityId>,
    line_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for constraint in constraints {
        if constraint.id.0 == 0 || !identities.insert(constraint.id) {
            return Err(format!(
                "spatial constraint {:?}: expected a unique nonzero identity",
                constraint.id
            ));
        }
        if !point_ids.contains(&constraint.point) {
            return Err(format!(
                "spatial constraint {:?} point {:?}: expected a point in the same sketch",
                constraint.id, constraint.point
            ));
        }
        if !line_ids.contains(&constraint.curve) {
            return Err(format!(
                "spatial constraint {:?} curve {:?}: expected a line in the same sketch",
                constraint.id, constraint.curve
            ));
        }
    }
    for annotation in annotations {
        if !line_ids.contains(&annotation.line) {
            return Err(format!(
                "spatial length annotation line {:?}: expected a line in the same sketch",
                annotation.line
            ));
        }
        if !annotation.value_mm.is_finite() || annotation.value_mm <= 0.0 {
            return Err(format!(
                "spatial length annotation {:?}: expected a finite positive length",
                annotation.value_mm
            ));
        }
    }
    Ok(())
}
