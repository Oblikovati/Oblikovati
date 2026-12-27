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
    let (ref_dir, ref_len) = segment_dir_and_len(ref_a, ref_b, label, "reference line")?;
    let (seg_dir, seg_len) = segment_dir_and_len(seg_a, seg_b, label, "moved line")?;
    let u = crate::vec3::scale(ref_dir, 1.0 / ref_len);
    let mid = [
        0.5 * (seg_a[0] + seg_b[0]),
        0.5 * (seg_a[1] + seg_b[1]),
        0.5 * (seg_a[2] + seg_b[2]),
    ];
    Ok((u, seg_dir, seg_len, mid))
}

fn segment_dir_and_len(
    a: [f64; 3],
    b: [f64; 3],
    label: &str,
    role: &str,
) -> Result<([f64; 3], f64), String> {
    let dir = crate::vec3::sub(b, a);
    let len = crate::vec3::norm(dir);
    if !len.is_finite() || len < crate::tolerances::DIRECTION_TOL {
        return Err(format!("{label}: {role} has degenerate length"));
    }
    Ok((dir, len))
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
    let t_mid = crate::vec3::dot(crate::vec3::sub(mid, ref_a), u);
    if !t_mid.is_finite() {
        return Err("3D colinear: non-finite midpoint projection".into());
    }
    let half = oriented_half_len(seg_dir, u, seg_len);
    let a = crate::vec3::add(ref_a, crate::vec3::scale(u, t_mid - half));
    let b = crate::vec3::add(ref_a, crate::vec3::scale(u, t_mid + half));
    Ok((a, b))
}

pub(super) fn oriented_half_len(seg_dir: [f64; 3], u: [f64; 3], seg_len: f64) -> f64 {
    let sign = if crate::vec3::dot(seg_dir, u) < -crate::tolerances::DIRECTION_TOL {
        -1.0
    } else {
        1.0
    };
    0.5 * sign * seg_len
}

/// Orthogonally project a 3D point onto the infinite supporting line through `line_a` and `line_b`.
/// Example: `project_point_onto_supporting_line(pt, a, b)?`.
pub fn project_point_onto_supporting_line(
    point: [f64; 3],
    line_a: [f64; 3],
    line_b: [f64; 3],
) -> Result<[f64; 3], String> {
    let dir = crate::vec3::sub(line_b, line_a);
    let len_sq = crate::vec3::dot(dir, dir);
    if !len_sq.is_finite() || len_sq < crate::tolerances::SQUARED_LENGTH_TOL {
        return Err("3D coincident: supporting line has degenerate length".into());
    }
    let t = crate::vec3::dot(crate::vec3::sub(point, line_a), dir) / len_sq;
    if !t.is_finite() {
        return Err("3D coincident: non-finite projection parameter".into());
    }
    Ok(crate::vec3::add(line_a, crate::vec3::scale(dir, t)))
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
    validate_coincident_constraints(constraints, point_ids, line_ids, identities)?;
    validate_axis_and_fix_constraints(
        axis_constraints,
        fix_constraints,
        point_ids,
        line_ids,
        arc_ids,
        identities,
    )?;
    validate_colinear_and_length(colinear_constraints, annotations, line_ids, identities)?;
    validate_radius_annotations(radius_annotations, arc_ids, identities)
}

fn require_unique_id(
    kind: &str,
    id: SketchEntityId,
    ids: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    if id.0 == 0 || !ids.insert(id) {
        return Err(format!("{kind} {id:?}: expected a unique nonzero identity"));
    }
    Ok(())
}

fn validate_coincident_constraints(
    constraints: &[SpatialSketchCoincident],
    point_ids: &BTreeSet<SketchEntityId>,
    line_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for c in constraints {
        require_unique_id("spatial constraint", c.id, identities)?;
        validate_one_coincident(c, point_ids, line_ids)?;
    }
    Ok(())
}

