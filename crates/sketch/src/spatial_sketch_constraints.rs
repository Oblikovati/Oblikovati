// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch geometric constraints, axis constraints, and length/radius annotations.
use std::collections::BTreeSet;

use crate::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

fn is_false(value: &bool) -> bool {
    !*value
}

/// Principal coordinate axis or plane for a 3D sketch axis/plane-alignment constraint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SpatialAxis {
    X,
    Y,
    Z,
    Xy,
    Yz,
    Xz,
}

impl SpatialAxis {
    /// Unit direction vector for this principal axis or plane reference.
    pub fn unit(self) -> [f64; 3] {
        match self {
            Self::X | Self::Xz => [1.0, 0.0, 0.0],
            Self::Y | Self::Xy => [0.0, 1.0, 0.0],
            Self::Z | Self::Yz => [0.0, 0.0, 1.0],
        }
    }

    /// Short display label (`X`, `Y`, `Z`, `XY`, `YZ`, `XZ`).
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
            Self::Xy => "XY",
            Self::Yz => "YZ",
            Self::Xz => "XZ",
        }
    }
}

/// A 3D Coincident relation tying a spatial sketch point to a spatial curve, another point,
/// or a point on a visible 2D sketch (`external_sketch`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchCoincident {
    pub id: SketchEntityId,
    pub point: SketchEntityId,
    pub curve: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_sketch: Option<DocumentSketchId>,
}

/// A 3D Fix constraint locking a spatial sketch point, line, or arc in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchFixConstraint {
    pub id: SketchEntityId,
    pub entity: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

/// A 3D Colinear relation aligning two spatial sketch lines onto one supporting line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchColinearConstraint {
    pub id: SketchEntityId,
    pub first_line: SketchEntityId,
    pub second_line: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

pub(super) type SegmentReferenceFrame = ([f64; 3], [f64; 3], f64, [f64; 3]);

pub(super) fn segment_reference_frame(
    seg_a: [f64; 3],
    seg_b: [f64; 3],
    ref_a: [f64; 3],
    ref_b: [f64; 3],
    label: &str,
) -> Result<SegmentReferenceFrame, String> {
    let ref_dir = crate::vec3::sub(ref_b, ref_a);
    let ref_len = crate::vec3::norm(ref_dir);
    if !ref_len.is_finite() || ref_len < crate::tolerances::DIRECTION_TOL {
        return Err(format!("{label}: reference line has degenerate length"));
    }
    let u = crate::vec3::scale(ref_dir, 1.0 / ref_len);
    let seg_dir = crate::vec3::sub(seg_b, seg_a);
    let seg_len = crate::vec3::norm(seg_dir);
    if !seg_len.is_finite() || seg_len < crate::tolerances::DIRECTION_TOL {
        return Err(format!("{label}: moved line has degenerate length"));
    }
    let mid = [
        (seg_a[0] + seg_b[0]) * 0.5,
        (seg_a[1] + seg_b[1]) * 0.5,
        (seg_a[2] + seg_b[2]) * 0.5,
    ];
    Ok((u, seg_dir, seg_len, mid))
}

