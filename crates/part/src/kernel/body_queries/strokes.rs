// SPDX-License-Identifier: GPL-2.0-only
//! Wireframe stroke sampling and single-face tessellation queries (#4217).
use super::{collect_unique_shapes, facets};
use crate::kernel::NamedSolid;
use crate::{history::DocumentEditHistory, identity::DocumentGuid};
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
use oblikovati_api::wire::{FacetSetResult, StrokeSetResult};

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
        let face = self.resolve_face_by_wire_key(history, document, face_key)?;
        facets::tessellate_shape(
            &face,
            tolerance,
            false,
            false,
            "face.calculateFacets",
            "face calculateFacets",
        )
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
        sample_shape_strokes(&face_shape, tolerance)
    }

    /// Find a face by its wire key, with the orientation that it has in the body.
    pub(crate) fn resolve_face_by_wire_key(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &str,
    ) -> Result<Shape, String> {
        if let Ok(bytes) = decode_hex_key(face_key)
            && let Ok(face) = self.face_as_used(history, document, &bytes)
        {
            return Ok(face);
        }
        self.face_as_used(history, document, face_key.as_bytes())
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
    let (coords, lengths, total_verts) = collect_edge_stroke_buffers(&edges, tolerance)?;
    Ok(StrokeSetResult {
        vertex_count: total_verts,
        vertex_coordinates: (!coords.is_empty()).then_some(coords),
        polyline_count: lengths.len() as i64,
        polyline_lengths: (!lengths.is_empty()).then_some(lengths),
    })
}

fn collect_edge_stroke_buffers(
    edges: &[Shape],
    tolerance: f64,
) -> Result<(Vec<f64>, Vec<i64>, i64), String> {
    let (mut coords, mut lengths, mut total) = (Vec::new(), Vec::with_capacity(edges.len()), 0_i64);
    for edge_shape in edges {
        let pts = sample_edge_polyline(edge_shape, tolerance)?;
        if !pts.is_empty() {
            let n = pts.len() as i64;
            lengths.push(n);
            total += n;
            pts.into_iter().for_each(|pt| coords.extend_from_slice(&pt));
        }
    }
    Ok((coords, lengths, total))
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
    if !t0.is_finite() || !t1.is_finite() || (t1 - t0).abs() <= crate::tolerances::SINGULARITY_TOL {
        return Ok(Vec::new());
    }
    let mut pts = sample_curve_points(&curve, t0, t1, tolerance)?;
    if edge_shape.orientation() == Orientation::Reversed {
        pts.reverse();
    }
    Ok(pts)
}

fn sample_curve_points(
    curve: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
    tolerance: f64,
) -> Result<Vec<[f64; 3]>, String> {
    if matches!(curve.get_type(), Ok(geom_abs::CurveType::Line)) {
        return Ok(vec![eval_pt(curve, t0)?, eval_pt(curve, t1)?]);
    }
    let pts = sample_quasi_uniform(curve, t0, t1, tolerance);
    if pts.len() >= 3 {
        Ok(pts)
    } else {
        adaptive_subdivide_curve(curve, t0, t1, tolerance)
    }
}

fn sample_quasi_uniform(
    curve: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
    tolerance: f64,
) -> Vec<[f64; 3]> {
    let Ok(sampling) = QuasiUniformDeflection::with_range(
        curve as &dyn Adaptor3dCurve,
        tolerance,
        t0,
        t1,
        geom_abs::Shape::C1,
    ) else {
        return Vec::new();
    };
    collect_quasi_uniform_points(curve, &sampling)
}

fn collect_quasi_uniform_points(
    curve: &BRepAdaptorCurve,
    sampling: &QuasiUniformDeflection,
) -> Vec<[f64; 3]> {
    let Ok(count) = sampling.nb_points() else {
        return Vec::new();
    };
    if !(3..=MAX_STROKE_POINTS as i32).contains(&count) {
        return Vec::new();
    }
    let mut pts = Vec::new();
    for i in 1..=count {
        if let Ok(u) = sampling.parameter(i)
            && let Ok(p) = curve.value(u)
        {
            pts.push([p.x(), p.y(), p.z()]);
        }
    }
    pts
}

struct SubdivSpan {
    ta: f64,
    pa: [f64; 3],
    tb: f64,
    pb: [f64; 3],
    depth: u8,
}

impl SubdivSpan {
    fn root(curve: &BRepAdaptorCurve, ta: f64, tb: f64) -> Result<Self, String> {
        Ok(Self {
            ta,
            pa: eval_pt(curve, ta)?,
            tb,
            pb: eval_pt(curve, tb)?,
            depth: 0,
        })
    }

    fn split(self, tm: f64, pm: [f64; 3]) -> [Self; 2] {
        let depth = self.depth + 1;
        let right = Self {
            ta: tm,
            pa: pm,
            tb: self.tb,
            pb: self.pb,
            depth,
        };
        let left = Self {
            ta: self.ta,
            pa: self.pa,
            tb: tm,
            pb: pm,
            depth,
        };
        [right, left]
    }
}

fn adaptive_subdivide_curve(
    curve: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
    tolerance: f64,
) -> Result<Vec<[f64; 3]>, String> {
    let params: Vec<f64> = (0..=8).map(|i| t0 + (t1 - t0) * (i as f64 / 8.0)).collect();
    let tol_sq = tolerance * tolerance;
    let (mut out, mut stack) = (Vec::with_capacity(9), Vec::new());
    out.push(eval_pt(curve, params[0])?);
    for pair in params.windows(2) {
        stack.push(SubdivSpan::root(curve, pair[0], pair[1])?);
        drain_subdiv_stack(curve, tol_sq, &mut out, &mut stack)?;
    }
    Ok(out)
}

fn drain_subdiv_stack(
    curve: &BRepAdaptorCurve,
    tol_sq: f64,
    out: &mut Vec<[f64; 3]>,
    stack: &mut Vec<SubdivSpan>,
) -> Result<(), String> {
    while let Some(span) = stack.pop() {
        step_subdiv_span(curve, span, tol_sq, out, stack)?;
    }
    Ok(())
}

fn step_subdiv_span(
    curve: &BRepAdaptorCurve,
    span: SubdivSpan,
    tol_sq: f64,
    out: &mut Vec<[f64; 3]>,
    stack: &mut Vec<SubdivSpan>,
) -> Result<(), String> {
    if span.depth >= 10 || out.len() + stack.len() + 2 >= MAX_STROKE_POINTS as usize {
        out.push(span.pb);
        return Ok(());
    }
    let tm = 0.5 * (span.ta + span.tb);
    let pm = eval_pt(curve, tm)?;
    if point_to_segment_dist_sq(pm, span.pa, span.pb) > tol_sq {
        stack.extend(span.split(tm, pm));
    } else {
        out.push(span.pb);
    }
    Ok(())
}

fn eval_pt(curve: &BRepAdaptorCurve, u: f64) -> Result<[f64; 3], String> {
    let p = curve.value(u).map_err(|cause| cause.to_string())?;
    Ok([p.x(), p.y(), p.z()])
}

fn point_to_segment_dist_sq(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let ab_len_sq = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    let t = if ab_len_sq <= crate::tolerances::SQUARED_PARAMETRIC_TOL {
        0.0
    } else {
        ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / ab_len_sq).clamp(0.0, 1.0)
    };
    let dx = p[0] - (a[0] + t * ab[0]);
    let dy = p[1] - (a[1] + t * ab[1]);
    let dz = p[2] - (a[2] + t * ab[2]);
    dx * dx + dy * dy + dz * dz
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
