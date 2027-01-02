// SPDX-License-Identifier: GPL-2.0-only
//! Diagnostic formatting for failing face-draft topology entities (#3918).
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::{self, Explorer},
    topods::{self, Shape},
    toptools::IndexedDataMapOfShapeListOfShape,
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIDraftAngle;

pub(super) fn format_face_key_label(key: &[u8], sources: &[(Vec<u8>, Shape)]) -> String {
    if let Some((idx, (_, shape))) = sources
        .iter()
        .enumerate()
        .find(|(_, (name, _))| name.as_slice() == key)
    {
        format!("face#{idx} at {}", shape_midpoint_mm(shape))
    } else {
        format!("unmatched face key ({} bytes)", key.len())
    }
}

pub(super) fn describe_problematic_shape(
    maker: &BRepOffsetAPIDraftAngle,
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
) -> String {
    let Ok(bad) = maker.problematic_shape() else {
        return "problematic shape unavailable".into();
    };
    if bad.is_null() {
        return "no problematic shape reported".into();
    }
    match bad.shape_type() {
        Ok(ShapeEnum::Face) => describe_bad_face(&bad, sources),
        Ok(ShapeEnum::Edge) => describe_bad_edge(&bad, body, sources),
        Ok(ShapeEnum::Vertex) => describe_bad_vertex(&bad, body, sources),
        other => describe_other_bad_shape(body, &bad, &format!("{other:?}")),
    }
}

fn describe_other_bad_shape(body: &Shape, bad: &Shape, label: &str) -> String {
    let _ = Explorer::new(body, ShapeEnum::Face, ShapeEnum::Shape);
    format!("failing {label} at {}", shape_midpoint_mm(bad))
}

fn describe_bad_face(bad: &Shape, sources: &[(Vec<u8>, Shape)]) -> String {
    format!(
        "failing face {} at {}",
        matching_source_label(bad, sources),
        shape_midpoint_mm(bad)
    )
}

fn describe_bad_edge(bad: &Shape, body: &Shape, sources: &[(Vec<u8>, Shape)]) -> String {
    let adjacent = adjacent_face_labels(body, ShapeEnum::Edge, bad, sources);
    let endpoints = edge_endpoints_mm(bad).unwrap_or_else(|| shape_midpoint_mm(bad));
    format!("failing edge {endpoints} between faces [{adjacent}]")
}

fn describe_bad_vertex(bad: &Shape, body: &Shape, sources: &[(Vec<u8>, Shape)]) -> String {
    let pos = vertex_pos_mm(bad).unwrap_or_else(|| "unknown".to_string());
    let adjacent = adjacent_face_labels(body, ShapeEnum::Vertex, bad, sources);
    format!("failing vertex at {pos} on faces [{adjacent}]")
}

fn adjacent_face_labels(
    body: &Shape,
    kind: ShapeEnum,
    bad: &Shape,
    sources: &[(Vec<u8>, Shape)],
) -> String {
    let mut map = IndexedDataMapOfShapeListOfShape::default();
    if topexp::map_shapes_and_ancestors(body, kind, ShapeEnum::Face, &mut map).is_err() {
        return "unknown".into();
    }
    let Ok(faces) = map.find_from_key(bad) else {
        return "unknown".into();
    };
    faces
        .iter()
        .map(|f| matching_source_label(f, sources))
        .collect::<Vec<_>>()
        .join(" / ")
}

fn edge_endpoints_mm(bad: &Shape) -> Option<String> {
    let edge = topods::edge(bad).ok()?;
    let (v1, v2) = topexp::vertices(&edge, false);
    let (p1, p2) = (BRepTool::pnt(&v1).ok()?, BRepTool::pnt(&v2).ok()?);
    Some(format!(
        "({:.2}, {:.2}, {:.2})->({:.2}, {:.2}, {:.2}) mm",
        p1.x() * 10.0,
        p1.y() * 10.0,
        p1.z() * 10.0,
        p2.x() * 10.0,
        p2.y() * 10.0,
        p2.z() * 10.0
    ))
}

fn vertex_pos_mm(bad: &Shape) -> Option<String> {
    let v = topods::vertex(bad).ok()?;
    let p = BRepTool::pnt(&v).ok()?;
    Some(format!(
        "({:.2}, {:.2}, {:.2}) mm",
        p.x() * 10.0,
        p.y() * 10.0,
        p.z() * 10.0
    ))
}

fn matching_source_label(shape: &Shape, sources: &[(Vec<u8>, Shape)]) -> String {
    if let Some((idx, (name, _))) = sources
        .iter()
        .enumerate()
        .find(|(_, (_, src))| src.is_same(shape))
    {
        let center = shape_midpoint_mm(shape);
        format!("face#{idx} ({} bytes, center {center})", name.len())
    } else {
        format!("unnamed face (center {})", shape_midpoint_mm(shape))
    }
}

fn shape_midpoint_mm(shape: &Shape) -> String {
    if let Ok(center) = super::super::super::bounds::shape_bounds_center(shape) {
        return format!(
            "({:.2}, {:.2}, {:.2}) mm",
            center[0] * 10.0,
            center[1] * 10.0,
            center[2] * 10.0
        );
    }
    "unknown".to_string()
}