/// Align segment `seg_a..seg_b` onto the infinite supporting line through `ref_a..ref_b`,
/// preserving the moved segment's length and projected orientation.
/// Example: `align_segment_colinear_to_line(a, b, ref_a, ref_b)?`.
pub fn align_segment_colinear_to_line(
    seg_a: [f64; 3],
    seg_b: [f64; 3],
    ref_a: [f64; 3],
    ref_b: [f64; 3],
) -> Result<([f64; 3], [f64; 3]), String> {
    let (u, seg_dir, seg_len, mid) =
        segment_reference_frame(seg_a, seg_b, ref_a, ref_b, "3D colinear")?;
    let rel_mid = crate::vec3::sub(mid, ref_a);
    let t_mid = crate::vec3::dot(rel_mid, u);
    if !t_mid.is_finite() {
        return Err("3D colinear: non-finite midpoint projection".into());
    }
    let dot = seg_dir[0] * u[0] + seg_dir[1] * u[1] + seg_dir[2] * u[2];
    let sign = if dot < -crate::tolerances::DIRECTION_TOL {
        -1.0
    } else {
        1.0
    };
    let half = 0.5 * sign * seg_len;
    let new_a = [
        ref_a[0] + u[0] * (t_mid - half),
        ref_a[1] + u[1] * (t_mid - half),
        ref_a[2] + u[2] * (t_mid - half),
    ];
    let new_b = [
        ref_a[0] + u[0] * (t_mid + half),
        ref_a[1] + u[1] * (t_mid + half),
        ref_a[2] + u[2] * (t_mid + half),
    ];
    Ok((new_a, new_b))
}

/// Orthogonally project a 3D point onto the infinite supporting line through `line_a` and `line_b`.
/// Example: `project_point_onto_supporting_line(pt, a, b)?`.
pub fn project_point_onto_supporting_line(
    point: [f64; 3],
    line_a: [f64; 3],
    line_b: [f64; 3],
) -> Result<[f64; 3], String> {
    let dir = [
        line_b[0] - line_a[0],
        line_b[1] - line_a[1],
        line_b[2] - line_a[2],
    ];
    let len_sq = dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2];
    if !len_sq.is_finite() || len_sq < crate::tolerances::SQUARED_LENGTH_TOL {
        return Err("3D coincident: supporting line has degenerate length".into());
    }
    let rel = [
        point[0] - line_a[0],
        point[1] - line_a[1],
        point[2] - line_a[2],
    ];
    let t = (rel[0] * dir[0] + rel[1] * dir[1] + rel[2] * dir[2]) / len_sq;
    if !t.is_finite() {
        return Err("3D coincident: non-finite projection parameter".into());
    }
    Ok([
        line_a[0] + dir[0] * t,
        line_a[1] + dir[1] * t,
        line_a[2] + dir[2] * t,
    ])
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
        let num = if (rounded - rounded.round()).abs() < crate::tolerances::DIRECTION_TOL {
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
    fix_constraints: &[SpatialSketchFixConstraint],
    colinear_constraints: &[SpatialSketchColinearConstraint],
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
        let target_is_line = line_ids.contains(&constraint.curve);
        let target_is_other_point =
            point_ids.contains(&constraint.curve) && constraint.curve != constraint.point;
        let target_is_external = constraint.external_sketch.is_some() && constraint.curve.0 != 0;
        if !target_is_line && !target_is_other_point && !target_is_external {
            return Err(format!(
                "spatial constraint {:?} target {:?}: expected a line, distinct point, or external sketch point",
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
    for fix in fix_constraints {
        if fix.id.0 == 0 || !identities.insert(fix.id) {
            return Err(format!(
                "spatial fix constraint {:?}: expected a unique nonzero identity",
                fix.id
            ));
        }
        if !line_ids.contains(&fix.entity)
            && !point_ids.contains(&fix.entity)
            && !arc_ids.contains(&fix.entity)
        {
            return Err(format!(
                "spatial fix constraint {:?} entity {:?}: expected a point, line, or arc in the same sketch",
                fix.id, fix.entity
            ));
        }
    }
    for colinear in colinear_constraints {
        if colinear.id.0 == 0 || !identities.insert(colinear.id) {
            return Err(format!(
                "spatial colinear constraint {:?}: expected a unique nonzero identity",
                colinear.id
            ));
        }
        if !line_ids.contains(&colinear.first_line)
            || !line_ids.contains(&colinear.second_line)
            || colinear.first_line == colinear.second_line
        {
            return Err(format!(
                "spatial colinear constraint {:?} ({:?}, {:?}): expected two distinct lines in the same sketch",
                colinear.id, colinear.first_line, colinear.second_line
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
