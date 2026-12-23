// SPDX-License-Identifier: GPL-2.0-only
//! End a rib at the body: keep only the part of its tool that fills the space before the body.
//!
//! The tool goes through the full body. The body cuts it into pieces, and the piece at the profile
//! is the rib. A piece that arrives at the end of the tool has no body behind it (#4308).
use super::body_queries::collect_unique_shapes;
use crate::feature::sketch_rib::ResolvedSketchRib;
use crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
use martensite_tkbo::brep_algo_api::BRepAlgoAPICut;
use martensite_tkbrep::{
    brep::BRepTool,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPIMakeVertex},
    brep_extrema::BRepExtremaDistShapeShape,
};

/// The straight sweep that makes the tool of a rib.
pub(super) struct RibSweep {
    /// A point of the profile, where the sweep starts.
    pub(super) start: [f64; 3],
    pub(super) direction: [f64; 3],
    pub(super) depth: f64,
}

/// The piece of `tool` between the profile and `body`.
pub(super) fn fill_to_body(tool: &Shape, body: &Shape, sweep: &RibSweep) -> Result<Shape, String> {
    let cut = BRepAlgoAPICut::from_shapes(tool, body)
        .map_err(|cause| format!("rib to the next face: {cause}"))?;
    let pieces =
        collect_unique_shapes(&cut.shape().to_shape(), ShapeEnum::Solid, ShapeEnum::Shape)?;
    for piece in pieces {
        let gap = point_distance_to_shape(sweep.start, &piece)?;
        if gap <= GEOMETRIC_COINCIDENCE_TOL {
            require_closed_end(&piece, sweep)?;
            return Ok(piece);
        }
    }
    Err("rib to the next face: expected free space between the profile and the body".into())
}

fn require_closed_end(piece: &Shape, sweep: &RibSweep) -> Result<(), String> {
    for vertex in collect_unique_shapes(piece, ShapeEnum::Vertex, ShapeEnum::Shape)? {
        let vertex = topods::vertex(&vertex).map_err(|cause| cause.to_string())?;
        let point = BRepTool::pnt(&vertex).map_err(|cause| cause.to_string())?;
        let point = [point.x(), point.y(), point.z()];
        let from_start = [0, 1, 2].map(|axis| point[axis] - sweep.start[axis]);
        let distance = crate::vec3::dot(from_start, sweep.direction);
        if distance >= sweep.depth - GEOMETRIC_COINCIDENCE_TOL {
            return Err(format!(
                "rib to the next face: expected the body behind the full profile, got none behind {point:?}"
            ));
        }
    }
    Ok(())
}

/// The end of the tool must be free of the body, so that an open end can be seen.
pub(super) fn past_the_body(bounds_depth: f64, input: &ResolvedSketchRib<'_>) -> f64 {
    bounds_depth + input.thickness
}

pub(super) fn point_distance_to_shape(point: [f64; 3], shape: &Shape) -> Result<f64, String> {
    let mut vertex = BRepBuilderAPIMakeVertex::new(Point3::new(point[0], point[1], point[2]))
        .map_err(|cause| format!("rib probe vertex: {cause}"))?;
    let vertex_shape = vertex
        .shape()
        .map_err(|cause| format!("rib probe vertex shape: {cause}"))?;
    let extrema = BRepExtremaDistShapeShape::with_shapes(vertex_shape, shape, Default::default())
        .map_err(|cause| format!("rib clearance probe: {cause}"))?;
    if !extrema.is_done() {
        return Err("rib clearance probe did not converge".into());
    }
    extrema
        .value()
        .map_err(|cause| format!("rib clearance probe distance: {cause}"))
}
