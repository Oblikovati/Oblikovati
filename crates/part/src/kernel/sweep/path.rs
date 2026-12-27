// SPDX-License-Identifier: GPL-2.0-only
//! Lift the authored analytic curves into the path sketch's current frame.
use super::{Entity, EvaluationFailure, Kind, Phase};
use crate::kernel::sketch_prism::SketchDirectedCurve;
use crate::{
    history::ResolvedDocumentSketch,
    sketch::{OwnedSketchGeometry, Sketch2D, SketchEntityId, SketchPlane},
};
use martensite_tkbrep::{
    brep_tools::WireExplorer,
    topods::{Edge, Wire},
};
use martensite_tkernel::standard::{Failure, Handle};
use martensite_tkg2d::geom2d::{
    Geom2dBSplineCurve, Geom2dCircle, Geom2dCurve, Geom2dEllipse, Geom2dLine, Geom2dTrimmedCurve,
};
use martensite_tkgeomalgo::geom_api::to_3d;
use martensite_tkmath::gp::{
    Axis2d, Axis3, Direction2, Direction3, Ellipse2, Plane3, Point2, Point3,
};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeShape, BRepBuilderAPIMakeWire,
};
use oblikovati_sketch::SketchKernelService;

pub(in crate::kernel) struct NativePath {
    pub wire: Wire,
    pub edges: Vec<(SketchEntityId, Edge)>,
}

pub(in crate::kernel) fn build_path(
    source: ResolvedDocumentSketch<'_>,
    traversal: &[SketchDirectedCurve],
) -> Result<NativePath, EvaluationFailure> {
    let frame = native_frame(source.plane).map_err(|cause| {
        Phase::Placement.native(
            Entity::Body,
            "sweep path: expected a usable sketch frame".into(),
            cause,
        )
    })?;
    let (wire, edges) = build_path_wire(source.sketch.geometry(), traversal, &frame)?;
    verify_traversal(&wire, &edges)?;
    Ok(NativePath { wire, edges })
}

fn build_path_wire(
    sketch: &Sketch2D,
    traversal: &[SketchDirectedCurve],
    frame: &Plane3,
) -> Result<(Wire, Vec<(SketchEntityId, Edge)>), EvaluationFailure> {
    let mut maker = BRepBuilderAPIMakeWire::new();
    let mut edges = Vec::with_capacity(traversal.len());
    for member in traversal {
        let edge = path_edge(sketch, *member, frame)?;
        let joined = add_path_edge(&mut maker, member.curve, &edge)?;
        edges.push((member.curve, joined));
    }
    let wire = maker.wire().map_err(wire_failure)?;
    Ok((wire, edges))
}

fn wire_failure(cause: Failure) -> EvaluationFailure {
    Phase::Sweep.native(
        Entity::Body,
        "sweep path: expected a completed connected wire".into(),
        cause,
    )
}

fn add_path_edge(
    maker: &mut BRepBuilderAPIMakeWire,
    id: SketchEntityId,
    edge: &Edge,
) -> Result<Edge, EvaluationFailure> {
    maker.add_edge(edge).map_err(|c| path_failure(id, c))?;
    if !maker.is_done() {
        let status = maker.error();
        let msg = format!(
            "sweep path curve {id:?}, native wire status {status:?}: expected a connected path"
        );
        return Err(path_input(id, msg));
    }
    let joined = maker.edge();
    if joined.orientation() != edge.orientation() {
        let msg = "sweep path: joining reversed the authored direction".into();
        return Err(path_input(id, msg));
    }
    Ok(joined.clone())
}

