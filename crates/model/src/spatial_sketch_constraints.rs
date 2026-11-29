// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch geometric constraints, axis constraints, and length/radius annotations.
use std::collections::BTreeSet;

use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// Principal coordinate axis for a 3D sketch axis-alignment constraint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SpatialAxis {
    X,
    Y,
    Z,
}

impl SpatialAxis {
    /// Unit direction vector for this principal axis.
    pub fn unit(self) -> [f64; 3] {
        match self {
            Self::X => [1.0, 0.0, 0.0],
            Self::Y => [0.0, 1.0, 0.0],
            Self::Z => [0.0, 0.0, 1.0],
        }
    }

    /// Short display label (`X`, `Y`, `Z`).
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
        }
    }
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

/// A 3D axis-alignment constraint inferred on a spatial sketch line (parallel to X, Y, or Z).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchAxisConstraint {
    pub id: SketchEntityId,
    pub line: SketchEntityId,
    pub axis: SpatialAxis,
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

/// A radius dimension callout displayed alongside a 3D sketch bend arc.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchRadiusAnnotation {
    pub id: SketchEntityId,
    pub arc: SketchEntityId,
    /// Display radius in millimeters (e.g. `5.0`).
    pub radius_mm: f64,
    /// True when constrained equal to a prior bend in the same session (`fx:5`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub equal_linked: bool,
    /// 3D model position of the annotation text/leader endpoint.
    pub text_position: [f64; 3],
}

impl SpatialSketchRadiusAnnotation {
    /// Compare authored radius annotation values by exact bits.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && self.arc == other.arc
            && self.radius_mm.to_bits() == other.radius_mm.to_bits()
            && self.equal_linked == other.equal_linked
            && self
                .text_position
                .iter()
                .zip(other.text_position)
                .all(|(a, b)| a.to_bits() == b.to_bits())
    }

    /// Formatted callout text (`"5"` or `"fx:5"`).
    pub fn display_label(&self) -> String {
        let rounded = (self.radius_mm * 1_000_000.0).round() / 1_000_000.0;
        let num = if (rounded - rounded.round()).abs() < 1e-9 {
            format!("{}", rounded.round() as i64)
        } else {
            format!("{rounded}")
        };
        if self.equal_linked {
            format!("fx:{num}")
        } else {
            num
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn validate_constraints(
    constraints: &[SpatialSketchCoincident],
    axis_constraints: &[SpatialSketchAxisConstraint],
    annotations: &[SpatialSketchLengthAnnotation],
    radius_annotations: &[SpatialSketchRadiusAnnotation],
    point_ids: &BTreeSet<SketchEntityId>,
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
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
    for axis in axis_constraints {
        if axis.id.0 == 0 || !identities.insert(axis.id) {
            return Err(format!(
                "spatial axis constraint {:?}: expected a unique nonzero identity",
                axis.id
            ));
        }
        if !line_ids.contains(&axis.line) {
            return Err(format!(
                "spatial axis constraint {:?} line {:?}: expected a line in the same sketch",
                axis.id, axis.line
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
    for ann in radius_annotations {
        if ann.id.0 == 0 || !identities.insert(ann.id) {
            return Err(format!(
                "spatial radius annotation {:?}: expected a unique nonzero identity",
                ann.id
            ));
        }
        if !arc_ids.contains(&ann.arc) {
            return Err(format!(
                "spatial radius annotation {:?} arc {:?}: expected an arc in the same sketch",
                ann.id, ann.arc
            ));
        }
        if !ann.radius_mm.is_finite() || ann.radius_mm <= 0.0 {
            return Err(format!(
                "spatial radius annotation {:?}: expected a finite positive radius",
                ann.radius_mm
            ));
        }
        if !ann.text_position.iter().all(|v| v.is_finite()) {
            return Err(format!(
                "spatial radius annotation {:?}: expected finite text position",
                ann.id
            ));
        }
    }
    Ok(())
}
