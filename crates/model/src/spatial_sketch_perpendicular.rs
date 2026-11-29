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
        if rel.id.0 == 0 || !identities.insert(rel.id) {
            return Err(format!(
                "spatial perpendicular constraint {:?}: expected a unique nonzero identity",
                rel.id
            ));
        }
        if !line_ids.contains(&rel.first_line)
            || !line_ids.contains(&rel.second_line)
            || rel.first_line == rel.second_line
        {
            return Err(format!(
                "spatial perpendicular constraint {:?} ({:?}, {:?}): expected two distinct lines in the same sketch",
                rel.id, rel.first_line, rel.second_line
            ));
        }
    }
    Ok(())
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm3(v: [f64; 3]) -> f64 {
    dot3(v, v).sqrt()
}

fn unit_perpendicular_direction(seg_dir: [f64; 3], ref_unit: [f64; 3]) -> Result<[f64; 3], String> {
    let proj = dot3(seg_dir, ref_unit);
    let perp = [
        seg_dir[0] - proj * ref_unit[0],
        seg_dir[1] - proj * ref_unit[1],
        seg_dir[2] - proj * ref_unit[2],
    ];
    let perp_len = norm3(perp);
    if perp_len.is_finite() && perp_len >= 1e-9 {
        return Ok([perp[0] / perp_len, perp[1] / perp_len, perp[2] / perp_len]);
    }
    let fallback_axis = if ref_unit[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let ortho = cross3(ref_unit, fallback_axis);
    let ortho_len = norm3(ortho);
    if !ortho_len.is_finite() || ortho_len < 1e-9 {
        return Err("3D perpendicular: failed to compute orthogonal direction".into());
    }
    Ok([
        ortho[0] / ortho_len,
        ortho[1] / ortho_len,
        ortho[2] / ortho_len,
    ])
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
    let ref_dir = [
        ref_b[0] - ref_a[0],
        ref_b[1] - ref_a[1],
        ref_b[2] - ref_a[2],
    ];
    let ref_len = norm3(ref_dir);
    if !ref_len.is_finite() || ref_len < 1e-9 {
        return Err("3D perpendicular: reference line has degenerate length".into());
    }
    let ref_unit = [
        ref_dir[0] / ref_len,
        ref_dir[1] / ref_len,
        ref_dir[2] / ref_len,
    ];
    let seg_dir = [
        seg_b[0] - seg_a[0],
        seg_b[1] - seg_a[1],
        seg_b[2] - seg_a[2],
    ];
    let seg_len = norm3(seg_dir);
    if !seg_len.is_finite() || seg_len < 1e-9 {
        return Err("3D perpendicular: moved line has degenerate length".into());
    }
    let mid = [
        (seg_a[0] + seg_b[0]) * 0.5,
        (seg_a[1] + seg_b[1]) * 0.5,
        (seg_a[2] + seg_b[2]) * 0.5,
    ];
    if !mid.iter().all(|v| v.is_finite()) {
        return Err("3D perpendicular: non-finite segment midpoint".into());
    }
    let w = unit_perpendicular_direction(seg_dir, ref_unit)?;
    let half = 0.5 * seg_len;
    let new_a = [
        mid[0] - w[0] * half,
        mid[1] - w[1] * half,
        mid[2] - w[2] * half,
    ];
    let new_b = [
        mid[0] + w[0] * half,
        mid[1] + w[1] * half,
        mid[2] + w[2] * half,
    ];
    Ok((new_a, new_b))
}
