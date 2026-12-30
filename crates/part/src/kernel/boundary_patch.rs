// SPDX-License-Identifier: GPL-2.0-only
//! Certified Surface Boundary Patch B-rep face/shell construction (#3918).
#[path = "boundary_patch_chain.rs"]
mod chain;

pub use chain::chain_sketch_boundary_loop;
#[cfg(test)]
pub use chain::is_interior_diagonal_curve;

use crate::feature::{
    FeatureId,
    boundary_patch::{BoundaryCurveRef, ResolvedBoundaryPatch},
    part::PartFeatureFailure,
};
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid,
};
use martensite_tkbrep::topods::{Builder, Shape, Shell};
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Ellipse3, Point3};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon,
    BRepBuilderAPIMakeWire,
};

const POINT_TOL: f64 = 1e-5;

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate a Surface Boundary Patch feature into a named Surface body (`SrfN`).
    pub(crate) fn evaluate_named_boundary_patch(
        &mut self,
        feature: FeatureId,
        input: ResolvedBoundaryPatch<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let shell = build_boundary_patch_shell(&input)
            .map_err(|m| patch_fail(feature, EvaluationFailureKind::InvalidResult, m))?;
        let res = self
            .source_body_resolution(&shell)
            .map_err(|m| patch_fail(feature, EvaluationFailureKind::InvalidResult, m))?;
        let topo = BlendNamedTopology::from_boundary_patch_shell(
            self.history,
            self.document,
            feature,
            shell,
            res,
        )
        .map_err(|m| patch_fail(feature, EvaluationFailureKind::InvalidReference, m))?;
        Ok(NamedSolid::Derived(Box::new(topo)))
    }
}

fn patch_fail(
    feature: FeatureId,
    kind: EvaluationFailureKind,
    msg: String,
) -> PartFeatureFailure<EvaluationFailure> {
    crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
}

fn build_boundary_patch_shell(input: &ResolvedBoundaryPatch<'_>) -> Result<Shape, String> {
    let refs: Vec<BoundaryCurveRef> = input
        .edge_sets
        .iter()
        .flat_map(|set| set.edges.iter().copied())
        .collect();
    if refs.is_empty() {
        return Err("boundary patch: expected at least one boundary curve".into());
    }
    if refs.len() == 1
        && input.guide_rails.is_empty()
        && let Some(face) = try_single_closed_conic(input, refs[0])?
    {
        return wrap_face_as_shell(face);
    }
    build_polygon_patch_shell(input, &refs)
}

fn build_polygon_patch_shell(
    input: &ResolvedBoundaryPatch<'_>,
    boundary_refs: &[BoundaryCurveRef],
) -> Result<Shape, String> {
    if boundary_refs.len() < 2 {
        return Err("boundary patch: expected a closed loop or at least two boundary edges".into());
    }
    let segments_3d: Vec<_> = boundary_refs
        .iter()
        .chain(input.guide_rails.iter())
        .map(|curve_ref| resolve_curve_segment_3d(input, *curve_ref))
        .collect::<Result<_, _>>()?;
    let ordered_points = order_boundary_polygon_points(&segments_3d)?;
    wrap_face_as_shell(build_planar_face_from_points(&ordered_points)?)
}

fn try_single_closed_conic(
    input: &ResolvedBoundaryPatch<'_>,
    curve_ref: BoundaryCurveRef,
) -> Result<Option<Shape>, String> {
    let resolved = resolve_patch_sketch(input, curve_ref)?;
    let (geom, entity) = (resolved.sketch.geometry(), curve_ref.entity());
    if let Some(c) = geom.circles().iter().find(|c| c.id == entity) {
        let ctr = geom.point(c.center).map_err(|e| e.to_string())?.position;
        return closed_circle_face(resolved.plane, ctr, c.radius).map(Some);
    }
    if let Some(e) = geom.ellipses().iter().find(|e| e.id() == entity) {
        let ctr = geom.point(e.center()).map_err(|e| e.to_string())?.position;
        let ax = e.major_axis();
        return closed_ellipse_face(resolved.plane, ctr, ax[1].atan2(ax[0]), e.radii()).map(Some);
    }
    Ok(None)
}

