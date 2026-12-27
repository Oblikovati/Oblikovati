// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch Parallel constraint representation, validation, and alignment math.
use std::collections::BTreeSet;

use super::{SpatialAxis, SpatialSketch, SpatialSketchAxisConstraint, SpatialSketchPoint};
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D Parallel relation aligning two spatial sketch lines to the same direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchParallelConstraint {
    pub id: SketchEntityId,
    pub first_line: SketchEntityId,
    pub second_line: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

/// Validate 3D Parallel constraints: unique nonzero IDs and two distinct lines in the same sketch.
pub(super) fn validate_parallel_constraints(
    parallel_constraints: &[SpatialSketchParallelConstraint],
    line_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for p in parallel_constraints {
        validate_one_parallel(p, line_ids, identities)?;
    }
    Ok(())
}

fn validate_one_parallel(
    p: &SpatialSketchParallelConstraint,
    line_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    let id = p.id;
    if id.0 == 0 || !identities.insert(id) {
        return Err(format!(
            "spatial parallel constraint {id:?}: expected a unique nonzero identity"
        ));
    }
    let ok = p.first_line != p.second_line
        && line_ids.contains(&p.first_line)
        && line_ids.contains(&p.second_line);
    if !ok {
        return Err(format!(
            "spatial parallel constraint {id:?} ({:?}, {:?}): expected two distinct lines in the same sketch",
            p.first_line, p.second_line
        ));
    }
    Ok(())
}

/// Rotate segment `seg_a..seg_b` around its midpoint so its direction is parallel to `ref_a..ref_b`,
/// preserving the moved segment's midpoint, length, and closest orientation.
/// Example: `align_segment_parallel_to_line(a, b, ref_a, ref_b)?`.
pub fn align_segment_parallel_to_line(
    seg_a: [f64; 3],
    seg_b: [f64; 3],
    ref_a: [f64; 3],
    ref_b: [f64; 3],
) -> Result<([f64; 3], [f64; 3]), String> {
    let (u, seg_dir, seg_len, mid) =
        super::constraints::segment_reference_frame(seg_a, seg_b, ref_a, ref_b, "3D parallel")?;
    if !mid.iter().all(|v| v.is_finite()) {
        return Err("3D parallel: non-finite segment midpoint".into());
    }
    let half = super::constraints::oriented_half_len(seg_dir, u, seg_len);
    let offset = crate::vec3::scale(u, half);
    Ok((crate::vec3::sub(mid, offset), crate::vec3::add(mid, offset)))
}

/// Rotate segment `seg_a..seg_b` around its midpoint so it is parallel to `axis` (or parallel to
/// the reference coordinate plane for `Xy`/`Yz`/`Xz`), preserving midpoint and length.
/// Example: `align_segment_parallel_to_axis(a, b, SpatialAxis::X)?`.
pub fn align_segment_parallel_to_axis(
    seg_a: [f64; 3],
    seg_b: [f64; 3],
    axis: SpatialAxis,
) -> Result<([f64; 3], [f64; 3]), String> {
    match axis {
        SpatialAxis::X | SpatialAxis::Y | SpatialAxis::Z => {
            align_segment_parallel_to_line(seg_a, seg_b, [0.0, 0.0, 0.0], axis.unit())
        }
        SpatialAxis::Xy | SpatialAxis::Yz | SpatialAxis::Xz => {
            let dir = projected_plane_dir(seg_a, seg_b, axis)?;
            align_segment_parallel_to_line(seg_a, seg_b, [0.0, 0.0, 0.0], dir)
        }
    }
}

fn projected_plane_dir(
    seg_a: [f64; 3],
    seg_b: [f64; 3],
    axis: SpatialAxis,
) -> Result<[f64; 3], String> {
    let d = crate::vec3::sub(seg_b, seg_a);
    let len = crate::vec3::norm(d);
    if !len.is_finite() || len < crate::tolerances::DIRECTION_TOL {
        return Err("3D parallel axis: moved line has degenerate length".into());
    }
    let (proj, fallback) = plane_projection_and_fallback(d, axis);
    let plen = crate::vec3::norm(proj);
    Ok(
        if plen.is_finite() && plen >= crate::tolerances::DIRECTION_TOL {
            proj
        } else {
            fallback
        },
    )
}

fn plane_projection_and_fallback(d: [f64; 3], axis: SpatialAxis) -> ([f64; 3], [f64; 3]) {
    match axis {
        SpatialAxis::Xy => ([d[0], d[1], 0.0], [1.0, 0.0, 0.0]),
        SpatialAxis::Yz => ([0.0, d[1], d[2]], [0.0, 1.0, 0.0]),
        SpatialAxis::Xz => ([d[0], 0.0, d[2]], [1.0, 0.0, 0.0]),
        _ => ([1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    }
}

impl SpatialSketch {
    /// Replace points and axis-alignment constraints while preserving all other sketch geometry.
    pub fn with_points_and_axis_constraints(
        mut self,
        points: Vec<SpatialSketchPoint>,
        axis_constraints: Vec<SpatialSketchAxisConstraint>,
    ) -> Result<Self, String> {
        self.points = points;
        self.axis_constraints = axis_constraints;
        self.rebuild_core_validated()
    }
}
