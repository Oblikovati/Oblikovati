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
    for parallel in parallel_constraints {
        if parallel.id.0 == 0 || !identities.insert(parallel.id) {
            return Err(format!(
                "spatial parallel constraint {:?}: expected a unique nonzero identity",
                parallel.id
            ));
        }
        if !line_ids.contains(&parallel.first_line)
            || !line_ids.contains(&parallel.second_line)
            || parallel.first_line == parallel.second_line
        {
            return Err(format!(
                "spatial parallel constraint {:?} ({:?}, {:?}): expected two distinct lines in the same sketch",
                parallel.id, parallel.first_line, parallel.second_line
            ));
        }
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
    let ref_dir = [
        ref_b[0] - ref_a[0],
        ref_b[1] - ref_a[1],
        ref_b[2] - ref_a[2],
    ];
    let ref_len =
        (ref_dir[0] * ref_dir[0] + ref_dir[1] * ref_dir[1] + ref_dir[2] * ref_dir[2]).sqrt();
    if !ref_len.is_finite() || ref_len < 1e-9 {
        return Err("3D parallel: reference line has degenerate length".into());
    }
    let u = [
        ref_dir[0] / ref_len,
        ref_dir[1] / ref_len,
        ref_dir[2] / ref_len,
    ];
    let seg_dir = [
        seg_b[0] - seg_a[0],
        seg_b[1] - seg_a[1],
        seg_b[2] - seg_a[2],
    ];
    let seg_len =
        (seg_dir[0] * seg_dir[0] + seg_dir[1] * seg_dir[1] + seg_dir[2] * seg_dir[2]).sqrt();
    if !seg_len.is_finite() || seg_len < 1e-9 {
        return Err("3D parallel: moved line has degenerate length".into());
    }
    let mid = [
        (seg_a[0] + seg_b[0]) * 0.5,
        (seg_a[1] + seg_b[1]) * 0.5,
        (seg_a[2] + seg_b[2]) * 0.5,
    ];
    if !mid.iter().all(|v| v.is_finite()) {
        return Err("3D parallel: non-finite segment midpoint".into());
    }
    let dot = seg_dir[0] * u[0] + seg_dir[1] * u[1] + seg_dir[2] * u[2];
    let sign = if dot < -1e-9 { -1.0 } else { 1.0 };
    let half = 0.5 * sign * seg_len;
    let new_a = [
        mid[0] - u[0] * half,
        mid[1] - u[1] * half,
        mid[2] - u[2] * half,
    ];
    let new_b = [
        mid[0] + u[0] * half,
        mid[1] + u[1] * half,
        mid[2] + u[2] * half,
    ];
    Ok((new_a, new_b))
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
            let seg_dir = [
                seg_b[0] - seg_a[0],
                seg_b[1] - seg_a[1],
                seg_b[2] - seg_a[2],
            ];
            let seg_len =
                (seg_dir[0] * seg_dir[0] + seg_dir[1] * seg_dir[1] + seg_dir[2] * seg_dir[2])
                    .sqrt();
            if !seg_len.is_finite() || seg_len < 1e-9 {
                return Err("3D parallel axis: moved line has degenerate length".into());
            }
            let (proj, fallback) = match axis {
                SpatialAxis::Xy => ([seg_dir[0], seg_dir[1], 0.0], [1.0, 0.0, 0.0]),
                SpatialAxis::Yz => ([0.0, seg_dir[1], seg_dir[2]], [0.0, 1.0, 0.0]),
                SpatialAxis::Xz => ([seg_dir[0], 0.0, seg_dir[2]], [1.0, 0.0, 0.0]),
                _ => ([1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
            };
            let proj_len = (proj[0] * proj[0] + proj[1] * proj[1] + proj[2] * proj[2]).sqrt();
            let dir = if proj_len.is_finite() && proj_len >= 1e-9 {
                proj
            } else {
                fallback
            };
            align_segment_parallel_to_line(seg_a, seg_b, [0.0, 0.0, 0.0], dir)
        }
    }
}

impl SpatialSketch {
    /// Replace points and axis-alignment constraints while preserving all other sketch geometry.
    pub fn with_points_and_axis_constraints(
        self,
        points: Vec<SpatialSketchPoint>,
        axis_constraints: Vec<SpatialSketchAxisConstraint>,
    ) -> Result<Self, String> {
        Self::build_validated(
            self.id,
            self.name,
            points,
            self.lines,
            self.arcs,
            self.splines,
            self.center_points,
            self.helices,
            self.constraints,
            axis_constraints,
            self.fix_constraints,
            self.colinear_constraints,
            self.equal_constraints,
            self.parallel_constraints,
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }
}
