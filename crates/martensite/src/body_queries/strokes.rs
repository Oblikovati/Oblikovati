// SPDX-License-Identifier: GPL-2.0-only
//! Wireframe stroke sampling and single-face tessellation queries (#4217).
use super::{collect_unique_shapes, extract_facets};
use crate::{NamedSolid, checked_shape};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorCurve,
    topods::{self, Shape},
};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dCurve,
    top_abs::{Orientation, ShapeEnum},
};
use martensite_tkgeombase::gcpnts::QuasiUniformDeflection;
use martensite_tkmath::geom_abs;
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use oblikovati_api::wire::{FacetSetResult, StrokeSetResult};
use oblikovati_model::{history::DocumentEditHistory, identity::DocumentGuid};

const MAX_STROKE_POINTS: u32 = 4096;

impl NamedSolid {
    /// Sample every unique edge of this body into wireframe polylines within `tolerance`.
    pub fn body_calculate_strokes(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tolerance: f64,
    ) -> Result<StrokeSetResult, String> {
        let shape = self.native_shape(history, document)?;
        sample_shape_strokes(shape, tolerance)
    }

    /// Tessellate one face addressed by its reference key.
    pub fn face_calculate_facets(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &str,
        tolerance: f64,
    ) -> Result<FacetSetResult, String> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(format!(
                "facet tolerance {tolerance}: expected a finite positive length"
            ));
        }
        let face_shape = self.resolve_face_by_wire_key(history, document, face_key)?;
        let mut copier = checked_shape::copy_shape(face_shape, "face.calculateFacets")
            .map_err(|cause| cause.to_string())?;
        let copied = copier.shape().map_err(|cause| cause.to_string())?.clone();
        let mesher = BRepMeshIncrementalMesh::with_shape(&copied, tolerance, false, 0.5, false)
            .map_err(|cause| format!("face calculateFacets: {cause}"))?;
        if !mesher.is_done() {
            return Err("face calculateFacets: meshing did not complete".into());
        }
        extract_facets(&copied, false)
    }

    /// Sample all edges of one face addressed by its reference key into wireframe polylines.
    pub fn face_calculate_strokes(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &str,
        tolerance: f64,
    ) -> Result<StrokeSetResult, String> {
        let face_shape = self.resolve_face_by_wire_key(history, document, face_key)?;
        sample_shape_strokes(face_shape, tolerance)
    }

    pub(crate) fn resolve_face_by_wire_key<'a>(
        &'a self,
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        face_key: &str,
    ) -> Result<&'a Shape, String> {
        if let Ok(bytes) = decode_hex_key(face_key)
            && let Ok(face) = self.native_face(history, document, &bytes)
        {
            return Ok(face);
        }
        self.native_face(history, document, face_key.as_bytes())
            .map_err(|_| format!("no face with key {face_key:?} on body"))
    }
}

pub(crate) fn sample_shape_strokes(
    shape: &Shape,
    tolerance: f64,
) -> Result<StrokeSetResult, String> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(format!(
            "stroke tolerance {tolerance}: expected a finite positive length"
        ));
    }
    let edges = collect_unique_shapes(shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
    let mut coords = Vec::new();
    let mut lengths = Vec::with_capacity(edges.len());
    let mut total_verts = 0_i64;
    for edge_shape in &edges {
        let pts = sample_edge_polyline(edge_shape, tolerance)?;
        if pts.is_empty() {
            continue;
        }
        lengths.push(pts.len() as i64);
        total_verts += pts.len() as i64;
        for pt in pts {
            coords.extend_from_slice(&pt);
        }
    }
    Ok(StrokeSetResult {
        vertex_count: total_verts,
        vertex_coordinates: (!coords.is_empty()).then_some(coords),
        polyline_count: lengths.len() as i64,
        polyline_lengths: (!lengths.is_empty()).then_some(lengths),
    })
}

pub(crate) fn sample_edge_polyline(
    edge_shape: &Shape,
    tolerance: f64,
) -> Result<Vec<[f64; 3]>, String> {
    let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
    if BRepTool::degenerated(&edge).unwrap_or(false) {
        return Ok(Vec::new());
    }
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
    let t0 = curve.first_parameter().map_err(|cause| cause.to_string())?;
    let t1 = curve.last_parameter().map_err(|cause| cause.to_string())?;
    if !t0.is_finite() || !t1.is_finite() || (t1 - t0).abs() <= 1e-12 {
        return Ok(Vec::new());
    }
    let mut pts = Vec::new();
    if let Ok(sampling) = QuasiUniformDeflection::with_range(
        &curve as &dyn Adaptor3dCurve,
        tolerance,
        t0,
        t1,
        geom_abs::Shape::C1,
    ) && let Ok(count) = sampling.nb_points()
        && (2..=MAX_STROKE_POINTS as i32).contains(&count)
    {
        for i in 1..=count {
            if let Ok(u) = sampling.parameter(i)
                && let Ok(p) = curve.value(u)
            {
                pts.push([p.x(), p.y(), p.z()]);
            }
        }
    }
    if pts.len() < 2 {
        pts.clear();
        let steps = 8_usize;
        for i in 0..=steps {
            let u = t0 + (t1 - t0) * (i as f64 / steps as f64);
            let p = curve.value(u).map_err(|cause| cause.to_string())?;
            pts.push([p.x(), p.y(), p.z()]);
        }
    }
    if edge_shape.orientation() == Orientation::Reversed {
        pts.reverse();
    }
    Ok(pts)
}

pub(crate) fn decode_hex_key(raw: &str) -> Result<Vec<u8>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.len().is_multiple_of(2) {
        return Err("expected even-length hex key".into());
    }
    let mut bytes = Vec::with_capacity(trimmed.len() / 2);
    for pair in trimmed.as_bytes().as_chunks::<2>().0 {
        let text = std::str::from_utf8(pair).map_err(|_| "expected hex ASCII".to_string())?;
        let byte = u8::from_str_radix(text, 16).map_err(|_| "expected hex digits".to_string())?;
        bytes.push(byte);
    }
    Ok(bytes)
}
