// SPDX-License-Identifier: GPL-2.0-only
use super::{DocumentSketchId, regions::resolved_regions};
use crate::kernel::PrismResolutionPolicy;
use crate::sketch::SketchPlane;
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorCurve,
    brep_tools::{WireExplorer, outer_wire},
    topexp,
    topods::{self, Shape},
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dCurve,
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkmath::geom_abs::{CurveType, JoinType};
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIMakeOffset;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

/// Offset the certified outer boundary and author a polyline witness for each result wire.
/// Example: `offset_sketch_profile(snapshot, id, policy, 0, 0.1, 8)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn offset_sketch_profile<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
    sketch: DocumentSketchId,
    policy: PrismResolutionPolicy,
    profile_index: usize,
    distance: f64,
    arc_segments: u32,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    if !distance.is_finite() || arc_segments == 0 {
        return Err(format!(
            "profile offset {distance} with {arc_segments} spans: expected a finite distance and positive span count"
        ));
    }
    let (source, plane) = resolve_profile_outer_wire(snapshot, sketch, policy, profile_index)?;
    offset_wire_polylines(&source, plane, profile_index, distance, arc_segments)
}

fn resolve_profile_outer_wire<S: crate::eval_source::PartEvalSource + ?Sized>(
    snapshot: &S,
    sketch: DocumentSketchId,
    policy: PrismResolutionPolicy,
    profile_index: usize,
) -> Result<(topods::Wire, SketchPlane), String> {
    let snapshot = snapshot.to_part_eval_snapshot();
    let resolved = snapshot
        .require_converged_resolved_sketch(sketch)
        .map_err(|cause| cause.to_string())?;
    let plane = resolved.plane;
    let regions = resolved_regions(resolved, policy).map_err(|cause| cause.to_string())?;
    let region = regions
        .as_ref()
        .and_then(|regions| regions.regions().get(profile_index))
        .ok_or_else(|| format!("profile {profile_index}: expected a closed sketch region"))?;
    let source = outer_wire(region.face()).map_err(|cause| cause.to_string())?;
    Ok((source, plane))
}

fn offset_wire_polylines(
    source: &topods::Wire,
    plane: SketchPlane,
    profile_index: usize,
    distance: f64,
    arc_segments: u32,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    if distance == 0. {
        return polylines(source.as_ref(), plane, arc_segments);
    }
    let mut offset = build_offset_wire(source, profile_index, distance)?;
    let shape = offset.shape().map_err(|cause| cause.to_string())?;
    polylines(shape, plane, arc_segments)
}

fn build_offset_wire(
    source: &topods::Wire,
    profile_index: usize,
    distance: f64,
) -> Result<BRepOffsetAPIMakeOffset, String> {
    let mut offset = BRepOffsetAPIMakeOffset::from_wire(source, JoinType::Arc, false);
    offset
        .perform(distance, 0.)
        .map_err(|cause| cause.to_string())?;
    if !offset.is_done() {
        return Err(format!(
            "profile {profile_index} offset {distance}: expected a completed closed contour"
        ));
    }
    Ok(offset)
}

fn polylines(
    shape: &Shape,
    plane: SketchPlane,
    arc_segments: u32,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let mut explorer = topexp::Explorer::new(shape, ShapeEnum::Wire, ShapeEnum::Shape)
        .map_err(|c| c.to_string())?;
    let mut loops = Vec::new();
    while explorer.more() {
        loops.push(sample_closed_wire(explorer.current(), plane, arc_segments)?);
        explorer.next().map_err(|c| c.to_string())?;
    }
    if loops.is_empty() {
        return Err("offset profile collapsed: expected at least one closed contour".into());
    }
    Ok(loops)
}

fn sample_closed_wire(
    shape: &Shape,
    plane: SketchPlane,
    arc_segments: u32,
) -> Result<Vec<[f64; 2]>, String> {
    let wire = topods::wire(shape).map_err(|c| c.to_string())?;
    if !BRepTool::is_closed(&wire).map_err(|c| c.to_string())? {
        return Err(
            "sketch profile offset produced an open wire: expected a closed contour".into(),
        );
    }
    let points = collect_wire_points(&wire, plane, arc_segments)?;
    if points.len() < 3 {
        let n = points.len();
        return Err(format!(
            "offset wire has {n} samples: expected a closed contour with at least three vertices"
        ));
    }
    Ok(points)
}

fn collect_wire_points(
    wire: &topods::Wire,
    plane: SketchPlane,
    arc_segments: u32,
) -> Result<Vec<[f64; 2]>, String> {
    let mut edges = WireExplorer::with_wire(wire).map_err(|c| c.to_string())?;
    let mut points = Vec::new();
    while edges.more() {
        sample_edge(&edges, plane, arc_segments, &mut points)?;
        edges.next().map_err(|c| c.to_string())?;
    }
    Ok(points)
}

fn sample_edge(
    explorer: &WireExplorer,
    plane: SketchPlane,
    arc_segments: u32,
    points: &mut Vec<[f64; 2]>,
) -> Result<(), String> {
    let edge = topods::edge(explorer.current()).map_err(|c| c.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|c| c.to_string())?;
    let spans = edge_sample_spans(&edge, &curve, arc_segments)?;
    let ends = edge_param_range(&edge, &curve)?;
    for i in 0..spans {
        let t = ends[0] + (ends[1] - ends[0]) * f64::from(i) / f64::from(spans);
        points.push(sample_curve_point(&curve, plane, t)?);
    }
    Ok(())
}

fn sample_curve_point(
    curve: &BRepAdaptorCurve,
    plane: SketchPlane,
    t: f64,
) -> Result<[f64; 2], String> {
    let pt = curve.value(t).map_err(|c| c.to_string())?;
    plane
        .to_sketch(*pt.coordinates())
        .map_err(|c| c.to_string())
}

fn edge_param_range(edge: &topods::Edge, curve: &BRepAdaptorCurve) -> Result<[f64; 2], String> {
    let mut ends = [
        curve.first_parameter().map_err(|c| c.to_string())?,
        curve.last_parameter().map_err(|c| c.to_string())?,
    ];
    if edge.orientation() == Orientation::Reversed {
        ends.reverse();
    }
    Ok(ends)
}

fn edge_sample_spans(
    edge: &martensite_tkbrep::topods::Edge,
    curve: &BRepAdaptorCurve,
    arc_segments: u32,
) -> Result<u32, String> {
    if curve.get_type().map_err(|c| c.to_string())? == CurveType::Line {
        Ok(1)
    } else if BRepTool::is_closed(edge).map_err(|c| c.to_string())? {
        Ok(arc_segments.max(3))
    } else {
        Ok(arc_segments)
    }
}
