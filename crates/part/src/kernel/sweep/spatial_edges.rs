// SPDX-License-Identifier: GPL-2.0-only
//! Build a connected 3D Martensite spine wire from any non-construction `SpatialSketch` curve chain (#4190).
use super::{Entity, EvaluationFailure, Kind, Phase, path::NativePath, sweep_failure};
use crate::{
    feature::sketch_prism::SketchDirectedCurve, sketch::SketchEntityId,
    spatial_sketch::SpatialSketch,
};
use martensite_tkbrep::topods::Edge;
use martensite_tkernel::{
    ncollection::{Array1, HArray1},
    standard::Handle,
};
use martensite_tkg3d::geom::GeomCurve;
use martensite_tkgeomalgo::geom_api::Interpolate;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Point3};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeShape, BRepBuilderAPIMakeWire,
};

/// Build a validated single- or multi-segment 3D spine wire from `SpatialSketch` entities.
/// Example: `build_spatial_spine(spatial, input.traversal)?`.
pub(in crate::kernel) fn build_spatial_spine(
    spatial: &SpatialSketch,
    traversal: &[SketchDirectedCurve],
) -> Result<NativePath, EvaluationFailure> {
    if traversal.is_empty() {
        let msg = "spatial sweep: expected a nonempty 3D path traversal".into();
        return Err(Phase::Input.refused(Kind::InvalidInput, Entity::Body, msg));
    }
    let mut maker = BRepBuilderAPIMakeWire::new();
    let mut edges = Vec::with_capacity(traversal.len());
    for member in traversal {
        let edge = build_spatial_edge(spatial, *member)?;
        edges.push((
            member.curve,
            add_spatial_edge(&mut maker, member.curve, &edge)?,
        ));
    }
    let wire = finish_spine_wire(&maker)?;
    Ok(NativePath { wire, edges })
}

fn finish_spine_wire(
    maker: &BRepBuilderAPIMakeWire,
) -> Result<martensite_tkbrep::topods::Wire, EvaluationFailure> {
    maker.wire().map_err(|cause| {
        Phase::Sweep.native(
            Entity::Body,
            "spatial sweep spine: expected a connected 3D wire".into(),
            cause,
        )
    })
}

fn add_spatial_edge(
    maker: &mut BRepBuilderAPIMakeWire,
    id: SketchEntityId,
    edge: &Edge,
) -> Result<Edge, EvaluationFailure> {
    maker
        .add_edge(edge)
        .map_err(|cause| sweep_failure("expected connected 3D spine edge", cause))?;
    if !maker.is_done() {
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::SketchEntity(id.0),
            format!(
                "spatial sweep curve {id:?}, wire status {:?}: expected connected 3D path segments",
                maker.error()
            ),
        ));
    }
    Ok(maker.edge().clone())
}

fn build_spatial_edge(
    spatial: &SpatialSketch,
    member: SketchDirectedCurve,
) -> Result<Edge, EvaluationFailure> {
    if let Some(edge) = try_analytic_edge(spatial, member)? {
        return Ok(edge);
    }
    let raw = sample_freeform_curve(spatial, member.curve)?;
    build_interpolated_edge(member.curve, raw, member.reversed)
}

fn try_analytic_edge(
    spatial: &SpatialSketch,
    member: SketchDirectedCurve,
) -> Result<Option<Edge>, EvaluationFailure> {
    if let Some(line) = spatial.line(member.curve) {
        let (a, b) = spatial
            .line_endpoints(line)
            .ok_or_else(|| invalid_curve(member.curve, "spatial line endpoints missing"))?;
        return build_line_edge(member.curve, a, b, member.reversed).map(Some);
    }
    if let Some(arc_idx) = spatial.arcs().iter().position(|arc| arc.id == member.curve) {
        return build_arc_edge(spatial, arc_idx, member.reversed).map(Some);
    }
    try_intersection_edge(spatial, member)
}

fn try_intersection_edge(
    spatial: &SpatialSketch,
    member: SketchDirectedCurve,
) -> Result<Option<Edge>, EvaluationFailure> {
    let Some(inter) = spatial
        .intersection_curves()
        .iter()
        .find(|c| c.id == member.curve && c.path.is_empty())
    else {
        return Ok(None);
    };
    let a = require_point(spatial, inter.endpoints[0], member.curve)?;
    let b = require_point(spatial, inter.endpoints[1], member.curve)?;
    build_line_edge(member.curve, a, b, member.reversed).map(Some)
}

