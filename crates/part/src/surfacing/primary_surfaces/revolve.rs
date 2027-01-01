// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational NURBS surface of revolution (Piegl & Tiller Section 8.5, Algorithm A8.1, #4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError, basis::elevate_degree_4d, vec_add, vec_cross, vec_dot,
    vec_norm, vec_normalize, vec_scale, vec_sub,
};
use crate::surfacing::curves::NurbsCurve3D;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Construct an exact rational NURBS surface of revolution by sweeping `profile` around the axis
/// `(axis_origin, axis_dir)` through `angle_rad` in `(0, 2*pi]`.
///
/// Parameter `u in [0, 1]` is the revolution angle (quadratic rational arcs); parameter `v in [0, 1]`
/// is the normalized profile curve parameter.
///
/// Example:
/// ```ignore
/// let cyl = revolve_nurbs_surface(&line, [0.0; 3], [0.0, 0.0, 1.0], std::f64::consts::TAU)?;
/// ```ignore
pub fn revolve_nurbs_surface(
    profile: &NurbsCurve3D,
    axis_origin: [f64; 3],
    axis_dir: [f64; 3],
    angle_rad: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let (axis, angle) = validate_revolve_params(axis_origin, axis_dir, angle_rad)?;
    let arcs = RevolveArcs {
        start: 0.0,
        angle,
        rise: 0.0,
        count: revolve_arc_count(angle),
    };
    revolve_arcs(profile, (axis_origin, axis), &arcs, 2)
}

/// The equal arcs of a turn, and how far they go along the axis.
#[derive(Clone, Copy)]
pub(super) struct RevolveArcs {
    pub(super) start: f64,
    pub(super) angle: f64,
    /// The distance along the axis at the end of the turn.
    pub(super) rise: f64,
    pub(super) count: usize,
}

/// Turn `profile` about the axis with these arcs, with `degree` around the axis.
pub(super) fn revolve_arcs(
    profile: &NurbsCurve3D,
    (origin, axis): ([f64; 3], [f64; 3]),
    arcs: &RevolveArcs,
    degree: usize,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let prof = profile.normalized_domain();
    validate_profile_does_not_cross_axis(&prof, origin, axis)?;
    let knots = revolve_u_knots(arcs.count);
    let grid = build_revolve_grid(&prof, origin, axis, arcs);
    let (knots, (points, weights)) = raise_arcs(knots, grid, degree.max(2) - 2);
    NurbsSurfacePatch::new(
        degree.max(2),
        prof.degree,
        knots,
        prof.knots,
        points,
        Some(weights),
    )
}

type RevolveGrid = (Vec<Vec<[f64; 3]>>, Vec<Vec<f64>>);

/// The same arcs with a degree that is `more` higher.
fn raise_arcs(knots: Vec<f64>, grid: RevolveGrid, more: usize) -> (Vec<f64>, RevolveGrid) {
    if more == 0 {
        return (knots, grid);
    }
    let (mut raised_knots, mut raised) = (Vec::new(), RevolveGrid::default());
    for column in 0..grid.0[0].len() {
        let points = homogeneous_column(&grid, column);
        let (_, knots, points) = elevate_degree_4d(2, &knots, &points, more);
        raised.0.resize(points.len(), Vec::new());
        raised.1.resize(points.len(), Vec::new());
        for (row, [x, y, z, w]) in points.into_iter().enumerate() {
            raised.0[row].push([x / w, y / w, z / w]);
            raised.1[row].push(w);
        }
        raised_knots = knots;
    }
    (raised_knots, raised)
}

fn homogeneous_column((points, weights): &RevolveGrid, column: usize) -> Vec<[f64; 4]> {
    let rows = points.iter().zip(weights);
    rows.map(|(points, weights)| {
        let ([x, y, z], w) = (points[column], weights[column]);
        [x * w, y * w, z * w, w]
    })
    .collect()
}

pub(super) fn validate_revolve_params(
    origin: [f64; 3],
    dir: [f64; 3],
    angle: f64,
) -> Result<([f64; 3], f64), PrimarySurfaceError> {
    let err = PrimarySurfaceError::InvalidInput;
    if !angle.is_finite()
        || angle <= crate::tolerances::DIRECTION_TOL
        || angle > TAU + crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    {
        return Err(err(format!("revolve angle {angle} must be in (0, 2*pi]")));
    }
    if origin.iter().any(|c| !c.is_finite()) {
        return Err(err("revolve axis_origin must be finite".into()));
    }
    let axis = vec_normalize(dir).ok_or_else(|| err("revolve axis_dir must be non-zero".into()))?;
    Ok((axis, angle.min(TAU)))
}

fn revolve_arc_count(angle: f64) -> usize {
    let tol = crate::tolerances::DIRECTION_TOL;
    if angle <= FRAC_PI_2 + tol {
        1
    } else if angle <= PI + tol {
        2
    } else if angle <= 3.0 * FRAC_PI_2 + tol {
        3
    } else {
        4
    }
}

fn revolve_u_knots(narcs: usize) -> Vec<f64> {
    let mut u_knots = Vec::with_capacity(2 * narcs + 4);
    u_knots.extend_from_slice(&[0.0, 0.0, 0.0]);
    for seg in 1..narcs {
        let kv = (seg as f64) / (narcs as f64);
        u_knots.extend_from_slice(&[kv, kv]);
    }
    u_knots.extend_from_slice(&[1.0, 1.0, 1.0]);
    u_knots
}

