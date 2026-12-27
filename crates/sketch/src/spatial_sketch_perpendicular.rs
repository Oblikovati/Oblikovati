// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch Perpendicular constraint representation, validation, and alignment math.
use std::collections::BTreeSet;

use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D Perpendicular relation constraining two spatial sketch lines to meet at a right angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchPerpendicularConstraint {
    pub id: SketchEntityId,
    pub first_line: SketchEntityId,
    pub second_line: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

/// Validate 3D Perpendicular constraints: unique nonzero IDs and two distinct lines in the same sketch.
pub(super) fn validate_perpendicular_constraints(
    perpendicular_constraints: &[SpatialSketchPerpendicularConstraint],
    line_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for rel in perpendicular_constraints {
        validate_one_perpendicular(rel, line_ids, identities)?;
    }
    Ok(())
}

fn validate_one_perpendicular(
    rel: &SpatialSketchPerpendicularConstraint,
    line_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    let id = rel.id;
    if id.0 == 0 || !identities.insert(id) {
        return Err(format!(
            "spatial perpendicular constraint {id:?}: expected a unique nonzero identity"
        ));
    }
    let ok = rel.first_line != rel.second_line
        && line_ids.contains(&rel.first_line)
        && line_ids.contains(&rel.second_line);
    if !ok {
        return Err(format!(
            "spatial perpendicular constraint {id:?} ({:?}, {:?}): expected two distinct lines in the same sketch",
            rel.first_line, rel.second_line
        ));
    }
    Ok(())
}

use crate::vec3::{
    add as add3, cross as cross3, dot as dot3, norm as norm3, scale as scale3, sub as sub3,
};

fn unit_perpendicular_direction(seg_dir: [f64; 3], ref_unit: [f64; 3]) -> Result<[f64; 3], String> {
    let perp = sub3(seg_dir, scale3(ref_unit, dot3(seg_dir, ref_unit)));
    let perp_len = norm3(perp);
    if perp_len.is_finite() && perp_len >= crate::tolerances::DIRECTION_TOL {
        return Ok(scale3(perp, 1.0 / perp_len));
    }
    let fallback_axis = if ref_unit[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let ortho = cross3(ref_unit, fallback_axis);
    let ortho_len = norm3(ortho);
    if !ortho_len.is_finite() || ortho_len < crate::tolerances::DIRECTION_TOL {
        return Err("3D perpendicular: failed to compute orthogonal direction".into());
    }
    Ok(scale3(ortho, 1.0 / ortho_len))
}

/// Rotate segment `seg_a..seg_b` around its midpoint so its direction is perpendicular to
/// `ref_a..ref_b`, preserving the moved segment's midpoint, length, and closest orthogonal orientation.
/// Example: `align_segment_perpendicular_to_line(a, b, ref_a, ref_b)?`.
pub fn align_segment_perpendicular_to_line(
    seg_a: [f64; 3],
    seg_b: [f64; 3],
    ref_a: [f64; 3],
    ref_b: [f64; 3],
) -> Result<([f64; 3], [f64; 3]), String> {
    use super::constraints::segment_reference_frame;
    let (ref_unit, seg_dir, seg_len, mid) =
        segment_reference_frame(seg_a, seg_b, ref_a, ref_b, "3D perpendicular")?;
    if !mid.iter().all(|v| v.is_finite()) {
        return Err("3D perpendicular: non-finite segment midpoint".into());
    }
    let dir = unit_perpendicular_direction(seg_dir, ref_unit)?;
    let offset = scale3(dir, 0.5 * seg_len);
    Ok((sub3(mid, offset), add3(mid, offset)))
}
