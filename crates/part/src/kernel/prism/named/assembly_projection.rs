// SPDX-License-Identifier: GPL-2.0-only
//! Multi-instance world-space HLR projection and affine shape transforms for assemblies.

use super::projection::{DrawingProjectionFrame, projection_axis};
use crate::kernel::edge_projection::project_edge;
use martensite_tkbrep::{topexp::Explorer, topods::Shape};
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkhlr::{
    hlr_algo::Projector,
    hlr_brep::{Algo, HLRToShape, TypeOfResultingEdge},
};
use martensite_tkmath::gp::{GeneralTransform3, Point3, Transform3};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIGTransform, BRepBuilderAPIMakeShape, BRepBuilderAPITransform,
};
use oblikovati_foundation::PlanarCurve;

/// The edges that a drawing shows. `RgNLine` is not one of them: it is the seam of a closed surface
/// or a border in one smooth surface, and the model has no edge there that a viewer can see.
const EDGE_KINDS: [TypeOfResultingEdge; 2] =
    [TypeOfResultingEdge::Sharp, TypeOfResultingEdge::OutLine];
/// The edges between two faces that are tangent; the user decides if a view shows them.
const TANGENT_EDGES: TypeOfResultingEdge = TypeOfResultingEdge::Rg1Line;

/// Transform a live B-Rep shape by a 4x4 row-major affine matrix (rigid, scaled, or mirrored).
pub(crate) fn transform_shape_mat4(shape: &Shape, m: &[f64; 16]) -> Result<Shape, String> {
    if m.iter().any(|v| !v.is_finite()) {
        return Err("assembly transform: expected 16 finite matrix entries".into());
    }
    if let Ok(trsf) = try_rigid_trsf(m) {
        return apply_rigid_trsf(shape, trsf);
    }
    apply_general_trsf(shape, m)
}

fn try_rigid_trsf(m: &[f64; 16]) -> Result<Transform3, String> {
    let mut trsf = Transform3::default();
    trsf.set_values([
        [m[0], m[1], m[2], m[3]],
        [m[4], m[5], m[6], m[7]],
        [m[8], m[9], m[10], m[11]],
    ])
    .map_err(|cause| cause.to_string())?;
    Ok(trsf)
}

fn apply_rigid_trsf(shape: &Shape, trsf: Transform3) -> Result<Shape, String> {
    let mut op = BRepBuilderAPITransform::with_shape(shape, trsf, true, false)
        .map_err(|cause| format!("assembly rigid transform: {cause}"))?;
    let out = op
        .shape()
        .map_err(|cause| format!("assembly rigid transform result: {cause}"))?;
    Ok(out.clone())
}

fn apply_general_trsf(shape: &Shape, m: &[f64; 16]) -> Result<Shape, String> {
    let mut gtrsf = GeneralTransform3::default();
    for row in 1..=3 {
        for col in 1..=4 {
            let val = m[(row - 1) * 4 + (col - 1)];
            gtrsf
                .set_value(row as i32, col as i32, val)
                .map_err(|cause| format!("assembly affine matrix: {cause}"))?;
        }
    }
    let mut op = BRepBuilderAPIGTransform::with_shape(shape, gtrsf, true)
        .map_err(|cause| format!("assembly affine transform: {cause}"))?;
    let out = op
        .shape()
        .map_err(|cause| format!("assembly affine transform result: {cause}"))?;
    Ok(out.clone())
}

/// Visible curves, then hidden curves, on the plane of a view in model units.
pub(crate) type HlrCurves = [Vec<PlanarCurve>; 2];

/// Project all world-space shapes together through one shared HLR engine for inter-body occlusion.
pub(crate) fn hlr_curves(
    shapes: &[Shape],
    frame: DrawingProjectionFrame,
    tangent_edges: bool,
    deflection: f64,
) -> Result<HlrCurves, String> {
    if shapes.is_empty() {
        return Err("drawing bodies 0: expected at least one world-space body".into());
    }
    let (algo, projector) = run_shared_hlr(shapes, frame)?;
    let output = HLRToShape::new(&algo);
    let kinds = hlr_edge_kinds(tangent_edges);
    let visible = curves_with_visibility(&output, &projector, (&kinds, true), deflection)?;
    if visible.is_empty() {
        return Err("drawing projection: expected at least one visible curve".into());
    }
    let hidden = curves_with_visibility(&output, &projector, (&kinds, false), deflection)?;
    Ok([visible, hidden])
}

fn hlr_edge_kinds(tangent_edges: bool) -> Vec<TypeOfResultingEdge> {
    EDGE_KINDS
        .into_iter()
        .chain(tangent_edges.then_some(TANGENT_EDGES))
        .collect()
}

fn run_shared_hlr(
    shapes: &[Shape],
    frame: DrawingProjectionFrame,
) -> Result<(Handle<Algo>, Projector), String> {
    let axis = projection_axis(frame)?;
    let algo = Handle::new(Algo::new().map_err(|cause| cause.to_string())?);
    let engine = algo
        .get()
        .ok_or("drawing projection: expected a live HLR engine")?;
    for shape in shapes {
        engine.add(shape, 0);
    }
    let projector = Projector::with_frame(axis).map_err(|cause| cause.to_string())?;
    engine.set_projector(&projector);
    engine.update().map_err(|c| format!("HLR update: {c}"))?;
    engine.hide().map_err(|c| format!("HLR hide: {c}"))?;
    Ok((algo, projector))
}

fn curves_with_visibility(
    output: &HLRToShape,
    projector: &Projector,
    (kinds, visible): (&[TypeOfResultingEdge], bool),
    deflection: f64,
) -> Result<Vec<PlanarCurve>, String> {
    let mut curves = Vec::new();
    for &kind in kinds {
        let compound = output
            .compound_of_edges(kind, visible, true)
            .map_err(|c| c.to_string())?;
        if !compound.is_null() {
            append_projected_edges(&compound, projector, deflection, &mut curves)?;
        }
    }
    Ok(curves)
}

fn append_projected_edges(
    compound: &Shape,
    projector: &Projector,
    deflection: f64,
    curves: &mut Vec<PlanarCurve>,
) -> Result<(), String> {
    let map = |point| view_point(projector, point);
    let edges =
        Explorer::new(compound, ShapeEnum::Edge, ShapeEnum::Shape).map_err(|c| c.to_string())?;
    for edge in edges {
        crate::kernel::checked_shape::require_geometry(&edge, "projected drawing edge")
            .map_err(|c| c.to_string())?;
        curves.push(project_edge(&edge, &map, deflection)?);
    }
    Ok(())
}

fn view_point(projector: &Projector, [x, y, z]: [f64; 3]) -> Result<[f64; 2], String> {
    let mut point = Point3::new(x, y, z);
    // Parallel HLR removes translation for visibility; drawing coordinates retain the full frame.
    point.transform(projector.full_transformation());
    let xy = [point.x(), point.y()];
    xy.iter()
        .all(|v| v.is_finite())
        .then_some(xy)
        .ok_or_else(|| format!("projected point {xy:?}: expected finite coordinates"))
}
