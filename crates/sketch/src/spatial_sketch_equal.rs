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
        validate_one_equal(equal, line_ids, arc_ids, identities)?;
    }
    Ok(())
}

fn validate_one_equal(
    equal: &SpatialSketchEqualConstraint,
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    let id = equal.id;
    if id.0 == 0 || !identities.insert(id) {
        return Err(format!(
            "spatial equal constraint {id:?}: expected a unique nonzero identity"
        ));
    }
    if equal.first_entity == equal.second_entity {
        return Err(format!(
            "spatial equal constraint {id:?}: expected two distinct entities"
        ));
    }
    require_matching_equal_pair(equal, line_ids, arc_ids)
}

fn require_matching_equal_pair(
    equal: &SpatialSketchEqualConstraint,
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    if matching_equal_pair(equal, line_ids, arc_ids) {
        return Ok(());
    }
    let (id, a, b) = (equal.id, equal.first_entity, equal.second_entity);
    Err(format!(
        "spatial equal constraint {id:?} ({a:?}, {b:?}): expected two lines or two arcs in the same sketch"
    ))
}

fn matching_equal_pair(
    equal: &SpatialSketchEqualConstraint,
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
) -> bool {
    (line_ids.contains(&equal.first_entity) && line_ids.contains(&equal.second_entity))
        || (arc_ids.contains(&equal.first_entity) && arc_ids.contains(&equal.second_entity))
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
    let step = crate::vec3::scale(unit_segment_dir(seg_a, seg_b)?, target_len);
    if anchor_end {
        Ok((crate::vec3::sub(seg_b, step), seg_b))
    } else {
        Ok((seg_a, crate::vec3::add(seg_a, step)))
    }
}

fn unit_segment_dir(seg_a: [f64; 3], seg_b: [f64; 3]) -> Result<[f64; 3], String> {
    let d = [
        seg_b[0] - seg_a[0],
        seg_b[1] - seg_a[1],
        seg_b[2] - seg_a[2],
    ];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if !len.is_finite() || len < crate::tolerances::DIRECTION_TOL {
        return Err("3D equal: moved line has degenerate length".into());
    }
    Ok([d[0] / len, d[1] / len, d[2] / len])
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
    let u = unit_radial_dir(center, start)?;
    let (ns, ne) = resized_arc_endpoints([center, u, arc.normal], arc.sweep_radians, target_radius);
    let updated = SpatialSketchArc {
        radius: target_radius,
        ..arc
    };
    Ok((updated, ns, ne))
}

fn unit_radial_dir(center: [f64; 3], start: [f64; 3]) -> Result<[f64; 3], String> {
    let d = [
        start[0] - center[0],
        start[1] - center[1],
        start[2] - center[2],
    ];
    let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if !r.is_finite() || r < crate::tolerances::DIRECTION_TOL {
        return Err("3D equal: arc start point coincides with center".into());
    }
    Ok([d[0] / r, d[1] / r, d[2] / r])
}

fn resized_arc_endpoints([c, u, n]: [[f64; 3]; 3], sweep: f64, r: f64) -> ([f64; 3], [f64; 3]) {
    let v = [
        n[1] * u[2] - n[2] * u[1],
        n[2] * u[0] - n[0] * u[2],
        n[0] * u[1] - n[1] * u[0],
    ];
    let (cs, sn) = (sweep.cos(), sweep.sin());
    let s = [c[0] + u[0] * r, c[1] + u[1] * r, c[2] + u[2] * r];
    let e = [
        c[0] + r * (u[0] * cs + v[0] * sn),
        c[1] + r * (u[1] * cs + v[1] * sn),
        c[2] + r * (u[2] * cs + v[2] * sn),
    ];
    (s, e)
}
