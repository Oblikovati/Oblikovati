// SPDX-License-Identifier: GPL-2.0-only
//! Revolved meridian-profile cut tool construction for seated and angled-tip Holes (#4093).
use super::super::*;
use super::{HoleRequest, axis2};
use crate::{
    feature::hole::{HoleDrillPoint, ResolvedHoleSeat},
    identity::DerivedReferenceName,
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Axis1, Axis2, Point3};
use martensite_tkprim::{brep_prim_api::BRepPrimAPIMakeRevol, brep_sweep::BRepSweepRevol};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon},
    brep_lib,
};

type MeridianSegment = ((f64, f64), (f64, f64), Option<&'static str>);
type MeridianPoint = ((f64, f64), Option<&'static str>);

/// Build a single exact revolved solid for a seated and/or angled-drill-point hole.
pub(super) fn build_revolved_hole_tool(
    document: DocumentGuid,
    request: &HoleRequest<'_>,
    start_ext: f64,
    resolution: Option<PrismResolution>,
) -> Result<super::super::solid_boolean::BooleanTool, String> {
    let segments = hole_meridian_segments(request, start_ext)?;
    let ax2 = axis2(request.axis)?;
    let (face, named_edges) = build_meridian_face(&segments, &ax2, request.axis[0])?;
    let (mut sweep, shape) = revolve_meridian_face(&face, request.axis[0], ax2.direction())?;
    let sources = collect_revolved_sources(&mut sweep, named_edges, document, request)?;
    Ok(super::super::solid_boolean::BooleanTool {
        shape,
        sources,
        resolution,
    })
}

type NamedMeridianEdge = (&'static str, Shape);

fn build_meridian_face(
    segments: &[MeridianSegment],
    ax2: &Axis2,
    origin: [f64; 3],
) -> Result<(Shape, Vec<NamedMeridianEdge>), String> {
    let (r_dir, z_dir) = (ax2.x_direction(), ax2.direction());
    let to_point = |r: f64, z: f64| {
        Point3::new(
            origin[0] + r * r_dir.x() + z * z_dir.x(),
            origin[1] + r * r_dir.y() + z * z_dir.y(),
            origin[2] + r * r_dir.z() + z * z_dir.z(),
        )
    };
    let (mut poly, named_edges) = build_meridian_polygon(segments, to_point)?;
    Ok((close_polygon_face(&mut poly)?, named_edges))
}

fn close_polygon_face(poly: &mut BRepBuilderAPIMakePolygon) -> Result<Shape, String> {
    poly.close()
        .map_err(|e| format!("hole meridian close: {e}"))?;
    let wire = poly
        .wire()
        .map_err(|e| format!("hole meridian wire: {e}"))?;
    Ok(BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|e| format!("hole meridian face: {e}"))?
        .face()
        .map_err(|e| format!("hole meridian face: {e}"))?
        .into())
}

fn build_meridian_polygon(
    segments: &[MeridianSegment],
    to_point: impl Fn(f64, f64) -> Point3,
) -> Result<(BRepBuilderAPIMakePolygon, Vec<NamedMeridianEdge>), String> {
    let Some((first, _, _)) = segments.first().copied() else {
        return Err("hole meridian: expected nonempty profile".into());
    };
    let mut poly = BRepBuilderAPIMakePolygon::new();
    poly.add_point(to_point(first.0, first.1))
        .map_err(|e| format!("hole meridian start: {e}"))?;
    let mut named_edges = Vec::with_capacity(segments.len());
    for &(_, p1, role) in &segments[..segments.len() - 1] {
        add_meridian_point(&mut poly, to_point(p1.0, p1.1), role, &mut named_edges)?;
    }
    Ok((poly, named_edges))
}

fn add_meridian_point(
    poly: &mut BRepBuilderAPIMakePolygon,
    pt: Point3,
    role: Option<&'static str>,
    named_edges: &mut Vec<(&'static str, Shape)>,
) -> Result<(), String> {
    poly.add_point(pt)
        .map_err(|e| format!("hole meridian point: {e}"))?;
    if let Some(role) = role {
        if !poly.added() || poly.edge().is_null() {
            return Err(format!(
                "hole meridian edge {role}: expected non-degenerate segment"
            ));
        }
        named_edges.push((role, Shape::from(poly.edge().clone())));
    }
    Ok(())
}

fn revolve_meridian_face(
    face: &Shape,
    origin: [f64; 3],
    z_dir: martensite_tkmath::gp::Direction3,
) -> Result<(BRepSweepRevol, Shape), String> {
    let rev_axis = Axis1::new(Point3::new(origin[0], origin[1], origin[2]), z_dir);
    let validator = BRepPrimAPIMakeRevol::full(face, rev_axis, false)
        .map_err(|e| format!("hole revolve validation: {e}"))?;
    if !validator.is_done() {
        return Err("hole revolve: expected completed solid revolution".into());
    }
    let mut sweep = BRepSweepRevol::full(face, rev_axis, false)
        .map_err(|e| format!("hole revolve sweep: {e}"))?;
    let shape = sweep
        .shape()
        .map_err(|e| format!("hole revolve shape: {e}"))?;
    brep_lib::update_inner_tolerances(&shape)
        .map_err(|e| format!("hole revolve tolerances: {e}"))?;
    Ok((sweep, shape))
}

fn collect_revolved_sources(
    sweep: &mut BRepSweepRevol,
    named_edges: Vec<(&'static str, Shape)>,
    document: DocumentGuid,
    request: &HoleRequest<'_>,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let mut sources = Vec::with_capacity(named_edges.len());
    for (role, edge) in named_edges {
        append_revolved_edge(sweep, role, &edge, (document, request), &mut sources)?;
    }
    Ok(sources)
}

fn append_revolved_edge(
    sweep: &mut BRepSweepRevol,
    role: &'static str,
    edge: &Shape,
    (document, request): (DocumentGuid, &HoleRequest<'_>),
    sources: &mut Vec<(Vec<u8>, Shape)>,
) -> Result<(), String> {
    let face = sweep
        .shape_of(edge)
        .map_err(|e| format!("hole revolve history {role}: {e}"))?;
    if face.is_null() || face.shape_type().ok() != Some(ShapeEnum::Face) {
        return Ok(());
    }
    sources.push((encode_hole_name(document, request, 1, role)?, face.clone()));
    if role == "hole-tip-cone" {
        append_tip_apex_edges(&face, document, request, sources)?;
    }
    Ok(())
}

fn encode_hole_name(
    document: DocumentGuid,
    request: &HoleRequest<'_>,
    kind: u32,
    role: &str,
) -> Result<Vec<u8>, String> {
    DerivedReferenceName::new(
        document,
        request.feature.0,
        kind,
        role,
        &[request.face.to_vec()],
    )?
    .encode()
}

fn append_tip_apex_edges(
    generated: &Shape,
    document: DocumentGuid,
    request: &HoleRequest<'_>,
    sources: &mut Vec<(Vec<u8>, Shape)>,
) -> Result<(), String> {
    for edge in super::super::solid_boolean::entities(generated, ShapeEnum::Edge)? {
        if super::super::solid_boolean::entities(&edge, ShapeEnum::Vertex)?.len() == 1 {
            sources.push((
                encode_hole_name(document, request, 2, "hole-tip-apex")?,
                edge,
            ));
        }
    }
    Ok(())
}

fn hole_meridian_segments(
    request: &HoleRequest<'_>,
    start_ext: f64,
) -> Result<Vec<MeridianSegment>, String> {
    let z0 = -start_ext;
    let mut pts: Vec<MeridianPoint> = vec![((0.0, z0), None)];
    let r_bottom = push_seat_meridian(&mut pts, request, start_ext, z0)?;
    let z_axis_end = push_drill_tip_meridian(&mut pts, r_bottom, request)?;
    let mut segments = Vec::with_capacity(pts.len());
    for pair in pts.windows(2) {
        segments.push((pair[0].0, pair[1].0, pair[1].1));
    }
    segments.push(((0.0, z_axis_end), (0.0, z0), None));
    Ok(segments)
}

fn push_seat_meridian(
    pts: &mut Vec<MeridianPoint>,
    req: &HoleRequest<'_>,
    start_ext: f64,
    z0: f64,
) -> Result<f64, String> {
    let (d, depth) = (req.diameter, req.depth);
    if let Some(cb) = counterbore_seat_dims(req.seat) {
        return push_counterbore_meridian(pts, (d, depth, z0), cb);
    }
    if let ResolvedHoleSeat::Countersink {
        diameter,
        angle_deg,
    } = req.seat
    {
        return push_countersink_meridian(pts, (d, depth, start_ext), (diameter, angle_deg));
    }
    Ok(push_plain_meridian(pts, d * 0.5, z0, depth))
}

fn counterbore_seat_dims(seat: ResolvedHoleSeat) -> Option<(f64, f64)> {
    match seat {
        ResolvedHoleSeat::Counterbore { diameter, depth }
        | ResolvedHoleSeat::Spotface { diameter, depth } => Some((diameter, depth)),
        ResolvedHoleSeat::None | ResolvedHoleSeat::Countersink { .. } => None,
    }
}

fn push_plain_meridian(pts: &mut Vec<MeridianPoint>, rb: f64, z0: f64, depth: f64) -> f64 {
    pts.push(((rb, z0), Some("hole-start")));
    pts.push(((rb, depth), Some("hole-wall")));
    rb
}

fn push_counterbore_meridian(
    pts: &mut Vec<MeridianPoint>,
    (diameter, depth, z0): (f64, f64, f64),
    (ds, hs): (f64, f64),
) -> Result<f64, String> {
    validate_counterbore_params(diameter, ds, hs)?;
    let (rb, rs) = (diameter * 0.5, ds * 0.5);
    pts.push(((rs, z0), Some("hole-seat-start")));
    if hs + crate::tolerances::CONFUSION_TOL < depth {
        pts.push(((rs, hs), Some("hole-seat-wall")));
        pts.push(((rb, hs), Some("hole-seat-step")));
        pts.push(((rb, depth), Some("hole-wall")));
        return Ok(rb);
    }
    pts.push(((rs, depth), Some("hole-seat-wall")));
    Ok(rs)
}

fn validate_counterbore_params(diameter: f64, ds: f64, hs: f64) -> Result<(), String> {
    if ds <= diameter || hs <= 0. {
        return Err(format!(
            "hole seat diameter {ds}, depth {hs}: expected diameter > {diameter} and positive depth"
        ));
    }
    Ok(())
}

fn push_countersink_meridian(
    pts: &mut Vec<MeridianPoint>,
    (diameter, depth, start_ext): (f64, f64, f64),
    (ds, angle_deg): (f64, f64),
) -> Result<f64, String> {
    validate_countersink_params(diameter, ds, angle_deg)?;
    let (rb, half_tan) = (diameter * 0.5, (angle_deg * 0.5).to_radians().tan());
    let (cone_h, r_top) = ((ds * 0.5 - rb) / half_tan, ds * 0.5 + start_ext * half_tan);
    pts.push(((r_top, -start_ext), Some("hole-seat-start")));
    if cone_h + crate::tolerances::CONFUSION_TOL < depth {
        pts.push(((rb, cone_h), Some("hole-seat-cone")));
        pts.push(((rb, depth), Some("hole-wall")));
        return Ok(rb);
    }
    let r_end = (ds * 0.5 - depth * half_tan).max(rb);
    pts.push(((r_end, depth), Some("hole-seat-cone")));
    Ok(r_end)
}

fn validate_countersink_params(diameter: f64, ds: f64, angle_deg: f64) -> Result<(), String> {
    if ds <= diameter || !angle_deg.is_finite() || angle_deg <= 0. || angle_deg >= 180. {
        return Err(format!(
            "hole countersink diameter {ds}, angle {angle_deg}: expected diameter > {diameter} and angle in (0, 180)"
        ));
    }
    Ok(())
}

fn push_drill_tip_meridian(
    pts: &mut Vec<MeridianPoint>,
    r_bottom: f64,
    request: &HoleRequest<'_>,
) -> Result<f64, String> {
    if request.finite_depth
        && let HoleDrillPoint::Angle(angle_deg) = request.drill_point
    {
        if !angle_deg.is_finite() || angle_deg <= 0. || angle_deg >= 180. {
            return Err(format!(
                "hole drill point angle {angle_deg}: expected angle in (0, 180)"
            ));
        }
        let z_tip = request.depth + r_bottom / (angle_deg * 0.5).to_radians().tan();
        pts.push(((0.0, z_tip), Some("hole-tip-cone")));
        return Ok(z_tip);
    }
    pts.push(((0.0, request.depth), Some("hole-end")));
    Ok(request.depth)
}