fn verify_traversal(
    wire: &Wire,
    edges: &[(SketchEntityId, Edge)],
) -> Result<(), EvaluationFailure> {
    let mut explorer = WireExplorer::with_wire(wire).map_err(traversal_failure)?;
    for (id, edge) in edges {
        if !explorer.more() || !explorer.current().is_equal(edge) {
            return Err(path_input(
                *id,
                "sweep path: expected wire traversal in authored order and direction".into(),
            ));
        }
        explorer.next().map_err(traversal_failure)?;
    }
    if explorer.more() {
        let msg = "sweep path: found unaccounted wire edges".into();
        return Err(Phase::Sweep.refused(Kind::InvalidGeometry, Entity::Body, msg));
    }
    Ok(())
}

fn traversal_failure(cause: Failure) -> EvaluationFailure {
    Phase::Sweep.native(
        Entity::Body,
        "sweep path: expected complete wire traversal".into(),
        cause,
    )
}

fn path_edge(
    sketch: &Sketch2D,
    use_: SketchDirectedCurve,
    frame: &Plane3,
) -> Result<Edge, EvaluationFailure> {
    let id = use_.curve;
    let planar = build_2d_path_curve(sketch, id)?;
    let curve = to_3d(&planar, frame).map_err(|cause| path_failure(id, cause))?;
    let mut edge = BRepBuilderAPIMakeEdge::from_curve(&curve)
        .and_then(|maker| maker.edge())
        .map_err(|cause| path_failure(id, cause))?;
    if use_.reversed {
        edge.reverse();
    }
    Ok(edge)
}

fn build_2d_path_curve(
    sketch: &Sketch2D,
    id: SketchEntityId,
) -> Result<Handle<dyn Geom2dCurve>, EvaluationFailure> {
    let entity = sketch
        .read_index()
        .entity(id)
        .map_err(|c| path_input(id, c.to_string()))?;
    dispatch_2d_path_curve(sketch, id, entity)
}

fn dispatch_2d_path_curve(
    sketch: &Sketch2D,
    id: SketchEntityId,
    entity: OwnedSketchGeometry,
) -> Result<Handle<dyn Geom2dCurve>, EvaluationFailure> {
    match entity {
        OwnedSketchGeometry::Line(l) => build_line_2d(sketch, id, l.endpoints),
        OwnedSketchGeometry::Circle(c) => build_circle_2d(sketch, id, c.center, c.radius),
        OwnedSketchGeometry::Arc(a) => {
            build_arc_2d(sketch, id, (a.center, a.start, a.end), a.counter_clockwise)
        }
        OwnedSketchGeometry::Ellipse(e) => {
            build_ellipse_2d(sketch, id, e.center(), e.major_axis(), e.radii())
        }
        OwnedSketchGeometry::Spline(_) => build_spline_2d(sketch, id),
        _ => Err(unsupported_curve(id)),
    }
}

fn unsupported_curve(id: SketchEntityId) -> EvaluationFailure {
    path_input(
        id,
        format!("sweep path curve {id:?}: unsupported curve kind"),
    )
}

fn pt2(
    sketch: &Sketch2D,
    id: SketchEntityId,
    pt: SketchEntityId,
) -> Result<[f64; 2], EvaluationFailure> {
    sketch
        .point(pt)
        .map(|p| p.position)
        .map_err(|cause| path_input(id, cause.to_string()))
}

fn build_line_2d(
    sketch: &Sketch2D,
    id: SketchEntityId,
    [a, b]: [SketchEntityId; 2],
) -> Result<Handle<dyn Geom2dCurve>, EvaluationFailure> {
    let (p0, p1) = (pt2(sketch, id, a)?, pt2(sketch, id, b)?);
    let (dx, dy) = (p1[0] - p0[0], p1[1] - p0[1]);
    let dir = Direction2::new(dx, dy).map_err(|c| path_input(id, c.to_string()))?;
    let line: Handle<dyn Geom2dCurve> =
        Handle::new(Geom2dLine::from_point(Point2::new(p0[0], p0[1]), dir)).cast();
    let trimmed = Geom2dTrimmedCurve::new(&line, 0.0, dx.hypot(dy), true, false)
        .map_err(|c| path_input(id, c.to_string()))?;
    Ok(Handle::new(trimmed).cast())
}

