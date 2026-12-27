// SPDX-License-Identifier: GPL-2.0-only
//! Partial-edge chamfer cut-wedge construction (#4046).
use super::super::*;
use super::incident_faces;
use crate::{
    feature::chamfer_options::{ChamferMode, ChamferPartialSpec, ResolvedChamfer},
    identity::DerivedReferenceName,
    vec3::{add as add3, dist as dist3, scale as scale3},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Point3, Vector3};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon};

pub(super) fn build_partial_chamfer_candidate(
    input: BlendInputTopology<'_>,
    (history, document, feature): (&DocumentEditHistory, DocumentGuid, FeatureId),
    (edges, resolved, partial): (&[Vec<u8>], &ResolvedChamfer, ChamferPartialSpec),
) -> Result<BlendCandidate, String> {
    partial.validate()?;
    let dists = partial_chamfer_distances(resolved);
    let tools = build_partial_tools(&input, (document, feature), edges, dists, partial)?;
    super::super::solid_boolean::build_boolean_candidate(
        input,
        history,
        document,
        tools,
        crate::feature::sketch_prism::PrismBoolean::Cut,
        "chamfer partial",
    )
    .map_err(|failure| failure.to_string())
}

fn partial_chamfer_distances(resolved: &ResolvedChamfer) -> (f64, f64) {
    let d1 = resolved.distance;
    let d2 = match resolved.mode {
        ChamferMode::EqualDistance => d1,
        ChamferMode::DistanceAndAngle => d1 * resolved.angle_rad.tan(),
        ChamferMode::TwoDistances => resolved.distance2.unwrap_or(d1),
    };
    (d1, d2)
}

fn build_partial_tools(
    input: &BlendInputTopology<'_>,
    naming: (DocumentGuid, FeatureId),
    edges: &[Vec<u8>],
    dists: (f64, f64),
    partial: ChamferPartialSpec,
) -> Result<Vec<super::super::solid_boolean::BooleanTool>, String> {
    edges
        .iter()
        .enumerate()
        .map(|(idx, key)| build_one_partial_tool(input, naming, (idx, key), dists, partial))
        .collect()
}

fn build_one_partial_tool(
    input: &BlendInputTopology<'_>,
    (document, feature): (DocumentGuid, FeatureId),
    (idx, key): (usize, &[u8]),
    (d1, d2): (f64, f64),
    partial: ChamferPartialSpec,
) -> Result<super::super::solid_boolean::BooleanTool, String> {
    let shape = named_edge_source(&input.source, key)?;
    let edge = martensite_tkbrep::topods::edge(shape).map_err(|c| c.to_string())?;
    let wedge = build_partial_wedge_solid(input.body, &edge, d1, d2, partial)?;
    let sources = name_partial_wedge_faces(&wedge, document, feature, idx, key)?;
    Ok(super::super::solid_boolean::BooleanTool {
        shape: wedge,
        sources,
        resolution: input.resolution,
    })
}

fn name_partial_wedge_faces(
    wedge: &Shape,
    document: DocumentGuid,
    feature: FeatureId,
    idx: usize,
    key: &[u8],
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let faces = super::super::solid_boolean::entities(wedge, ShapeEnum::Face)?;
    let mut sources = Vec::with_capacity(faces.len());
    for (fi, face) in faces.into_iter().enumerate() {
        let role = format!("chamfer-partial-{idx}-face-{fi}");
        let name =
            DerivedReferenceName::new(document, feature.0, 1, &role, &[key.to_vec()])?.encode()?;
        sources.push((name, face));
    }
    Ok(sources)
}

fn build_partial_wedge_solid(
    body: &Shape,
    edge: &martensite_tkbrep::topods::Edge,
    d1: f64,
    d2: f64,
    partial: ChamferPartialSpec,
) -> Result<Shape, String> {
    let (p0, u, len, mid) = straight_edge_frame(edge)?;
    let (t1, t2) = edge_inward_tangents(body, edge, mid, u)?;
    let eps = 1.0e-3_f64.min(d1 * 0.1).min(d2 * 0.1);
    let (s_start, span) = partial_extrusion_span(len, eps, partial)?;
    let tri = wedge_triangle(add3(p0, scale3(u, s_start)), (t1, t2), (d1, d2), eps);
    extrude_triangle_prism(tri, u, span)
}

type StraightEdgeFrame = ([f64; 3], [f64; 3], f64, [f64; 3]);

fn straight_edge_frame(
    edge: &martensite_tkbrep::topods::Edge,
) -> Result<StraightEdgeFrame, String> {
    let verts = super::super::solid_boolean::entities(&edge.to_shape(), ShapeEnum::Vertex)?;
    if verts.len() < 2 {
        return Err("chamfer partial: expected a straight edge with two vertices".into());
    }
    let (p0, p1) = (vertex_xyz(&verts[0])?, vertex_xyz(&verts[verts.len() - 1])?);
    let len = dist3(p0, p1);
    if len <= crate::tolerances::CONFUSION_TOL {
        return Err("chamfer partial: degenerate edge".into());
    }
    let u = std::array::from_fn(|i| (p1[i] - p0[i]) / len);
    let mid = std::array::from_fn(|i| (p0[i] + p1[i]) * 0.5);
    Ok((p0, u, len, mid))
}