fn resolve_patch_sketch<'a>(
    input: &'a ResolvedBoundaryPatch<'a>,
    curve_ref: BoundaryCurveRef,
) -> Result<&'a crate::history::ResolvedDocumentSketch<'a>, String> {
    input.sketches.get(&curve_ref.sketch().0).ok_or_else(|| {
        format!(
            "boundary patch sketch {:?}: not resolved",
            curve_ref.sketch()
        )
    })
}

fn closed_circle_face(
    plane: crate::sketch::SketchPlane,
    center: [f64; 2],
    radius: f64,
) -> Result<Shape, String> {
    let circ = Circle3::new(sketch_axis2(plane, center)?, radius).map_err(|e| e.to_string())?;
    let edge = BRepBuilderAPIMakeEdge::from_circ(circ)
        .and_then(|m| m.edge())
        .map_err(|e| e.to_string())?;
    closed_edge_face(&edge)
}

fn closed_ellipse_face(
    plane: crate::sketch::SketchPlane,
    center: [f64; 2],
    angle: f64,
    [r_maj, r_min]: [f64; 2],
) -> Result<Shape, String> {
    let axes = sketch_rotated_axis2(plane, center, angle)?;
    let elips = Ellipse3::new(axes, r_maj, r_min).map_err(|e| e.to_string())?;
    let edge = BRepBuilderAPIMakeEdge::from_elips(elips)
        .and_then(|m| m.edge())
        .map_err(|e| e.to_string())?;
    closed_edge_face(&edge)
}

fn closed_edge_face(edge: &martensite_tkbrep::topods::Edge) -> Result<Shape, String> {
    let wire = BRepBuilderAPIMakeWire::from_edge(edge)
        .and_then(|m| m.wire())
        .map_err(|e| e.to_string())?;
    let face = BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .and_then(|m| m.face())
        .map_err(|e| e.to_string())?;
    Ok(face.into_shape())
}

fn resolve_curve_segment_3d(
    input: &ResolvedBoundaryPatch<'_>,
    curve_ref: BoundaryCurveRef,
) -> Result<Vec<[f64; 3]>, String> {
    let resolved = resolve_patch_sketch(input, curve_ref)?;
    let (geom, entity) = (resolved.sketch.geometry(), curve_ref.entity());
    if let Some(pts) = try_resolve_line_3d(resolved.plane, geom, entity)? {
        return Ok(pts);
    }
    if let Some(pts) = try_resolve_arc_3d(resolved.plane, geom, entity)? {
        return Ok(pts);
    }
    Err(format!(
        "boundary patch curve {curve_ref:?}: expected a sketch line, arc, circle, or ellipse"
    ))
}

fn try_resolve_line_3d(
    plane: crate::sketch::SketchPlane,
    geom: &crate::sketch::Sketch2D,
    entity: crate::sketch::SketchEntityId,
) -> Result<Option<Vec<[f64; 3]>>, String> {
    let Some(l) = geom.lines().iter().find(|l| l.id == entity) else {
        return Ok(None);
    };
    let (a, b) = (
        sketch_pt2(geom, l.endpoints[0])?,
        sketch_pt2(geom, l.endpoints[1])?,
    );
    sample_sketch_line_3d(plane, a, b).map(Some)
}

fn try_resolve_arc_3d(
    plane: crate::sketch::SketchPlane,
    geom: &crate::sketch::Sketch2D,
    entity: crate::sketch::SketchEntityId,
) -> Result<Option<Vec<[f64; 3]>>, String> {
    let Some(a) = geom.arcs().iter().find(|a| a.id == entity) else {
        return Ok(None);
    };
    let c = sketch_pt2(geom, a.center)?;
    let s = sketch_pt2(geom, a.start)?;
    let e = sketch_pt2(geom, a.end)?;
    sample_sketch_arc_3d(plane, c, s, e).map(Some)
}

fn sketch_pt2(
    geom: &crate::sketch::Sketch2D,
    id: crate::sketch::SketchEntityId,
) -> Result<[f64; 2], String> {
    Ok(geom.point(id).map_err(|e| e.to_string())?.position)
}

fn sample_sketch_line_3d(
    plane: crate::sketch::SketchPlane,
    a: [f64; 2],
    b: [f64; 2],
) -> Result<Vec<[f64; 3]>, String> {
    Ok(vec![
        plane.to_model(a).map_err(|e| e.to_string())?,
        plane.to_model(b).map_err(|e| e.to_string())?,
    ])
}