fn build_revolve_grid(
    prof: &NurbsCurve3D,
    origin: [f64; 3],
    axis: [f64; 3],
    arcs: &RevolveArcs,
) -> RevolveGrid {
    let (nv, nu) = (prof.control_points.len(), 2 * arcs.count + 1);
    let (arc, frame) = (ArcSteps::new(arcs), (origin, axis));
    let (mut cv, mut wt) = (vec![vec![[0.0; 3]; nv]; nu], vec![vec![1.0; nv]; nu]);
    for j in 0..nv {
        let wj = prof.weights.as_ref().map_or(1.0, |ws| ws[j]);
        let pt = (prof.control_points[j], wj);
        fill_revolve_column((&mut cv, &mut wt), j, pt, frame, arc);
    }
    (cv, wt)
}

/// The steps between the control points of a turn.
#[derive(Clone, Copy)]
struct ArcSteps {
    count: usize,
    start: f64,
    /// The angle of one arc.
    angle: f64,
    /// The distance of one arc along the axis.
    rise: f64,
    middle_weight: f64,
}

impl ArcSteps {
    fn new(arcs: &RevolveArcs) -> Self {
        let count = arcs.count as f64;
        Self {
            count: arcs.count,
            start: arcs.start,
            angle: arcs.angle / count,
            rise: arcs.rise / count,
            middle_weight: (arcs.angle / (2.0 * count)).cos(),
        }
    }

    /// The angle and the distance along the axis after `arcs` arcs.
    fn at(&self, arcs: f64) -> (f64, f64) {
        (self.start + arcs * self.angle, arcs * self.rise)
    }

    /// The place with this distance from the axis after `arcs` arcs.
    fn point(&self, [c, xh, yh, axis]: [[f64; 3]; 4], radius: f64, arcs: f64) -> [f64; 3] {
        let (angle, rise) = self.at(arcs);
        let (sin, cos) = angle.sin_cos();
        let center = vec_add(c, vec_scale(axis, rise));
        let radial = vec_add(vec_scale(xh, radius * cos), vec_scale(yh, radius * sin));
        vec_add(center, radial)
    }
}

fn fill_revolve_column(
    grid: (&mut [Vec<[f64; 3]>], &mut [Vec<f64>]),
    j: usize,
    (pj, wj): ([f64; 3], f64),
    (origin, axis): ([f64; 3], [f64; 3]),
    steps: ArcSteps,
) {
    let c = vec_add(origin, vec_scale(axis, vec_dot(vec_sub(pj, origin), axis)));
    let radial = vec_sub(pj, c);
    let r = vec_norm(radial);
    if r < crate::tolerances::SINGULARITY_TOL {
        return fill_axis_pole_column(grid, j, (c, axis), wj, steps);
    }
    let xh = vec_scale(radial, 1.0 / r);
    let frame = [c, xh, vec_cross(axis, xh), axis];
    fill_arc_column(grid, j, frame, (r, wj), steps);
}

fn fill_axis_pole_column(
    (cv_grid, weights): (&mut [Vec<[f64; 3]>], &mut [Vec<f64>]),
    j: usize,
    (center, axis): ([f64; 3], [f64; 3]),
    wj: f64,
    steps: ArcSteps,
) {
    let wm = steps.middle_weight;
    let place = |arcs: f64| vec_add(center, vec_scale(axis, steps.at(arcs).1));
    for m in 0..=steps.count {
        (cv_grid[2 * m][j], weights[2 * m][j]) = (place(m as f64), wj);
        if m < steps.count {
            let middle = place((m as f64) + 0.5);
            (cv_grid[2 * m + 1][j], weights[2 * m + 1][j]) = (middle, wj * wm);
        }
    }
}

fn fill_arc_column(
    (cv, wt): (&mut [Vec<[f64; 3]>], &mut [Vec<f64>]),
    j: usize,
    frame: [[f64; 3]; 4],
    (r, wj): (f64, f64),
    steps: ArcSteps,
) {
    let wm = steps.middle_weight;
    for m in 0..=steps.count {
        (cv[2 * m][j], wt[2 * m][j]) = (steps.point(frame, r, m as f64), wj);
        if m < steps.count {
            let corner = steps.point(frame, r / wm, (m as f64) + 0.5);
            (cv[2 * m + 1][j], wt[2 * m + 1][j]) = (corner, wj * wm);
        }
    }
}

/// Reject profile curves that cross the revolution axis (opposite radial half-planes),
/// while allowing poles that lie directly on the axis (e.g. sphere/cone endpoints).
fn validate_profile_does_not_cross_axis(
    prof: &NurbsCurve3D,
    origin: [f64; 3],
    axis: [f64; 3],
) -> Result<(), PrimarySurfaceError> {
    let mut ref_r: Option<[f64; 3]> = None;
    for i in 0..=16 {
        let Some(rh) = profile_radial_unit(prof.eval((i as f64) / 16.0), origin, axis) else {
            continue;
        };
        if ref_r.is_some_and(|r0| vec_dot(r0, rh) < -0.5 && vec_norm(vec_cross(r0, rh)) < 1e-3) {
            return Err(PrimarySurfaceError::DegenerateGeometry(
                "profile curve crosses the revolve axis".into(),
            ));
        }
        ref_r.get_or_insert(rh);
    }
    Ok(())
}

fn profile_radial_unit(p: [f64; 3], axis_origin: [f64; 3], axis: [f64; 3]) -> Option<[f64; 3]> {
    let rel = vec_sub(p, axis_origin);
    let radial = vec_sub(rel, vec_scale(axis, vec_dot(rel, axis)));
    let r = vec_norm(radial);
    (r >= crate::tolerances::DIRECTION_TOL).then(|| vec_scale(radial, 1.0 / r))
}
