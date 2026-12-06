// SPDX-License-Identifier: GPL-2.0-only
//! Multi-instance world-space HLR projection and affine shape transforms for assemblies.

use super::{
    discretize::curve_parameters,
    projection::{DrawingProjectionFrame, projection_axis},
};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorCurve,
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::{adaptor3d::Adaptor3dCurve, top_abs::ShapeEnum};
use martensite_tkhlr::{
    hlr_algo::Projector,
    hlr_brep::{Algo, HLRToShape, TypeOfResultingEdge},
};
use martensite_tkmath::gp::{GeneralTransform3, Transform3};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIGTransform, BRepBuilderAPIMakeShape, BRepBuilderAPITransform,
};

const EDGE_KINDS: [TypeOfResultingEdge; 4] = [
    TypeOfResultingEdge::Sharp,
    TypeOfResultingEdge::Rg1Line,
    TypeOfResultingEdge::RgNLine,
    TypeOfResultingEdge::OutLine,
];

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

/// Project all world-space shapes together through one shared HLR engine for inter-body occlusion.
pub(crate) fn sample_hlr_shapes(
    shapes: &[Shape],
    frame: DrawingProjectionFrame,
    deflection: f64,
) -> Result<[Vec<Vec<[f64; 2]>>; 2], String> {
    if shapes.is_empty() {
        return Err("drawing bodies 0: expected at least one world-space body".into());
    }
    let (algo, projector) = run_shared_hlr(shapes, frame)?;
    let output = HLRToShape::new(&algo);
    let visible = sample_visibility(&output, &projector, true, deflection)?;
    if visible.is_empty() {
        return Err("drawing projection: expected at least one visible curve".into());
    }
    let hidden = sample_visibility(&output, &projector, false, deflection)?;
    Ok([visible, hidden])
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

fn sample_visibility(
    output: &HLRToShape,
    projector: &Projector,
    visible: bool,
    deflection: f64,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let mut polylines = Vec::new();
    for kind in EDGE_KINDS {
        let compound = output
            .compound_of_edges(kind, visible, true)
            .map_err(|cause| cause.to_string())?;
        collect_compound_polylines(&compound, projector, deflection, &mut polylines)?;
    }
    Ok(polylines)
}

fn collect_compound_polylines(
    compound: &Shape,
    proj: &Projector,
    defl: f64,
    out: &mut Vec<Vec<[f64; 2]>>,
) -> Result<(), String> {
    if compound.is_null() {
        return Ok(());
    }
    let mut ex =
        Explorer::new(compound, ShapeEnum::Edge, ShapeEnum::Shape).map_err(|c| c.to_string())?;
    while ex.more() {
        out.push(sample_edge_polyline(ex.current(), proj, defl)?);
        ex.next().map_err(|c| c.to_string())?;
    }
    Ok(())
}

fn sample_edge_polyline(
    shape: &Shape,
    projector: &Projector,
    deflection: f64,
) -> Result<Vec<[f64; 2]>, String> {
    crate::kernel::checked_shape::require_geometry(shape, "projected drawing edge")
        .map_err(|cause| cause.to_string())?;
    let edge = topods::edge(shape).map_err(|cause| cause.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
    let range = [
        curve.first_parameter().map_err(|cause| cause.to_string())?,
        curve.last_parameter().map_err(|cause| cause.to_string())?,
    ];
    let params = curve_parameters(shape, range, deflection)?;
    params
        .into_iter()
        .map(|t| eval_projected_point(&curve, projector, t))
        .collect()
}

fn eval_projected_point(
    curve: &BRepAdaptorCurve,
    projector: &Projector,
    parameter: f64,
) -> Result<[f64; 2], String> {
    let mut pt = curve.value(parameter).map_err(|cause| cause.to_string())?;
    pt.transform(projector.full_transformation());
    let xy = [pt.x(), pt.y()];
    xy.iter()
        .all(|v| v.is_finite())
        .then_some(xy)
        .ok_or_else(|| format!("projected point {xy:?}: expected finite coordinates"))
}