fn sample_sketch_arc_3d(
    plane: crate::sketch::SketchPlane,
    center: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
) -> Result<Vec<[f64; 3]>, String> {
    let r = (start[0] - center[0]).hypot(start[1] - center[1]);
    let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
    let mut a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
    if a1 <= a0 {
        a1 += std::f64::consts::TAU;
    }
    (0..=16)
        .map(|i| {
            let ang = a0 + (a1 - a0) * (i as f64 / 16.0);
            let p2 = [center[0] + r * ang.cos(), center[1] + r * ang.sin()];
            plane.to_model(p2).map_err(|e| e.to_string())
        })
        .collect()
}

fn order_boundary_polygon_points(polylines: &[Vec<[f64; 3]>]) -> Result<Vec<[f64; 3]>, String> {
    if polylines.is_empty() {
        return Err("boundary patch: expected boundary segments".into());
    }
    let mut used = vec![false; polylines.len()];
    let mut ordered = polylines[0].clone();
    used[0] = true;
    while extend_ordered_chain(&mut ordered, polylines, &mut used)? {}
    finalize_boundary_polygon(ordered)
}

fn extend_ordered_chain(
    ordered: &mut Vec<[f64; 3]>,
    polylines: &[Vec<[f64; 3]>],
    used: &mut [bool],
) -> Result<bool, String> {
    if try_splice_next(ordered, polylines, used)? {
        return Ok(true);
    }
    let Some((idx, reverse)) = next_disconnected_chain(ordered, polylines, used) else {
        return Ok(false);
    };
    used[idx] = true;
    append_polyline_segment(ordered, &polylines[idx], reverse);
    Ok(true)
}

fn try_splice_next(
    ordered: &mut Vec<[f64; 3]>,
    polylines: &[Vec<[f64; 3]>],
    used: &mut [bool],
) -> Result<bool, String> {
    let tail = *ordered
        .last()
        .ok_or("boundary patch: empty initial polyline")?;
    let head = ordered[0];
    for (idx, poly) in polylines.iter().enumerate() {
        if !used[idx] && poly.len() >= 2 && try_splice_polyline(ordered, poly, head, tail) {
            used[idx] = true;
            return Ok(true);
        }
    }
    Ok(false)
}

fn try_splice_polyline(
    ordered: &mut Vec<[f64; 3]>,
    poly: &[[f64; 3]],
    head: [f64; 3],
    tail: [f64; 3],
) -> bool {
    let (p_start, p_end) = (poly[0], poly[poly.len() - 1]);
    if dist3(tail, p_start) <= POINT_TOL {
        ordered.extend_from_slice(&poly[1..]);
    } else if dist3(tail, p_end) <= POINT_TOL {
        ordered.extend(poly.iter().rev().skip(1).copied());
    } else if dist3(head, p_end) <= POINT_TOL {
        prepend_points(ordered, poly[..poly.len() - 1].iter().copied());
    } else if dist3(head, p_start) <= POINT_TOL {
        prepend_points(ordered, poly.iter().rev().take(poly.len() - 1).copied());
    } else {
        return false;
    }
    true
}

fn prepend_points(ordered: &mut Vec<[f64; 3]>, prefix: impl Iterator<Item = [f64; 3]>) {
    let mut combined: Vec<_> = prefix.collect();
    combined.append(ordered);
    *ordered = combined;
}

fn append_polyline_segment(ordered: &mut Vec<[f64; 3]>, poly: &[[f64; 3]], reverse: bool) {
    if reverse {
        ordered.extend(poly.iter().rev().copied());
    } else {
        ordered.extend_from_slice(poly);
    }
}

fn finalize_boundary_polygon(ordered: Vec<[f64; 3]>) -> Result<Vec<[f64; 3]>, String> {
    let mut cleaned = dedup_boundary_points(ordered);
    if cleaned.len() >= 2 && dist3(cleaned[0], cleaned[cleaned.len() - 1]) <= POINT_TOL {
        cleaned.pop();
    }
    if cleaned.len() < 3 {
        return Err(
            "boundary patch: expected at least three non-collinear boundary vertices".into(),
        );
    }
    if polygon_area_3d(&cleaned) <= crate::tolerances::DIRECTION_TOL {
        return Err("boundary patch: degenerate zero-area boundary".into());
    }
    Ok(cleaned)
}

