// SPDX-License-Identifier: GPL-2.0-only
//! Curves that a 3D sketch takes from the exact surface of a face or from an edge (#4426).
//!
//! A projection goes to the full surface of the face, also outside its edges, as the projection
//! on a plane does. A section stays inside the edges of the face.

use super::sample_edge_polyline;
use crate::kernel::body_queries::collect_unique_shapes;
use crate::tolerances::{
    DIRECTION_TOL, SINGULARITY_TOL, SPATIAL_CLOSURE_TOL_CM, SURFACE_CURVE_CHORD_CM,
};
use martensite_tkbo::brep_algo_api::BRepAlgoAPISection;
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorCurve,
    topods::{self, Shape},
};
use martensite_tkernel::standard::{Failure, Handle};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dCurve,
    geom::{GeomLine, GeomSurface},
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkgeomalgo::geom_api::{IntCS, ProjectPointOnSurf};
use martensite_tkgeombase::extrema::ExtAlgo;
use martensite_tkmath::{
    geom_abs::CurveType,
    gp::{Direction3, Plane3, Point3},
};

type Vec3 = [f64; 3];
type Path = Vec<Vec3>;
/// The center and the normal of a round curve, and the path of the curve.
pub(crate) type EdgeCurve = (Option<[Vec3; 2]>, Path);

/// Steps in which a wrap adds up the length on the surface. A constant metric, such as on a
/// cylinder, is exact with each number of steps.
const WRAP_STEPS: usize = 128;

/// The center and the normal of a round edge (`None` for the other curves), and its path. The
/// path of a round edge goes counterclockwise about the normal.
pub(crate) fn edge_path(edge: &Shape) -> Result<EdgeCurve, String> {
    let path = sample_edge_polyline(edge, SURFACE_CURVE_CHORD_CM)?;
    if path.len() < 2 {
        return Err("an edge without length has no curve".into());
    }
    let curve = BRepAdaptorCurve::with_edge(&topods::edge(edge).map_err(text)?).map_err(text)?;
    if curve.get_type().map_err(text)? != CurveType::Circle {
        return Ok((None, path));
    }
    let circle = curve.circle().map_err(text)?;
    let is_reversed = edge.orientation() == Orientation::Reversed;
    let sign = if is_reversed { -1.0 } else { 1.0 };
    let normal = circle.axis().direction().coordinates().map(|c| sign * c);
    Ok((Some([*circle.location().coordinates(), normal]), path))
}

/// The paths of `edges` as in [`edge_path`]. The edges on one circle become one curve where they
/// meet, because the seam of a surface cuts a circle in parts.
pub(crate) fn joined_edge_paths(edges: &[Shape]) -> Result<Vec<EdgeCurve>, String> {
    let curves = edges.iter().map(edge_path).collect::<Result<Vec<_>, _>>()?;
    let (round, mut found): (Vec<_>, Vec<_>) = curves.into_iter().partition(|it| it.0.is_some());
    for (circle, paths) in group_round_paths(round)? {
        found.extend(
            joined(paths)
                .into_iter()
                .map(|path| (Some(turned_with(circle, &path)), path)),
        );
    }
    Ok(found)
}

type RoundGroup = ([Vec3; 2], Vec<Path>);

fn group_round_paths(round: Vec<EdgeCurve>) -> Result<Vec<RoundGroup>, String> {
    let mut circles: Vec<([Vec3; 2], Vec<Path>)> = Vec::new();
    for (circle, path) in round {
        let circle = circle.ok_or("a round edge: expected its center and its normal")?;
        if let Some((_, paths)) = circles
            .iter_mut()
            .find(|(o, ps)| is_same_circle((o, &ps[0]), (&circle, &path)))
        {
            paths.push(path);
        } else {
            circles.push((circle, vec![path]));
        }
    }
    Ok(circles)
}

fn is_same_circle((a, on_a): (&[Vec3; 2], &Path), (b, on_b): (&[Vec3; 2], &Path)) -> bool {
    let is_parallel = 1.0 - dot(a[1], b[1]).abs() <= DIRECTION_TOL;
    let radius = |circle: &[Vec3; 2], path: &Path| distance(circle[0], path[0]);
    let is_same_size = (radius(a, on_a) - radius(b, on_b)).abs() <= SPATIAL_CLOSURE_TOL_CM;
    meets(a[0], b[0]) && is_parallel && is_same_size
}