fn validate_one_coincident(
    c: &SpatialSketchCoincident,
    point_ids: &BTreeSet<SketchEntityId>,
    line_ids: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    if !point_ids.contains(&c.point) {
        return Err(format!(
            "spatial constraint {:?} point {:?}: expected a point in the same sketch",
            c.id, c.point
        ));
    }
    let ok = line_ids.contains(&c.curve)
        || (point_ids.contains(&c.curve) && c.curve != c.point)
        || (c.external_sketch.is_some() && c.curve.0 != 0);
    if !ok {
        return Err(format!(
            "spatial constraint {:?} target {:?}: expected a line, distinct point, or external sketch point",
            c.id, c.curve
        ));
    }
    Ok(())
}

fn validate_axis_and_fix_constraints(
    axis_constraints: &[SpatialSketchAxisConstraint],
    fix_constraints: &[SpatialSketchFixConstraint],
    point_ids: &BTreeSet<SketchEntityId>,
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    validate_axis_constraints(axis_constraints, line_ids, identities)?;
    validate_fix_constraints(fix_constraints, point_ids, line_ids, arc_ids, identities)
}

fn validate_axis_constraints(
    axis_constraints: &[SpatialSketchAxisConstraint],
    line_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for axis in axis_constraints {
        require_unique_id("spatial axis constraint", axis.id, identities)?;
        if !line_ids.contains(&axis.line) {
            return Err(format!(
                "spatial axis constraint {:?} line {:?}: expected a line in the same sketch",
                axis.id, axis.line
            ));
        }
    }
    Ok(())
}

fn validate_fix_constraints(
    fix_constraints: &[SpatialSketchFixConstraint],
    point_ids: &BTreeSet<SketchEntityId>,
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for fix in fix_constraints {
        require_unique_id("spatial fix constraint", fix.id, identities)?;
        let known = line_ids.contains(&fix.entity)
            || point_ids.contains(&fix.entity)
            || arc_ids.contains(&fix.entity);
        if !known {
            return Err(format!(
                "spatial fix constraint {:?} entity {:?}: expected a point, line, or arc in the same sketch",
                fix.id, fix.entity
            ));
        }
    }
    Ok(())
}

fn validate_colinear_and_length(
    colinear_constraints: &[SpatialSketchColinearConstraint],
    annotations: &[SpatialSketchLengthAnnotation],
    line_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    validate_colinear_constraints(colinear_constraints, line_ids, identities)?;
    validate_length_annotations(annotations, line_ids)
}

fn validate_colinear_constraints(
    colinear_constraints: &[SpatialSketchColinearConstraint],
    line_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for c in colinear_constraints {
        require_unique_id("spatial colinear constraint", c.id, identities)?;
        if !line_ids.contains(&c.first_line)
            || !line_ids.contains(&c.second_line)
            || c.first_line == c.second_line
        {
            return Err(format!(
                "spatial colinear constraint {:?} ({:?}, {:?}): expected two distinct lines in the same sketch",
                c.id, c.first_line, c.second_line
            ));
        }
    }
    Ok(())
}

fn validate_length_annotations(
    annotations: &[SpatialSketchLengthAnnotation],
    line_ids: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for ann in annotations {
        if !line_ids.contains(&ann.line) {
            return Err(format!(
                "spatial length annotation line {:?}: expected a line in the same sketch",
                ann.line
            ));
        }
        if !ann.value_mm.is_finite() || ann.value_mm <= 0.0 {
            return Err(format!(
                "spatial length annotation {:?}: expected a finite positive length",
                ann.value_mm
            ));
        }
    }
    Ok(())
}

fn validate_radius_annotations(
    radius_annotations: &[SpatialSketchRadiusAnnotation],
    arc_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for ann in radius_annotations {
        require_unique_id("spatial radius annotation", ann.id, identities)?;
        validate_one_radius_annotation(ann, arc_ids)?;
    }
    Ok(())
}

fn validate_one_radius_annotation(
    ann: &SpatialSketchRadiusAnnotation,
    arc_ids: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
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
    Ok(())
}