fn build_circle_2d(
    sketch: &Sketch2D,
    id: SketchEntityId,
    center: SketchEntityId,
    radius: f64,
) -> Result<Handle<dyn Geom2dCurve>, EvaluationFailure> {
    let c = pt2(sketch, id, center)?;
    let dir = Direction2::new(1.0, 0.0).map_err(|e| path_input(id, e.to_string()))?;
    let circ = Geom2dCircle::from_axis(Axis2d::new(Point2::new(c[0], c[1]), dir), radius, true)
        .map_err(|e| path_input(id, e.to_string()))?;
    Ok(Handle::new(circ).cast())
}

fn build_arc_2d(
    sketch: &Sketch2D,
    id: SketchEntityId,
    pts: (SketchEntityId, SketchEntityId, SketchEntityId),
    ccw: bool,
) -> Result<Handle<dyn Geom2dCurve>, EvaluationFailure> {
    let (c, s, e) = resolve_arc_points(sketch, id, pts)?;
    let err = |cause: Failure| path_input(id, cause.to_string());
    let (sx, sy) = (s[0] - c[0], s[1] - c[1]);
    let dir = Direction2::new(sx, sy).map_err(err)?;
    let circ =
        Geom2dCircle::from_axis(Axis2d::new(Point2::new(c[0], c[1]), dir), sx.hypot(sy), ccw)
            .map_err(err)?;
    let h: Handle<dyn Geom2dCurve> = Handle::new(circ).cast();
    let sweep = arc_sweep_angle([sx, sy], [e[0] - c[0], e[1] - c[1]], ccw);
    Ok(Handle::new(Geom2dTrimmedCurve::new(&h, 0.0, sweep, true, false).map_err(err)?).cast())
}

type Arc2DPoints = ([f64; 2], [f64; 2], [f64; 2]);

fn resolve_arc_points(
    sketch: &Sketch2D,
    id: SketchEntityId,
    pts: (SketchEntityId, SketchEntityId, SketchEntityId),
) -> Result<Arc2DPoints, EvaluationFailure> {
    Ok((
        pt2(sketch, id, pts.0)?,
        pt2(sketch, id, pts.1)?,
        pt2(sketch, id, pts.2)?,
    ))
}

fn arc_sweep_angle(start_vec: [f64; 2], end_vec: [f64; 2], ccw: bool) -> f64 {
    let raw = (start_vec[0] * end_vec[1] - start_vec[1] * end_vec[0])
        .atan2(start_vec[0] * end_vec[0] + start_vec[1] * end_vec[1]);
    let sweep = if ccw { raw } else { -raw };
    if sweep <= 0.0 {
        sweep + std::f64::consts::TAU
    } else {
        sweep
    }
}

fn build_ellipse_2d(
    sketch: &Sketch2D,
    id: SketchEntityId,
    center: SketchEntityId,
    major_axis: [f64; 2],
    radii: [f64; 2],
) -> Result<Handle<dyn Geom2dCurve>, EvaluationFailure> {
    let c = pt2(sketch, id, center)?;
    let dir =
        Direction2::new(major_axis[0], major_axis[1]).map_err(|e| path_input(id, e.to_string()))?;
    let conic = Ellipse2::from_x_axis(
        Axis2d::new(Point2::new(c[0], c[1]), dir),
        radii[0],
        radii[1],
        true,
    )
    .map_err(|e| path_input(id, e.to_string()))?;
    Ok(Handle::new(Geom2dEllipse::from_elips2d(conic)).cast())
}