/// The circle with the normal about which `path` goes counterclockwise. A joint can turn a path.
fn turned_with([center, normal]: [Vec3; 2], path: &Path) -> [Vec3; 2] {
    let [from, to]: [Vec3; 2] =
        std::array::from_fn(|at| std::array::from_fn(|i| path[at][i] - center[i]));
    let turn: Vec3 = std::array::from_fn(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        from[j].mul_add(to[k], -(from[k] * to[j]))
    });
    let sign = if dot(turn, normal) < 0.0 { -1.0 } else { 1.0 };
    [center, normal.map(|part| sign * part)]
}

/// The nearest surface point of each point of `path`.
pub(crate) fn closest_on_face(face: &Shape, path: &[Vec3]) -> Result<Path, String> {
    let surface = surface_of(face)?;
    let nearest = |at: &Vec3| {
        let (u, v) = parameters_near(&surface, *at)?;
        value(&surface, u, v)
    };
    path.iter().map(nearest).collect()
}

/// The surface point that is nearest to each point of `path` on its line along `direction`.
pub(crate) fn along_vector_on_face(
    face: &Shape,
    path: &[Vec3],
    direction: Vec3,
) -> Result<Path, String> {
    let surface = surface_of(face)?;
    let along = Direction3::new(direction[0], direction[1], direction[2]).map_err(text)?;
    path.iter()
        .map(|&at| pierce_surface(&surface, at, along, direction))
        .collect()
}

fn pierce_surface(
    surface: &Handle<dyn GeomSurface>,
    at: Vec3,
    along: Direction3,
    direction: Vec3,
) -> Result<Vec3, String> {
    let pts = intersect_line_surface(surface, at, along)?;
    pts.into_iter()
        .min_by(|a, b| distance(*a, at).total_cmp(&distance(*b, at)))
        .ok_or_else(|| {
            format!(
                "the line from {at:?} along {direction:?} does not meet the surface of the face"
            )
        })
}

fn intersect_line_surface(
    surface: &Handle<dyn GeomSurface>,
    at: Vec3,
    along: Direction3,
) -> Result<Vec<Vec3>, String> {
    let line = GeomLine::from_point(point(at), along);
    let hits = IntCS::with_curve(&Handle::new(line).cast(), surface).map_err(text)?;
    let count = hits.nb_points().map_err(text)?;
    (1..=count)
        .map(|i| hits.point(i).map(|h| *h.coordinates()).map_err(text))
        .collect()
}

/// Lay a flat path on the surface and keep its lengths: the coordinates in the frame
/// `[origin, x axis, y axis]` become lengths along the U and V lines of the surface.
pub(crate) fn wrapped_on_face(
    face: &Shape,
    path: &[Vec3],
    [origin, x_axis, y_axis]: [Vec3; 3],
) -> Result<Path, String> {
    let surface = surface_of(face)?;
    let (u0, v0) = parameters_near(&surface, origin)?;
    let lay = |at: &Vec3| {
        let offset: Vec3 = std::array::from_fn(|i| at[i] - origin[i]);
        let v = travel(v0, dot(offset, y_axis), |v| Ok(speeds(&surface, u0, v)?[1]))?;
        let u = travel(u0, dot(offset, x_axis), |u| Ok(speeds(&surface, u, v)?[0]))?;
        value(&surface, u, v)
    };
    path.iter().map(lay).collect()
}

/// The surface points of the parameters `uv`.
pub(crate) fn uv_on_face(face: &Shape, uv: &[[f64; 2]]) -> Result<Path, String> {
    let surface = surface_of(face)?;
    uv.iter().map(|&[u, v]| value(&surface, u, v)).collect()
}

/// The curves in which a face meets the infinite plane `[origin, normal]`.
pub(crate) fn plane_section(
    face: &Shape,
    [origin, normal]: [Vec3; 2],
) -> Result<Vec<Path>, String> {
    let [x, y, z] = normal;
    let plane = Plane3::new(point(origin), Direction3::new(x, y, z).map_err(text)?);
    let plane = plane.map_err(text)?;
    section_paths(&BRepAlgoAPISection::from_shape_plane(face, plane, true).map_err(text)?)
}

/// The curves in which two faces meet.
pub(crate) fn face_section(first: &Shape, second: &Shape) -> Result<Vec<Path>, String> {
    let section = BRepAlgoAPISection::from_shapes(first, second, None, true).map_err(text)?;
    section_paths(&section)
}

