// SPDX-License-Identifier: GPL-2.0-only
//! Least-squares cylinders, cones, and spheres through the vertices of mesh facets (#4395).
//!
//! A solution is only a candidate: its deviation from the vertices decides if it is a fit.
use super::{FacetGeometry, FittedFace, make_axis3, normalize, primary_tangent};
use crate::{
    surfacing::primary_surfaces::basis::solve_linear_system,
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
    vec3::{add, cross, dot, norm, scale, sub},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::standard::Failure;
use martensite_tkmath::gp::{Cone3, Cylinder3, Sphere3};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeFace;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// A patch of a sphere must stay on one side of its center; a larger one becomes the full sphere.
const SPHERE_PATCH_COSINE: f64 = 0.1; // tol:angular

/// An axis with two directions that are normal to it.
struct AxisFrame {
    origin: [f64; 3],
    axis: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
}

/// Cylinder coordinates of a point: angle, distance from the axis, and height.
struct Polar {
    angle: f64,
    radius: f64,
    height: f64,
}

impl AxisFrame {
    fn new(origin: [f64; 3], axis: [f64; 3]) -> Result<Self, String> {
        let x = primary_tangent(&[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], axis)?;
        let y = cross(axis, x);
        Ok(Self { origin, axis, x, y })
    }

    fn polar(&self, point: [f64; 3]) -> Polar {
        let from = sub(point, self.origin);
        let (x, y) = (dot(from, self.x), dot(from, self.y));
        Polar {
            angle: y.atan2(x),
            radius: x.hypot(y),
            height: dot(from, self.axis),
        }
    }

    /// The angles that the facets cover, as a start and an end.
    fn turn(&self, facets: &[FacetGeometry]) -> (f64, f64) {
        let spans = facets.iter().filter_map(|facet| {
            let polar = facet.vertices.iter().map(|point| self.polar(*point));
            // A point on the axis, such as the tip of a cone, has no angle.
            let off_axis = polar.filter(|polar| polar.radius > GEOMETRIC_COINCIDENCE_TOL);
            angular_span(&off_axis.map(|polar| polar.angle).collect::<Vec<_>>())
        });
        covered_turn(spans.collect())
    }
}

fn points(facets: &[FacetGeometry]) -> impl Iterator<Item = [f64; 3]> + Clone + '_ {
    facets
        .iter()
        .flat_map(|facet| facet.vertices.iter().copied())
}

fn largest(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(0.0, f64::max)
}

fn range(values: impl Iterator<Item = f64>) -> (f64, f64) {
    let start = (f64::INFINITY, f64::NEG_INFINITY);
    values.fold(start, |(low, high), value| {
        (low.min(value), high.max(value))
    })
}

/// Solve the normal equations of `row . x = value` for `N` unknowns.
fn least_squares<const N: usize>(
    rows: impl Iterator<Item = ([f64; N], f64)>,
) -> Result<[f64; N], String> {
    let mut matrix = vec![vec![0.0; N]; N];
    let mut right = vec![[0.0]; N];
    for (row, value) in rows {
        for (line, factor) in row.iter().enumerate() {
            for (column, other) in row.iter().enumerate() {
                matrix[line][column] += factor * other;
            }
            right[line][0] += factor * value;
        }
    }
    let solved = solve_linear_system(matrix, right);
    let solved =
        solved.map_err(|_| "fit mesh face: the facets are flat, expected a curved area")?;
    Ok(std::array::from_fn(|index| solved[index][0]))
}

/// The direction that is normal to all vectors; opposite vectors count the same.
fn common_normal(vectors: &[[f64; 3]]) -> Result<[f64; 3], String> {
    let mut sum = [0.0; 3];
    for other in &vectors[1..] {
        let normal = cross(vectors[0], *other);
        let side = if dot(normal, sum) < 0.0 { -1.0 } else { 1.0 };
        sum = add(sum, scale(normal, side));
    }
    normalize(sum).ok_or_else(|| "fit mesh face: expected facets in different directions".into())
}

