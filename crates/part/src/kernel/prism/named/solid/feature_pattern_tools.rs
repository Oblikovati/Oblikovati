// SPDX-License-Identifier: GPL-2.0-only
//! Chamfer wedge reconstruction and transformed boolean tool builders for Rectangular Pattern (#3918).
use super::*;
use crate::kernel::prism::named::blend::extrusion_boolean::BooleanTool;
use crate::{
    feature::move_body::ResolvedBodyMotion,
    identity::{DerivedReferenceName, ReferenceEnvelope},
};
use martensite_tkbrep::{brep::BRepTool, topexp, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Point3, Vector3};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon, BRepBuilderAPITransform,
};

pub(super) fn build_chamfer_seed_wedges(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    body: &NamedSolid,
    chamfer_source: FeatureId,
    distance: f64,
) -> Result<Vec<Shape>, String> {
    let keys = body.face_reference_keys(history, document)?;
    let mut wedges = Vec::new();
    for key in &keys {
        if let Some(w) =
            try_chamfer_face_wedge((history, document), body, chamfer_source, key, distance)?
        {
            wedges.push(w);
        }
    }
    if wedges.is_empty() {
        return Err(format!(
            "chamfer pattern source {chamfer_source:?}: expected at least one planar chamfer face"
        ));
    }
    Ok(wedges)
}

fn try_chamfer_face_wedge(
    (history, document): (&DocumentEditHistory, DocumentGuid),
    body: &NamedSolid,
    source: FeatureId,
    key: &[u8],
    distance: f64,
) -> Result<Option<Shape>, String> {
    let ok = ReferenceEnvelope::decode(key).is_ok_and(|e| e.context == source.0 && e.kind == 1);
    if !ok {
        return Ok(None);
    }
    let Ok(plane) = body.face_plane(history, document, key) else {
        return Ok(None);
    };
    let verts = face_vertices(body.native_face(history, document, key)?)?;
    (verts.len() >= 3)
        .then(|| wedge_from_chamfer_face(&plane, &verts, distance))
        .transpose()
}

fn wedge_from_chamfer_face(
    plane: &crate::sketch::SketchPlane,
    verts: &[[f64; 3]],
    distance: f64,
) -> Result<Shape, String> {
    let frame = plane.recipe();
    let origin = frame.origin;
    let x_axis = frame.x_axis;
    let y_axis = frame.y_axis;
    let normal = plane.normal();
    let (mut u_min, mut u_max) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut v_min, mut v_max) = (f64::INFINITY, f64::NEG_INFINITY);
    for pt in verts {
        let rel = sub3(*pt, origin);
        let u = dot3(rel, x_axis);
        let v = dot3(rel, y_axis);
        u_min = u_min.min(u);
        u_max = u_max.max(u);
        v_min = v_min.min(v);
        v_max = v_max.max(v);
    }
    let u_span = u_max - u_min;
    let v_span = v_max - v_min;
    if u_span <= crate::tolerances::CONFUSION_TOL || v_span <= crate::tolerances::CONFUSION_TOL {
        return Err("chamfer pattern: degenerate chamfer face bounds".into());
    }
    let center = add3(
        origin,
        add3(
            scale3(x_axis, 0.5 * (u_min + u_max)),
            scale3(y_axis, 0.5 * (v_min + v_max)),
        ),
    );
    let (long_axis, long_span, short_axis, short_span) = if u_span >= v_span {
        (x_axis, u_span, y_axis, v_span)
    } else {
        (y_axis, v_span, x_axis, u_span)
    };
    let half_w = 0.5 * short_span;
    let eps = 1.0e-3_f64
        .min(distance * 0.1)
        .max(crate::tolerances::COARSE_SOLVER_TOL);
    let start_center = add3(center, scale3(long_axis, -(0.5 * long_span + eps)));
    let q0 = add3(start_center, scale3(short_axis, -(half_w + eps)));
    let q1 = add3(start_center, scale3(short_axis, half_w + eps));
    let q2 = add3(start_center, scale3(normal, half_w + eps));
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for pt in [q0, q1, q2] {
        poly.add_point(Point3::new(pt[0], pt[1], pt[2]))
            .map_err(|cause| cause.to_string())?;
    }
    poly.close().map_err(|cause| cause.to_string())?;
    let wire = poly.wire().map_err(|cause| cause.to_string())?;
    let face: Shape = BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|cause| cause.to_string())?
        .face()
        .map_err(|cause| cause.to_string())?
        .into();
    let extrude_len = long_span + 2.0 * eps;
    let vec = Vector3::new(
        long_axis[0] * extrude_len,
        long_axis[1] * extrude_len,
        long_axis[2] * extrude_len,
    );
    let mut prism =
        BRepPrimAPIMakePrism::new(&face, vec, false, true).map_err(|cause| cause.to_string())?;
    Ok(prism.shape().map_err(|cause| cause.to_string())?.clone())
}

