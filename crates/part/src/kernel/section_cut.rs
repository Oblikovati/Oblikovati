// SPDX-License-Identifier: GPL-2.0-only
//! The material behind a section plane, and the edges of the faces that the plane makes.

use super::{
    body_queries::collect_unique_shapes,
    overlap::{bounds, have_separate_bounds},
    prism::DrawingProjectionFrame,
};
use crate::tolerances::PLANARITY_SEW_TOL;
use martensite_tkbo::brep_algo_api::BRepAlgoAPICommon;
use martensite_tkbrep::{brep_adaptor::BRepAdaptorSurface, topods, topods::Shape};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::ShapeEnum};
use martensite_tkmath::{
    geom_abs::SurfaceType,
    gp::{Axis2, Direction3, Point3},
};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;

/// What stays of placed bodies when all material in front of a plane is removed.
pub(crate) struct SectionCut {
    pub remaining: Vec<Shape>,
    /// The edges of the cut faces, body by body: an edge between two bodies is there two times.
    pub cut_edges: Vec<Shape>,
}

/// Keep the material from `plane.origin` away from the viewer (`plane.normal`), to `depth`.
pub(crate) fn cut_in_front_of(
    shapes: &[Shape],
    plane: DrawingProjectionFrame,
    depth: Option<f64>,
) -> Result<SectionCut, String> {
    let slab = slab_behind(shapes, plane, depth)?;
    let mut cut = SectionCut {
        remaining: Vec::new(),
        cut_edges: Vec::new(),
    };
    for shape in shapes {
        if have_separate_bounds(shape, &slab)? {
            continue;
        }
        let common = BRepAlgoAPICommon::from_shapes(shape, &slab)
            .map_err(|cause| format!("section cut: {cause}"))?;
        let kept = common.shape().to_shape();
        if collect_unique_shapes(&kept, ShapeEnum::Face, ShapeEnum::Shape)?.is_empty() {
            continue;
        }
        cut.cut_edges.extend(edges_on_plane(&kept, plane)?);
        cut.remaining.push(kept);
    }
    if cut.remaining.is_empty() {
        return Err(format!(
            "section plane at {:?} along {:?}: expected a plane with material behind it",
            plane.origin, plane.normal
        ));
    }
    Ok(cut)
}

/// A box that starts at the plane and is larger than the bodies in all other directions.
fn slab_behind(
    shapes: &[Shape],
    plane: DrawingProjectionFrame,
    depth: Option<f64>,
) -> Result<Shape, String> {
    let (center, reach) = center_and_reach(shapes)?;
    let away = plane.normal.map(|value| -value);
    let axes = axes_at(plane.origin, away, plane.x_direction)?;
    let (x, y) = (axes.x_direction(), axes.y_direction());
    let (x, y) = ([x.x(), x.y(), x.z()], [y.x(), y.y(), y.z()]);
    let offset = std::array::from_fn(|k| center[k] - plane.origin[k]);
    let corner = std::array::from_fn(|k| {
        plane.origin[k] + (dot(offset, x) - reach) * x[k] + (dot(offset, y) - reach) * y[k]
    });
    let thickness = depth.unwrap_or(dot(offset, away).abs() + reach);
    let axes = axes_at(corner, away, plane.x_direction)?;
    BRepPrimAPIMakeBox::with_axes(axes, 2.0 * reach, 2.0 * reach, thickness)
        .solid()
        .map(|solid| solid.as_ref().clone())
        .map_err(|cause| format!("section slab of {thickness} cm: {cause}"))
}

fn center_and_reach(shapes: &[Shape]) -> Result<([f64; 3], f64), String> {
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for shape in shapes {
        let found = bounds(shape)?.get().map_err(|cause| cause.to_string())?;
        for axis in 0..3 {
            low[axis] = low[axis].min(found[axis]);
            high[axis] = high[axis].max(found[axis + 3]);
        }
    }
    let size: [f64; 3] = std::array::from_fn(|axis| high[axis] - low[axis]);
    let diagonal = dot(size, size).sqrt();
    if !diagonal.is_finite() {
        return Err("section bodies 0: expected at least one body with an extent".into());
    }
    let center = std::array::from_fn(|axis| 0.5 * (low[axis] + high[axis]));
    // A full diagonal from the centre is two times the need, thus no side of the slab touches.
    Ok((center, diagonal))
}

fn axes_at(origin: [f64; 3], z: [f64; 3], x: [f64; 3]) -> Result<Axis2, String> {
    let direction = |v: [f64; 3]| {
        Direction3::new(v[0], v[1], v[2])
            .map_err(|cause| format!("section axis {v:?}: expected a nonzero direction: {cause}"))
    };
    let at = Point3::new(origin[0], origin[1], origin[2]);
    Axis2::with_x_direction(at, direction(z)?, direction(x)?)
        .map_err(|cause| format!("section axes {z:?} and {x:?}: {cause}"))
}

fn edges_on_plane(kept: &Shape, plane: DrawingProjectionFrame) -> Result<Vec<Shape>, String> {
    let mut edges = Vec::new();
    for face in collect_unique_shapes(kept, ShapeEnum::Face, ShapeEnum::Shape)? {
        if is_on_plane(&face, plane)? {
            edges.extend(collect_unique_shapes(
                &face,
                ShapeEnum::Edge,
                ShapeEnum::Shape,
            )?);
        }
    }
    Ok(edges)
}

fn is_on_plane(face: &Shape, plane: DrawingProjectionFrame) -> Result<bool, String> {
    let view = topods::face(face).map_err(|cause| cause.to_string())?;
    let surface = BRepAdaptorSurface::with_face(&view, true).map_err(|cause| cause.to_string())?;
    let kind = surface.get_type().map_err(|cause| cause.to_string())?;
    if kind != SurfaceType::Plane {
        return Ok(false);
    }
    let found = surface.plane().map_err(|cause| cause.to_string())?;
    let (at, normal) = (found.location(), found.axis().direction());
    let normal = [normal.x(), normal.y(), normal.z()];
    let offset = [at.x(), at.y(), at.z()];
    let height = dot(
        std::array::from_fn(|k| offset[k] - plane.origin[k]),
        plane.normal,
    );
    let across = cross(normal, plane.normal);
    Ok(height.abs() <= PLANARITY_SEW_TOL && dot(across, across).sqrt() <= PLANARITY_SEW_TOL)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