/// A cylinder: each facet is parallel to the axis.
pub(super) fn fit_cylinder(facets: &[FacetGeometry]) -> Result<FittedFace, String> {
    let normals: Vec<_> = facets.iter().map(|f| f.normal).collect();
    let mut frame = AxisFrame::new(facets[0].centroid, common_normal(&normals)?)?;
    let (radius, offset) = fit_cylinder_circle(&frame, facets)?;
    frame.origin = add(frame.origin, offset);
    let polar = points(facets).map(|pt| frame.polar(pt));
    let deviation = largest(polar.clone().map(|p| (p.radius - radius).abs()));
    let (bottom, top) = range(polar.map(|p| p.height));
    let (start, end) = frame.turn(facets);
    let cyl = Cylinder3::new(make_axis3(frame.origin, frame.axis, frame.x)?, radius)
        .map_err(|c| c.to_string())?;
    let face = made(BRepBuilderAPIMakeFace::from_cylinder_bounds(
        cyl,
        (start, end, bottom, top),
    ))?;
    Ok(FittedFace { face, deviation })
}

fn fit_cylinder_circle(
    frame: &AxisFrame,
    facets: &[FacetGeometry],
) -> Result<(f64, [f64; 3]), String> {
    let circle = points(facets).map(|pt| {
        let p = frame.polar(pt);
        let (x, y) = (p.radius * p.angle.cos(), p.radius * p.angle.sin());
        ([2.0 * x, 2.0 * y, 1.0], x * x + y * y)
    });
    let [x, y, rest] = least_squares(circle)?;
    Ok((
        (rest + x * x + y * y).sqrt(),
        add(scale(frame.x, x), scale(frame.y, y)),
    ))
}

/// A cone: the planes of all facets go through its tip.
pub(super) fn fit_cone(facets: &[FacetGeometry]) -> Result<FittedFace, String> {
    let planes = facets.iter();
    let tip = least_squares(planes.map(|facet| (facet.normal, dot(facet.normal, facet.centroid))))?;
    let rays: Vec<_> = points(facets)
        .filter_map(|point| normalize(sub(point, tip)))
        .collect();
    let (first, others) = rays.split_first().ok_or("fit mesh face: no facets")?;
    let changes: Vec<_> = others.iter().map(|ray| sub(*ray, *first)).collect();
    // The longest difference gives the best condition for the products with the others.
    let longest = changes.iter().copied();
    let longest = longest.max_by(|a, b| norm(*a).total_cmp(&norm(*b)));
    let vectors: Vec<_> = longest.into_iter().chain(changes.iter().copied()).collect();
    let axis = common_normal(&vectors)?;
    let axis = scale(axis, dot(axis, *first).signum());
    cone_face(facets, &AxisFrame::new(tip, axis)?)
}

fn cone_face(facets: &[FacetGeometry], frame: &AxisFrame) -> Result<FittedFace, String> {
    let polar = points(facets).map(|point| frame.polar(point));
    let slope = polar.clone().map(|polar| ([polar.height], polar.radius));
    let [slope] = least_squares(slope)?;
    let (sine, cosine) = slope.atan().sin_cos();
    let away = |polar: Polar| (polar.radius * cosine - polar.height * sine).abs();
    let deviation = largest(polar.clone().map(away));
    let (low, high) = range(polar.map(|polar| polar.height));
    let (start, end) = frame.turn(facets);
    let base = add(frame.origin, scale(frame.axis, low));
    let axes = make_axis3(base, frame.axis, frame.x)?;
    let cone = Cone3::new(axes, slope.atan(), (low * slope).max(0.0));
    let cone = cone.map_err(|cause| cause.to_string())?;
    let bounds = (start, end, 0.0, (high - low) / cosine);
    let face = made(BRepBuilderAPIMakeFace::from_cone_bounds(cone, bounds))?;
    Ok(FittedFace { face, deviation })
}