fn build_line_edge(
    id: SketchEntityId,
    start: [f64; 3],
    end: [f64; 3],
    reversed: bool,
) -> Result<Edge, EvaluationFailure> {
    let (a, b) = if reversed { (end, start) } else { (start, end) };
    BRepBuilderAPIMakeEdge::from_points(
        Point3::new(a[0], a[1], a[2]),
        Point3::new(b[0], b[1], b[2]),
    )
    .and_then(|maker| maker.edge())
    .map_err(|cause| {
        Phase::Sweep.native(
            Entity::SketchEntity(id.0),
            format!("spatial sweep line {id:?}: expected distinct 3D endpoints"),
            cause,
        )
    })
}

fn build_arc_edge(
    spatial: &SpatialSketch,
    arc_idx: usize,
    reversed: bool,
) -> Result<Edge, EvaluationFailure> {
    let arc = &spatial.arcs()[arc_idx];
    let center = require_point(spatial, arc.center, arc.id)?;
    let start = require_point(spatial, arc.start, arc.id)?;
    let frame = arc_coordinate_frame(center, start, arc.normal)?;
    let circ = Circle3::new(frame, arc.radius)
        .map_err(|cause| sweep_failure("expected valid 3D arc circle", cause))?;
    let mut edge = BRepBuilderAPIMakeEdge::from_circ_params(circ, 0.0, arc.sweep_radians)
        .and_then(|maker| maker.edge())
        .map_err(|cause| sweep_failure("expected trimmed 3D arc edge", cause))?;
    if reversed {
        edge.reverse();
    }
    Ok(edge)
}

fn arc_coordinate_frame(
    center: [f64; 3],
    start: [f64; 3],
    normal: [f64; 3],
) -> Result<Axis2, EvaluationFailure> {
    let u = [
        start[0] - center[0],
        start[1] - center[1],
        start[2] - center[2],
    ];
    let n_dir = Direction3::new(normal[0], normal[1], normal[2])
        .map_err(|cause| sweep_failure("expected valid 3D arc plane normal", cause))?;
    let x_dir = Direction3::new(u[0], u[1], u[2])
        .map_err(|cause| sweep_failure("expected valid 3D arc start direction", cause))?;
    Axis2::with_x_direction(Point3::new(center[0], center[1], center[2]), n_dir, x_dir)
        .map_err(|cause| sweep_failure("expected valid 3D arc coordinate frame", cause))
}

fn sample_freeform_curve(
    spatial: &SpatialSketch,
    id: SketchEntityId,
) -> Result<Vec<[f64; 3]>, EvaluationFailure> {
    if let Some(helix) = spatial.helix(id) {
        return helix
            .sample_points(24)
            .map_err(|c| invalid_curve(id, &format!("helix: {c}")));
    }
    if spatial.spline(id).is_some() {
        return sample_spline(spatial, id);
    }
    if let Some(eq) = spatial.equation_curves().iter().find(|c| c.id == id) {
        return eq
            .sample_points(32)
            .map_err(|c| invalid_curve(id, &format!("eq: {c}")));
    }
    sample_derived_curve(spatial, id)
}

fn sample_spline(
    spatial: &SpatialSketch,
    id: SketchEntityId,
) -> Result<Vec<[f64; 3]>, EvaluationFailure> {
    let spline = spatial
        .spline(id)
        .ok_or_else(|| invalid_curve(id, "3D spline missing"))?;
    let pts = spatial
        .spline_control_positions(spline)
        .ok_or_else(|| invalid_curve(id, "3D spline control vertices missing"))?;
    Ok(spline.sample_points(&pts, 24))
}

fn sample_derived_curve(
    spatial: &SpatialSketch,
    id: SketchEntityId,
) -> Result<Vec<[f64; 3]>, EvaluationFailure> {
    if let Some(pts) = derived_curve_samples(spatial, id)? {
        return require_min_samples(id, pts);
    }
    let msg = format!("unsupported curve {:?}", spatial.id());
    Err(invalid_curve(id, &msg))
}

