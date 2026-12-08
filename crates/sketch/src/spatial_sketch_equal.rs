// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch Equal constraint representation, validation, and resizing math.
use std::collections::BTreeSet;

use crate::sketch::SketchEntityId;
use crate::spatial_sketch::SpatialSketchArc;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D Equal relation constraining two lines to equal length or two arcs to equal radius.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchEqualConstraint {
    pub id: SketchEntityId,
    pub first_entity: SketchEntityId,
    pub second_entity: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

/// Validate 3D Equal constraints: unique nonzero IDs, distinct entities of matching kind (both lines or both arcs).
pub(super) fn validate_equal_constraints(
    equal_constraints: &[SpatialSketchEqualConstraint],
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for equal in equal_constraints {
        if equal.id.0 == 0 || !identities.insert(equal.id) {
            return Err(format!(
                "spatial equal constraint {:?}: expected a unique nonzero identity",
                equal.id
            ));
        }
        if equal.first_entity == equal.second_entity {
            return Err(format!(
                "spatial equal constraint {:?}: expected two distinct entities",
                equal.id
            ));
        }
        let both_lines =
            line_ids.contains(&equal.first_entity) && line_ids.contains(&equal.second_entity);
        let both_arcs =
            arc_ids.contains(&equal.first_entity) && arc_ids.contains(&equal.second_entity);
        if !both_lines && !both_arcs {
            return Err(format!(
                "spatial equal constraint {:?} ({:?}, {:?}): expected two lines or two arcs in the same sketch",
                equal.id, equal.first_entity, equal.second_entity
            ));
        }
    }
    Ok(())
}

/// Resize 3D segment `seg_a..seg_b` to `target_len` while preserving its direction.
/// When `anchor_end` is true, `seg_b` stays fixed and `seg_a` moves; otherwise `seg_a` stays fixed.
/// Example: `resize_segment_to_length(a, b, 4.0, false)?`.
pub fn resize_segment_to_length(
    seg_a: [f64; 3],
    seg_b: [f64; 3],
    target_len: f64,
    anchor_end: bool,
) -> Result<([f64; 3], [f64; 3]), String> {
    if !target_len.is_finite() || target_len < crate::tolerances::DIRECTION_TOL {
        return Err(format!(
            "3D equal: target length {target_len:?} must be finite and positive"
        ));
    }
    let dir = [
        seg_b[0] - seg_a[0],
        seg_b[1] - seg_a[1],
        seg_b[2] - seg_a[2],
    ];
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if !len.is_finite() || len < crate::tolerances::DIRECTION_TOL {
        return Err("3D equal: moved line has degenerate length".into());
    }
    let u = [dir[0] / len, dir[1] / len, dir[2] / len];
    if anchor_end {
        let new_a = [
            seg_b[0] - u[0] * target_len,
            seg_b[1] - u[1] * target_len,
            seg_b[2] - u[2] * target_len,
        ];
        Ok((new_a, seg_b))
    } else {
        let new_b = [
            seg_a[0] + u[0] * target_len,
            seg_a[1] + u[1] * target_len,
            seg_a[2] + u[2] * target_len,
        ];
        Ok((seg_a, new_b))
    }
}

/// Resize a 3D circular arc around its center to `target_radius`, preserving plane normal,
/// start direction, and sweep angle. Returns `(updated_arc, new_start_pos, new_end_pos)`.
/// Example: `resize_arc_to_radius(arc, center, start, 1.25)?`.
pub fn resize_arc_to_radius(
    arc: SpatialSketchArc,
    center: [f64; 3],
    start: [f64; 3],
    target_radius: f64,
) -> Result<(SpatialSketchArc, [f64; 3], [f64; 3]), String> {
    if !target_radius.is_finite() || target_radius < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(format!(
            "3D equal: target radius {target_radius:?} must be finite and positive"
        ));
    }
    let start_vec = [
        start[0] - center[0],
        start[1] - center[1],
        start[2] - center[2],
    ];
    let old_r =
        (start_vec[0] * start_vec[0] + start_vec[1] * start_vec[1] + start_vec[2] * start_vec[2])
            .sqrt();
    if !old_r.is_finite() || old_r < crate::tolerances::DIRECTION_TOL {
        return Err("3D equal: arc start point coincides with center".into());
    }
    let u = [
        start_vec[0] / old_r,
        start_vec[1] / old_r,
        start_vec[2] / old_r,
    ];
    let n = arc.normal;
    let v = [
        n[1] * u[2] - n[2] * u[1],
        n[2] * u[0] - n[0] * u[2],
        n[0] * u[1] - n[1] * u[0],
    ];
    let new_start = [
        center[0] + u[0] * target_radius,
        center[1] + u[1] * target_radius,
        center[2] + u[2] * target_radius,
    ];
    let cos_s = arc.sweep_radians.cos();
    let sin_s = arc.sweep_radians.sin();
    let new_end = [
        center[0] + target_radius * (u[0] * cos_s + v[0] * sin_s),
        center[1] + target_radius * (u[1] * cos_s + v[1] * sin_s),
        center[2] + target_radius * (u[2] * cos_s + v[2] * sin_s),
    ];
    let updated = SpatialSketchArc {
        radius: target_radius,
        ..arc
    };
    Ok((updated, new_start, new_end))
}