/// A sphere: each vertex has the same distance from the center.
pub(super) fn fit_sphere(facets: &[FacetGeometry]) -> Result<FittedFace, String> {
    let (center, radius) = solve_sphere_center_radius(facets)?;
    let deviation = largest(points(facets).map(|p| (norm(sub(p, center)) - radius).abs()));
    let rays: Vec<_> = points(facets)
        .filter_map(|p| normalize(sub(p, center)))
        .collect();
    let middle = normalize(rays.iter().copied().fold([0.0; 3], add)).unwrap_or(facets[0].normal);
    let pole = primary_tangent(&facets[0].vertices, middle)?;
    let sphere =
        Sphere3::new(make_axis3(center, pole, middle)?, radius).map_err(|c| c.to_string())?;
    let face = made(BRepBuilderAPIMakeFace::from_sphere_bounds(
        sphere,
        sphere_bounds(&rays, middle, pole),
    ))?;
    Ok(FittedFace { face, deviation })
}

fn solve_sphere_center_radius(facets: &[FacetGeometry]) -> Result<([f64; 3], f64), String> {
    let near = facets[0].centroid;
    let rows = points(facets).map(|point| {
        let [x, y, z] = sub(point, near);
        ([2.0 * x, 2.0 * y, 2.0 * z, 1.0], x * x + y * y + z * z)
    });
    let [x, y, z, rest] = least_squares(rows)?;
    let offset = [x, y, z];
    Ok((add(near, offset), (rest + dot(offset, offset)).sqrt()))
}

/// The longitudes from `middle` and the latitudes from the plane normal to `pole`.
fn sphere_bounds(rays: &[[f64; 3]], middle: [f64; 3], pole: [f64; 3]) -> (f64, f64, f64, f64) {
    if rays
        .iter()
        .any(|ray| dot(*ray, middle) < SPHERE_PATCH_COSINE)
    {
        return (0.0, TAU, -FRAC_PI_2, FRAC_PI_2);
    }
    let side = cross(pole, middle);
    let longitudes = rays
        .iter()
        .map(|ray| dot(*ray, side).atan2(dot(*ray, middle)));
    let (west, east) = range(longitudes);
    let latitudes = rays
        .iter()
        .map(|ray| dot(*ray, pole).clamp(-1.0, 1.0).asin());
    let (south, north) = range(latitudes);
    (west, east, south, north)
}

fn made(maker: Result<BRepBuilderAPIMakeFace, Failure>) -> Result<Shape, String> {
    let face = maker.and_then(|maker| maker.face());
    face.map(|face| face.into_shape())
        .map_err(|cause| format!("fit mesh face: {cause}"))
}

/// The start of a facet in `0..2 pi`, and the angle that it covers (less than half a turn).
fn angular_span(angles: &[f64]) -> Option<(f64, f64)> {
    let first = *angles.first()?;
    let turns = angles
        .iter()
        .map(|angle| (angle - first + PI).rem_euclid(TAU) - PI);
    let (low, high) = range(turns);
    Some(((first + low).rem_euclid(TAU), high - low))
}

/// One interval that covers all spans: a full turn, or the turn without its widest gap.
fn covered_turn(mut spans: Vec<(f64, f64)>) -> (f64, f64) {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some(&(first, _)) = spans.first() else {
        return (0.0, TAU);
    };
    let mut reach = first;
    let mut widest = (0.0, first);
    for (start, width) in spans.iter().copied().chain([(first + TAU, 0.0)]) {
        if start - reach > widest.0 {
            widest = (start - reach, start);
        }
        reach = reach.max(start + width);
    }
    let (gap, start) = widest;
    match gap <= DIRECTION_TOL {
        true => (0.0, TAU),
        false => (start, start + TAU - gap),
    }
}