fn section_paths(section: &BRepAlgoAPISection) -> Result<Vec<Path>, String> {
    let edges = section.shape().to_shape();
    let edges = collect_unique_shapes(&edges, ShapeEnum::Edge, ShapeEnum::Shape)?;
    let paths = edges
        .iter()
        .map(|edge| sample_edge_polyline(edge, SURFACE_CURVE_CHORD_CM));
    let mut paths = paths.collect::<Result<Vec<_>, _>>()?;
    paths.retain(|path| path.len() >= 2);
    Ok(joined(paths))
}

/// Join the paths that have a common end, because the seam of a surface cuts one curve in two.
fn joined(paths: Vec<Path>) -> Vec<Path> {
    let mut chains: Vec<Path> = Vec::new();
    for mut path in paths {
        // A path can close the gap between two chains, thus look again after each joint.
        while let Some(index) = chains.iter().position(|chain| touches(chain, &path)) {
            path = joint(chains.remove(index), path);
        }
        chains.push(path);
    }
    chains
}

fn touches(chain: &Path, path: &Path) -> bool {
    let is_open = |it: &Path| !meets(it[0], it[it.len() - 1]);
    let ends = |it: &Path| [it[0], it[it.len() - 1]];
    let common = |a: Vec3| ends(path).into_iter().any(|b| meets(a, b));
    is_open(chain) && is_open(path) && ends(chain).into_iter().any(common)
}

fn joint(mut chain: Path, mut path: Path) -> Path {
    let last = |it: &Path| it[it.len() - 1];
    if !meets(last(&chain), path[0]) && !meets(last(&chain), last(&path)) {
        chain.reverse();
    }
    if !meets(last(&chain), path[0]) {
        path.reverse();
    }
    chain.extend(path.into_iter().skip(1));
    chain
}

fn meets(a: Vec3, b: Vec3) -> bool {
    distance(a, b) <= SPATIAL_CLOSURE_TOL_CM
}

/// The parameter at the signed length `target` from `start` on a line with the metric `speed`.
fn travel(
    start: f64,
    target: f64,
    speed: impl Fn(f64) -> Result<f64, String>,
) -> Result<f64, String> {
    let step = target / WRAP_STEPS as f64;
    (0..WRAP_STEPS).try_fold(start, |at, _| {
        // The middle of the step gives the metric, thus the error is of the second order.
        let middle = at + 0.5 * step / regular(speed(at)?)?;
        Ok(at + step / regular(speed(middle)?)?)
    })
}

fn regular(speed: f64) -> Result<f64, String> {
    if speed > SINGULARITY_TOL {
        return Ok(speed);
    }
    Err("the wrapped curve goes across a singular point of the surface".into())
}

/// The lengths of the two first derivatives of the surface.
fn speeds(surface: &Handle<dyn GeomSurface>, u: f64, v: f64) -> Result<[f64; 2], String> {
    let frame = surface.d1(u, v).map_err(text)?;
    Ok([frame.d1u.magnitude(), frame.d1v.magnitude()])
}

/// The surface parameters of the place on the surface of `face` that is nearest to `at`.
pub(super) fn parameters_on_face(face: &Shape, at: Vec3) -> Result<(f64, f64), String> {
    parameters_near(&surface_of(face)?, at)
}

fn parameters_near(surface: &Handle<dyn GeomSurface>, at: Vec3) -> Result<(f64, f64), String> {
    let nearest = ProjectPointOnSurf::with_surface(point(at), surface, ExtAlgo::Grad);
    let nearest = nearest.map_err(text)?;
    let found = nearest.lower_distance_parameters();
    found.map_err(|_| {
        format!("point {at:?}: expected one nearest point on the surface, not a point on its axis")
    })
}

pub(super) fn surface_of(face: &Shape) -> Result<Handle<dyn GeomSurface>, String> {
    BRepTool::surface(&topods::face(face).map_err(text)?).map_err(text)
}

pub(super) fn value(surface: &Handle<dyn GeomSurface>, u: f64, v: f64) -> Result<Vec3, String> {
    Ok(*surface.value(u, v).map_err(text)?.coordinates())
}

fn point([x, y, z]: Vec3) -> Point3 {
    Point3::new(x, y, z)
}

fn distance(a: Vec3, b: Vec3) -> f64 {
    let gap: Vec3 = std::array::from_fn(|i| a[i] - b[i]);
    dot(gap, gap).sqrt()
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn text(cause: Failure) -> String {
    cause.to_string()
}