fn build_spline_2d(
    sketch: &Sketch2D,
    id: SketchEntityId,
) -> Result<Handle<dyn Geom2dCurve>, EvaluationFailure> {
    let def = SketchKernelService::resolve_spline_definition(sketch, id)
        .map_err(|c| path_input(id, c))?
        .ok_or_else(|| missing_spline_err(id))?;
    let p = (
        &def.knots[..],
        &def.multiplicities[..],
        def.degree,
        def.periodic,
    );
    let bspline = build_native_bspline_2d(&def.poles, p, def.weights.as_deref())
        .map_err(|c| path_input(id, c.to_string()))?;
    Ok(Handle::new(bspline).cast())
}

fn missing_spline_err(id: SketchEntityId) -> EvaluationFailure {
    path_input(
        id,
        format!("sweep path spline {id:?}: expected spline definition"),
    )
}

fn build_native_bspline_2d(
    poles_in: &[[f64; 2]],
    (knots_in, mults_in, degree, periodic): (&[f64], &[i32], i32, bool),
    weights: Option<&[f64]>,
) -> Result<Geom2dBSplineCurve, Failure> {
    use martensite_tkernel::ncollection::Array1;
    let mut poles: Vec<Point2> = poles_in.iter().map(|p| Point2::new(p[0], p[1])).collect();
    let (mut knots, mut mults) = (knots_in.to_vec(), mults_in.to_vec());
    let (p, k, m) = (
        Array1::from_slice(&mut poles),
        Array1::from_slice(&mut knots),
        Array1::from_slice(&mut mults),
    );
    let Some(w_in) = weights else {
        return Geom2dBSplineCurve::new(&p, &k, &m, degree, periodic);
    };
    let mut w = w_in.to_vec();
    let w_arr = Array1::from_slice(&mut w);
    Geom2dBSplineCurve::with_weights(&p, &w_arr, &k, &m, degree, periodic)
}

fn native_frame(plane: SketchPlane) -> Result<Plane3, Failure> {
    let [x, y, z] = plane.recipe().origin;
    let [nx, ny, nz] = plane.normal();
    let [xx, xy, xz] = plane.recipe().x_axis;
    Ok(Plane3::from_position(Axis3::new(
        Point3::new(x, y, z),
        Direction3::new(nx, ny, nz)?,
        Direction3::new(xx, xy, xz)?,
    )?))
}

fn path_input(id: SketchEntityId, message: String) -> EvaluationFailure {
    Phase::Input.refused(Kind::InvalidInput, Entity::SketchEntity(id.0), message)
}

fn path_failure(id: SketchEntityId, cause: Failure) -> EvaluationFailure {
    Phase::Sweep.native(
        Entity::SketchEntity(id.0),
        "sweep path: expected a connected analytic edge".into(),
        cause,
    )
}

pub(super) fn straight_ends(
    input: &crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
) -> Result<(SketchEntityId, [[f64; 3]; 2]), EvaluationFailure> {
    let [member] = input.traversal else {
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            "sweep: expected one straight path".into(),
        ));
    };
    let Some(planar) = input.path.planar() else {
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            "sweep: expected a planar straight path".into(),
        ));
    };
    let ends = lift_straight_endpoints(planar, *member)?;
    Ok((member.curve, ends))
}

fn lift_straight_endpoints(
    planar: &ResolvedDocumentSketch<'_>,
    member: SketchDirectedCurve,
) -> Result<[[f64; 3]; 2], EvaluationFailure> {
    let path = planar.sketch.geometry();
    let err = |cause: crate::sketch::SketchError| path_input(member.curve, cause.to_string());
    let [start, end] = path.line(member.curve).map_err(err)?.endpoints;
    let lift = |id| {
        planar
            .plane
            .to_model(path.point(id).map_err(err)?.position)
            .map_err(err)
    };
    let mut ends = [lift(start)?, lift(end)?];
    if member.reversed {
        ends.swap(0, 1);
    }
    Ok(ends)
}

pub(super) fn difference(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| left[axis] - right[axis])
}

pub(super) fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left.into_iter().zip(right).map(|(a, b)| a * b).sum()
}