pub(super) fn transform_shape_to_tool(
    document: DocumentGuid,
    feature: FeatureId,
    shape: &Shape,
    motion: &ResolvedBodyMotion,
    marker: &[u8],
    sub_index: usize,
    resolution: Option<PrismResolution>,
) -> Result<BooleanTool, String> {
    transform_shape_with_motions_to_tool(
        document,
        feature,
        shape,
        std::slice::from_ref(motion),
        marker,
        sub_index,
        resolution,
    )
}

pub(in super::super) fn transform_shape_with_motions_to_tool(
    document: DocumentGuid,
    feature: FeatureId,
    shape: &Shape,
    motions: &[ResolvedBodyMotion],
    marker: &[u8],
    sub_index: usize,
    resolution: Option<PrismResolution>,
) -> Result<BooleanTool, String> {
    let transformed = apply_motions_to_shape(shape, motions)?;
    let sources = name_transformed_tool_faces(document, feature, &transformed, marker, sub_index)?;
    Ok(BooleanTool {
        shape: transformed,
        sources,
        resolution,
    })
}

fn apply_motions_to_shape(shape: &Shape, motions: &[ResolvedBodyMotion]) -> Result<Shape, String> {
    let rigids: Vec<_> = motions
        .iter()
        .map(super::super::move_body_evaluation::to_rigid_motion)
        .collect();
    let trsf = crate::kernel::prism::named::blend::rigid_motion::compose(&rigids)?;
    BRepBuilderAPITransform::with_shape(shape, trsf, true, false)
        .map_err(|c| c.to_string())?
        .shape()
        .cloned()
        .map_err(|c| c.to_string())
}

fn name_transformed_tool_faces(
    document: DocumentGuid,
    feature: FeatureId,
    transformed: &Shape,
    marker: &[u8],
    sub_index: usize,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let mut faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(transformed, ShapeEnum::Face, &mut faces)
        .map_err(|c| c.to_string())?;
    let marker_vec = marker.to_vec();
    (1..=faces.extent())
        .map(|i| name_one_tool_face(document, feature, &faces, i, &marker_vec, sub_index))
        .collect()
}

fn name_one_tool_face(
    doc: DocumentGuid,
    feature: FeatureId,
    faces: &IndexedMapOfShape,
    index: usize,
    marker: &Vec<u8>,
    sub_index: usize,
) -> Result<(Vec<u8>, Shape), String> {
    let face = faces.find_key(index).map_err(|c| c.to_string())?.to_owned();
    let role = format!("pattern-tool-{sub_index}-face-{index}");
    let name = DerivedReferenceName::new(doc, feature.0, 1, &role, std::slice::from_ref(marker))?
        .encode()?;
    Ok((name, face))
}

pub(in super::super) fn face_vertices(face: &Shape) -> Result<Vec<[f64; 3]>, String> {
    let mut verts = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, ShapeEnum::Vertex, &mut verts)
        .map_err(|cause| cause.to_string())?;
    let mut points = Vec::with_capacity(verts.extent());
    for i in 1..=verts.extent() {
        if let Ok(shape) = verts.find_key(i)
            && let Ok(v) = martensite_tkbrep::topods::vertex(shape)
            && let Ok(p) = BRepTool::pnt(&v)
        {
            points.push([p.x(), p.y(), p.z()]);
        }
    }
    Ok(points)
}

pub(in super::super) fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(in super::super) fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub(in super::super) fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
use crate::vec3::scale as scale3;

pub(in super::super) fn policy_resolution(policy: PrismResolutionPolicy) -> PrismResolution {
    match policy {
        PrismResolutionPolicy::Fixed(resolution)
        | PrismResolutionPolicy::ModelRelative {
            reference: resolution,
            ..
        } => resolution,
    }
}