fn dedup_boundary_points(ordered: Vec<[f64; 3]>) -> Vec<[f64; 3]> {
    let mut cleaned: Vec<[f64; 3]> = Vec::with_capacity(ordered.len());
    for pt in ordered {
        if cleaned
            .last()
            .is_none_or(|prev| dist3(*prev, pt) > POINT_TOL)
        {
            cleaned.push(pt);
        }
    }
    cleaned
}

fn next_disconnected_chain(
    ordered: &[[f64; 3]],
    polylines: &[Vec<[f64; 3]>],
    used: &[bool],
) -> Option<(usize, bool)> {
    let tail = *ordered.last()?;
    polylines
        .iter()
        .enumerate()
        .filter(|(idx, poly)| !used[*idx] && poly.len() >= 2)
        .map(|(idx, poly)| {
            let (ds, de) = (dist3(tail, poly[0]), dist3(tail, poly[poly.len() - 1]));
            let (rev, dist) = if de < ds { (true, de) } else { (false, ds) };
            (idx, rev, dist)
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(idx, rev, _)| (idx, rev))
}

pub(crate) fn build_planar_face_from_points(points: &[[f64; 3]]) -> Result<Shape, String> {
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for &[x, y, z] in points {
        poly.add_point(Point3::new(x, y, z))
            .map_err(|e| e.to_string())?;
    }
    poly.close().map_err(|e| e.to_string())?;
    let wire = poly.wire().map_err(|e| e.to_string())?;
    let face = BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|e| e.to_string())?
        .face()
        .map_err(|e| e.to_string())?;
    Ok(face.into_shape())
}

pub(crate) fn wrap_face_as_shell(face: Shape) -> Result<Shape, String> {
    let mut shell = Shell::default();
    let builder = Builder;
    builder.make_shell(&mut shell);
    let mut shape = shell.into_shape();
    builder.add(&mut shape, &face).map_err(|e| e.to_string())?;
    Ok(shape)
}

fn sketch_axis2(plane: crate::sketch::SketchPlane, center_2d: [f64; 2]) -> Result<Axis2, String> {
    let origin = plane.to_model(center_2d).map_err(|e| e.to_string())?;
    let n = plane.normal();
    let x = plane.recipe().x_axis;
    Axis2::with_x_direction(
        Point3::new(origin[0], origin[1], origin[2]),
        Direction3::new(n[0], n[1], n[2]).map_err(|e| e.to_string())?,
        Direction3::new(x[0], x[1], x[2]).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

fn sketch_rotated_axis2(
    plane: crate::sketch::SketchPlane,
    center_2d: [f64; 2],
    angle: f64,
) -> Result<Axis2, String> {
    let origin = plane.to_model(center_2d).map_err(|e| e.to_string())?;
    let (n, recipe) = (plane.normal(), plane.recipe());
    let (s, c) = angle.sin_cos();
    let rx = [0, 1, 2].map(|i| recipe.x_axis[i] * c + recipe.y_axis[i] * s);
    Axis2::with_x_direction(
        Point3::new(origin[0], origin[1], origin[2]),
        Direction3::new(n[0], n[1], n[2]).map_err(|e| e.to_string())?,
        Direction3::new(rx[0], rx[1], rx[2]).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

use crate::vec3::dist as dist3;

fn polygon_area_3d(points: &[[f64; 3]]) -> f64 {
    let origin = points[0];
    let mut area = [0.0_f64; 3];
    for pair in points[1..].windows(2) {
        let u = [
            pair[0][0] - origin[0],
            pair[0][1] - origin[1],
            pair[0][2] - origin[2],
        ];
        let v = [
            pair[1][0] - origin[0],
            pair[1][1] - origin[1],
            pair[1][2] - origin[2],
        ];
        area[0] += u[1] * v[2] - u[2] * v[1];
        area[1] += u[2] * v[0] - u[0] * v[2];
        area[2] += u[0] * v[1] - u[1] * v[0];
    }
    0.5 * (area[0].powi(2) + area[1].powi(2) + area[2].powi(2)).sqrt()
}