fn edge_inward_tangents(
    body: &Shape,
    edge: &martensite_tkbrep::topods::Edge,
    mid: [f64; 3],
    u: [f64; 3],
) -> Result<([f64; 3], [f64; 3]), String> {
    let faces = incident_faces(body, edge)?;
    if faces.len() < 2 {
        return Err("chamfer partial: expected two faces incident to edge".into());
    }
    Ok((
        inward_face_tangent(&faces[0], mid, u)?,
        inward_face_tangent(&faces[1], mid, u)?,
    ))
}

fn partial_extrusion_span(
    len: f64,
    eps: f64,
    partial: ChamferPartialSpec,
) -> Result<(f64, f64), String> {
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    let s_start = match partial.to_start_cm <= tol {
        true => -eps,
        false => partial.to_start_cm,
    };
    let s_end_raw = partial.to_start_cm + partial.chamfer_length_cm;
    let s_end = match s_end_raw >= len - tol {
        true => len + eps,
        false => s_end_raw,
    };
    let span = s_end - s_start;
    (span > tol)
        .then_some((s_start, span))
        .ok_or_else(|| "chamfer partial: non-positive extrusion span".into())
}

fn wedge_triangle(
    base: [f64; 3],
    (t1, t2): ([f64; 3], [f64; 3]),
    (d1, d2): (f64, f64),
    eps: f64,
) -> [[f64; 3]; 3] {
    let q0 = add3(base, add3(scale3(t1, -eps), scale3(t2, -eps)));
    let q1 = add3(
        base,
        add3(scale3(t1, d1 + (d1 / d2) * eps), scale3(t2, -eps)),
    );
    let q2 = add3(
        base,
        add3(scale3(t1, -eps), scale3(t2, d2 + (d2 / d1) * eps)),
    );
    [q0, q1, q2]
}

fn extrude_triangle_prism(tri: [[f64; 3]; 3], u: [f64; 3], span: f64) -> Result<Shape, String> {
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for q in tri {
        poly.add_point(Point3::new(q[0], q[1], q[2]))
            .map_err(|cause| cause.to_string())?;
    }
    poly.close().map_err(|cause| cause.to_string())?;
    let wire = poly.wire().map_err(|cause| cause.to_string())?;
    let face: Shape = BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|cause| cause.to_string())?
        .face()
        .map_err(|cause| cause.to_string())?
        .into();
    let vec = Vector3::new(u[0] * span, u[1] * span, u[2] * span);
    let mut prism =
        BRepPrimAPIMakePrism::new(&face, vec, false, true).map_err(|cause| cause.to_string())?;
    Ok(prism.shape().map_err(|cause| cause.to_string())?.clone())
}

fn inward_face_tangent(
    face: &martensite_tkbrep::topods::Face,
    mid: [f64; 3],
    u: [f64; 3],
) -> Result<[f64; 3], String> {
    let centroid = face_vertex_centroid(face)?;
    let v = [
        centroid[0] - mid[0],
        centroid[1] - mid[1],
        centroid[2] - mid[2],
    ];
    let proj = v[0] * u[0] + v[1] * u[1] + v[2] * u[2];
    let perp = [v[0] - proj * u[0], v[1] - proj * u[1], v[2] - proj * u[2]];
    let plen = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
    if plen <= crate::tolerances::DIRECTION_TOL {
        return Err("chamfer partial: degenerate face tangent".into());
    }
    Ok([perp[0] / plen, perp[1] / plen, perp[2] / plen])
}

fn face_vertex_centroid(face: &martensite_tkbrep::topods::Face) -> Result<[f64; 3], String> {
    let verts = super::super::solid_boolean::entities(&face.to_shape(), ShapeEnum::Vertex)?;
    if verts.is_empty() {
        return Err("chamfer partial: face has no vertices".into());
    }
    let mut sum = [0.0; 3];
    for v in &verts {
        let p = vertex_xyz(v)?;
        sum = [sum[0] + p[0], sum[1] + p[1], sum[2] + p[2]];
    }
    let n = verts.len() as f64;
    Ok([sum[0] / n, sum[1] / n, sum[2] / n])
}

fn vertex_xyz(shape: &Shape) -> Result<[f64; 3], String> {
    let v = martensite_tkbrep::topods::vertex(shape).map_err(|cause| cause.to_string())?;
    let p = martensite_tkbrep::brep::BRepTool::pnt(&v).map_err(|cause| cause.to_string())?;
    Ok([p.x(), p.y(), p.z()])
}