fn derived_curve_samples(
    spatial: &SpatialSketch,
    id: SketchEntityId,
) -> Result<Option<Vec<[f64; 3]>>, EvaluationFailure> {
    if let Some(inc) = spatial.included_curve(id) {
        return spatial
            .included_curve_samples(inc)
            .map(Some)
            .ok_or_else(|| invalid_curve(id, "missing"));
    }
    if let Some(pts) = projected_or_crossing_samples(spatial, id) {
        return Ok(Some(pts));
    }
    curve_on_face_samples_opt(spatial, id)
}

fn curve_on_face_samples_opt(
    spatial: &SpatialSketch,
    id: SketchEntityId,
) -> Result<Option<Vec<[f64; 3]>>, EvaluationFailure> {
    let Some(on_face) = spatial.curve_on_face(id) else {
        return Ok(None);
    };
    let msg = "curve on face: expected all fit points in the sketch";
    spatial
        .curve_on_face_samples(on_face)
        .map(Some)
        .ok_or_else(|| invalid_curve(id, msg))
}

fn projected_or_crossing_samples(
    spatial: &SpatialSketch,
    id: SketchEntityId,
) -> Option<Vec<[f64; 3]>> {
    if let Some(proj) = spatial.projected_curves().iter().find(|c| c.id == id) {
        return Some(proj.projected_points.clone());
    }
    spatial
        .intersection_curves()
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.path.clone())
}

fn require_min_samples(
    id: SketchEntityId,
    pts: Vec<[f64; 3]>,
) -> Result<Vec<[f64; 3]>, EvaluationFailure> {
    if pts.len() < 2 {
        return Err(invalid_curve(
            id,
            "spatial sweep curve: expected at least 2 sample points",
        ));
    }
    Ok(pts)
}

fn require_point(
    spatial: &SpatialSketch,
    point_id: SketchEntityId,
    curve_id: SketchEntityId,
) -> Result<[f64; 3], EvaluationFailure> {
    spatial
        .point(point_id)
        .map(|pt| pt.position)
        .ok_or_else(|| {
            invalid_curve(
                curve_id,
                &format!("spatial curve {curve_id:?}: missing point {point_id:?}"),
            )
        })
}

fn invalid_curve(id: SketchEntityId, message: &str) -> EvaluationFailure {
    Phase::Input.refused(
        Kind::InvalidInput,
        Entity::SketchEntity(id.0),
        message.into(),
    )
}

fn build_interpolated_edge(
    id: SketchEntityId,
    mut raw: Vec<[f64; 3]>,
    reversed: bool,
) -> Result<Edge, EvaluationFailure> {
    if reversed {
        raw.reverse();
    }
    let arr = build_point_array(id, raw)?;
    let curve = interpolate_spatial_curve(arr)?;
    BRepBuilderAPIMakeEdge::from_curve(&curve)
        .and_then(|maker| maker.edge())
        .map_err(|cause| sweep_failure("expected spatial spine edge", cause))
}

fn build_point_array(
    id: SketchEntityId,
    raw: Vec<[f64; 3]>,
) -> Result<Array1<'static, Point3>, EvaluationFailure> {
    let count = i32::try_from(raw.len())
        .map_err(|_| invalid_curve(id, "spatial sweep spine sample overflow"))?;
    let mut arr = Array1::with_bounds(1, count)
        .map_err(|cause| invalid_curve(id, &format!("spatial sweep spine array: {cause:?}")))?;
    for (index, [x, y, z]) in raw.into_iter().enumerate() {
        arr[(index + 1) as i32] = Point3::new(x, y, z);
    }
    Ok(arr)
}

fn interpolate_spatial_curve(
    arr: Array1<'static, Point3>,
) -> Result<Handle<dyn GeomCurve>, EvaluationFailure> {
    let mut interp = Interpolate::new(
        &Handle::new(HArray1::from_owned(arr)),
        false,
        crate::tolerances::CONFUSION_TOL,
    )
    .map_err(|cause| sweep_failure("expected spatial spine interpolator", cause))?;
    interp
        .perform()
        .map_err(|cause| sweep_failure("expected spatial spine interpolation", cause))?;
    Ok(interp
        .curve()
        .map_err(|cause| sweep_failure("expected interpolated spatial curve", cause))?
        .clone()
        .upcast())
}
