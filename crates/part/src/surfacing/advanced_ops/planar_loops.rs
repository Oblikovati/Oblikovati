// SPDX-License-Identifier: GPL-2.0-only
//! The closed loops of a planar surface: which curves make them, and which loop is a hole (#4405).

use crate::{
    surfacing::{
        curve_tools::keypoint_join_curves,
        curves::NurbsCurve3D,
        trim_extend::{UvRegion, point_in_polygon},
    },
    tolerances::SPATIAL_CLOSURE_TOL_CM,
    vec3,
};

pub(super) type Polygon = Vec<[f64; 2]>;

/// The closed loops that `curves` make, in the order of the first curve of each loop. `None` when
/// a curve is in no closed loop.
///
/// # Example
/// ```ignore
/// let loops = closed_loops(&[circle, bottom, right, top, left]).expect("two loops");
/// ```
pub(crate) fn closed_loops(curves: &[NurbsCurve3D]) -> Option<Vec<NurbsCurve3D>> {
    let mut rest = curves.to_vec();
    let mut loops = Vec::new();
    while !rest.is_empty() {
        let mut path = rest.remove(0);
        while !is_closed_curve(&path) {
            let next = rest.iter().position(|curve| meets(&path, curve))?;
            path = keypoint_join_curves(&path, &rest.remove(next), SPATIAL_CLOSURE_TOL_CM).ok()?;
        }
        loops.push(path);
    }
    Some(loops)
}

fn ends(curve: &NurbsCurve3D) -> [[f64; 3]; 2] {
    let (start, end) = curve.domain();
    [curve.eval(start), curve.eval(end)]
}

/// The curve ends where it starts.
///
/// # Example
/// ```ignore
/// assert!(!is_closed_curve(&NurbsCurve3D::line([0.0; 3], [1.0, 0.0, 0.0])));
/// ```
pub(crate) fn is_closed_curve(curve: &NurbsCurve3D) -> bool {
    let [start, end] = ends(curve);
    vec3::dist(start, end) <= SPATIAL_CLOSURE_TOL_CM
}

fn meets(path: &NurbsCurve3D, curve: &NurbsCurve3D) -> bool {
    let near = |a: &[f64; 3], b: &[f64; 3]| vec3::dist(*a, *b) <= SPATIAL_CLOSURE_TOL_CM;
    let [path, other] = [ends(path), ends(curve)];
    !is_closed_curve(curve) && path.iter().any(|a| other.iter().any(|b| near(a, b)))
}

/// One region for each loop that has an even number of loops around it. The loops directly inside
/// it are its holes, thus an island in a hole is a region of its own.
pub(super) fn nested_regions(loops: &[Polygon]) -> Result<Vec<UvRegion>, String> {
    let around = (0..loops.len()).map(|inner| loops_around(loops, inner));
    let around = around.collect::<Result<Vec<_>, _>>()?;
    let holes_of = |outer: usize| {
        let depth = around[outer].len() + 1;
        let is_hole = |at: &usize| around[*at].len() == depth && around[*at].contains(&outer);
        let holes = (0..loops.len()).filter(is_hole);
        holes.map(|at| loops[at].clone()).collect()
    };
    let outers = (0..loops.len()).filter(|at| around[*at].len().is_multiple_of(2));
    let region = |outer: usize| UvRegion {
        outer: loops[outer].clone(),
        holes: holes_of(outer),
    };
    Ok(outers.map(region).collect())
}

fn loops_around(loops: &[Polygon], inner: usize) -> Result<Vec<usize>, String> {
    let mut around = Vec::new();
    for outer in (0..loops.len()).filter(|outer| *outer != inner) {
        if is_inside(loops, inner, outer)? {
            around.push(outer);
        }
    }
    Ok(around)
}

fn is_inside(loops: &[Polygon], inner: usize, outer: usize) -> Result<bool, String> {
    let (small, large) = (&loops[inner], &loops[outer]);
    let count = small.iter().filter(|at| point_in_polygon(**at, large));
    let count = count.count();
    let is_split = count != 0 && count != small.len();
    if is_split || small == large || polygons_cross(small, large) {
        return Err(format!(
            "set_planar loops {} and {} touch or cross: expected loops that are apart or one \
             inside the other",
            inner + 1,
            outer + 1
        ));
    }
    Ok(count > 0)
}

fn polygons_cross(a: &Polygon, b: &Polygon) -> bool {
    sides(a).any(|one| sides(b).any(|other| sides_cross(one, other)))
}

fn sides(polygon: &Polygon) -> impl Iterator<Item = [[f64; 2]; 2]> + '_ {
    let next = polygon.iter().cycle().skip(1);
    polygon.iter().zip(next).map(|(from, to)| [*from, *to])
}

fn sides_cross([a, b]: [[f64; 2]; 2], [c, d]: [[f64; 2]; 2]) -> bool {
    let turn = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    turn(a, b, c) * turn(a, b, d) < 0.0 && turn(c, d, a) * turn(c, d, b) < 0.0
}

#[cfg(test)]
#[path = "planar_loops_tests.rs"]
mod tests;
