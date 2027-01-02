// SPDX-License-Identifier: GPL-2.0-only
//! Batched face evaluation, convexity edges, and transient-key binding (#4217).
use super::evaluate_helpers::{
    clamped_surface_bounds, eval_d1, eval_face_mode, oriented_unit_normal, project_point_on_surface,
};
use super::{collect_unique_shapes, hex_key};
use crate::kernel::NamedSolid;
use crate::{
    history::DocumentEditHistory,
    identity::{DocumentGuid, ReferenceEnvelope},
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods::{self, Shape},
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::{Orientation, ShapeEnum},
};
use oblikovati_api::wire::{
    BindTransientKeyResult, ConvexityEdgesResult, FACE_EVAL_POINT_AT_PARAM, FaceEvaluateResult,
    TopologyRef,
};

/// Disjoint 1-based transient key offsets for a body's entities.
pub(crate) struct TransientKeyOffsets {
    pub(crate) edge_base: u64,
    pub(crate) vertex_base: u64,
    pub(crate) shell_base: u64,
    pub(crate) wire_base: u64,
}

pub(crate) fn transient_key_offsets(
    solid: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<TransientKeyOffsets, String> {
    let faces = solid.face_keys_in_body_order(history, document)?.len() as u64;
    let keys = solid.subentity_reference_keys(history, document)?;
    let (edges, vertices) = (
        count_subentity_kind(&keys, 2),
        count_subentity_kind(&keys, 3),
    );
    let shape = solid.native_shape(history, document)?;
    let shells = collect_unique_shapes(shape, ShapeEnum::Shell, ShapeEnum::Shape)?.len() as u64;
    Ok(TransientKeyOffsets {
        edge_base: faces,
        vertex_base: faces + edges,
        shell_base: faces + edges + vertices,
        wire_base: faces + edges + vertices + shells,
    })
}

fn count_subentity_kind(keys: &[Vec<u8>], kind: u32) -> u64 {
    keys.iter()
        .filter(|b| ReferenceEnvelope::decode(b).is_ok_and(|e| e.kind == kind))
        .count() as u64
}

impl NamedSolid {
    /// Resolve a 0-based face index, in body order, to its hex-encoded persistent reference key.
    pub fn face_wire_key_at(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_index: usize,
    ) -> Result<String, String> {
        let keys = self.face_keys_in_body_order(history, document)?;
        let key = keys.get(face_index).ok_or_else(|| {
            format!(
                "faceIndex {face_index}: expected an index in 0..{}",
                keys.len()
            )
        })?;
        Ok(hex_key(key))
    }

    /// Batched surface evaluation on one face addressed by its reference key.
    pub fn body_face_evaluate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &str,
        mode: &str,
        inputs: &[f64],
    ) -> Result<FaceEvaluateResult, String> {
        let face_shape = self.resolve_face_by_wire_key(history, document, face_key)?;
        let (surf, reversed, bounds) = face_surface_and_bounds(&face_shape)?;
        let effective = if mode.trim().is_empty() {
            FACE_EVAL_POINT_AT_PARAM
        } else {
            mode
        };
        let midpoint = [0.5 * (bounds[0] + bounds[1]), 0.5 * (bounds[2] + bounds[3])];
        let param_inputs = if inputs.is_empty() { &midpoint } else { inputs };
        eval_face_mode(&surf, reversed, effective, param_inputs, inputs, bounds)
    }

    /// Classify edges of this body into convex, concave, or tangentially connected sets.
    pub fn body_convexity_edges(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        collection: &str,
    ) -> Result<ConvexityEdgesResult, String> {
        let wanted = parse_convexity_collection(collection)?;
        let (faces, edge_sets) = collect_face_edge_sets(self.native_shape(history, document)?)?;
        let ctx = ConvexityCtx {
            history,
            document,
            wanted,
            faces: &faces,
            edge_sets: &edge_sets,
        };
        let matched = self.collect_matching_convexity_edges(&ctx)?;
        Ok(ConvexityEdgesResult {
            edges: (!matched.is_empty()).then_some(matched),
        })
    }

    fn collect_matching_convexity_edges(
        &self,
        ctx: &ConvexityCtx<'_>,
    ) -> Result<Vec<TopologyRef>, String> {
        let mut matched = Vec::new();
        for key in self.subentity_reference_keys(ctx.history, ctx.document)? {
            if let Some(item) = self.match_convexity_edge(ctx, &key)? {
                matched.push(item);
            }
        }
        Ok(matched)
    }

    fn match_convexity_edge(
        &self,
        ctx: &ConvexityCtx<'_>,
        key: &[u8],
    ) -> Result<Option<TopologyRef>, String> {
        if !is_edge_subentity_key(key)? {
            return Ok(None);
        }
        let edge = self.native_edge(ctx.history, ctx.document, key)?;
        let Some((f1, f2)) = two_adjacent_faces(edge, ctx.faces, ctx.edge_sets) else {
            return Ok(None);
        };
        let Some((mid, kind)) = classify_edge_convexity(edge, f1, f2)? else {
            return Ok(None);
        };
        Ok((kind == ctx.wanted).then(|| topology_ref(key, mid)))
    }

    /// Resolve a 1-based transient key back to its entity kind and persistent reference key.
    pub fn body_bind_transient_key(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        transient_key: u64,
    ) -> Result<BindTransientKeyResult, String> {
        if transient_key == 0 {
            return Ok(not_found_transient_key());
        }
        let face_keys = self.face_keys_in_body_order(history, document)?;
        if let Some(key) = face_keys.get(transient_key.wrapping_sub(1) as usize) {
            return Ok(found_transient_key("face", hex_key(key)));
        }
        let f_len = face_keys.len() as u64;
        let (sub_hit, v_end) = self.bind_subentity_key(history, document, transient_key, f_len)?;
        match sub_hit {
            Some(hit) => Ok(hit),
            None => self.bind_shell_or_wire_key(history, document, transient_key, v_end),
        }
    }

    fn bind_subentity_key(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tk: u64,
        f_len: u64,
    ) -> Result<(Option<BindTransientKeyResult>, u64), String> {
        let (edges, verts) =
            partition_subentity_keys(self.subentity_reference_keys(history, document)?);
        let e_end = f_len + edges.len() as u64;
        if let Some(hit) = bind_key_slice("edge", &edges, tk, f_len) {
            return Ok((Some(hit), e_end));
        }
        let v_end = e_end + verts.len() as u64;
        Ok((bind_key_slice("vertex", &verts, tk, e_end), v_end))
    }

    fn bind_shell_or_wire_key(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tk: u64,
        v_end: u64,
    ) -> Result<BindTransientKeyResult, String> {
        let shape = self.native_shape(history, document)?;
        let body_key = hex_key(self.body_reference_key(history, document)?);
        let s_count =
            collect_unique_shapes(shape, ShapeEnum::Shell, ShapeEnum::Shape)?.len() as u64;
        if let Some(hit) = bind_indexed_entity(&body_key, "shell", tk, v_end, s_count) {
            return Ok(hit);
        }
        let w_count = collect_unique_shapes(shape, ShapeEnum::Wire, ShapeEnum::Face)?.len() as u64;
        Ok(
            bind_indexed_entity(&body_key, "wire", tk, v_end + s_count, w_count)
                .unwrap_or_else(not_found_transient_key),
        )
    }
}

struct ConvexityCtx<'a> {
    history: &'a DocumentEditHistory,
    document: DocumentGuid,
    wanted: EdgeConvexityKind,
    faces: &'a [Shape],
    edge_sets: &'a [Vec<Shape>],
}

fn face_surface_and_bounds(
    face_shape: &Shape,
) -> Result<(BRepAdaptorSurface, bool, [f64; 4]), String> {
    let face = topods::face(face_shape).map_err(|c| c.to_string())?;
    let surf = BRepAdaptorSurface::with_face(&face, true).map_err(|c| c.to_string())?;
    let reversed = face_shape.orientation() == Orientation::Reversed;
    let bounds = clamped_surface_bounds(&surf)?;
    Ok((surf, reversed, bounds))
}

fn is_edge_subentity_key(key: &[u8]) -> Result<bool, String> {
    Ok(ReferenceEnvelope::decode(key)
        .map_err(|c| c.to_string())?
        .kind
        == 2)
}

fn topology_ref(key: &[u8], mid: [f64; 3]) -> TopologyRef {
    TopologyRef {
        key: hex_key(key),
        point: Some(mid.to_vec()),
        kind: String::new(),
    }
}

fn bind_key_slice(
    kind: &str,
    keys: &[Vec<u8>],
    tk: u64,
    base: u64,
) -> Option<BindTransientKeyResult> {
    (tk <= base + keys.len() as u64)
        .then(|| found_transient_key(kind, hex_key(&keys[(tk - base - 1) as usize])))
}

fn bind_indexed_entity(
    body_key: &str,
    kind: &str,
    tk: u64,
    base: u64,
    count: u64,
) -> Option<BindTransientKeyResult> {
    (tk <= base + count).then(|| {
        let idx = (tk - base - 1) as usize;
        found_transient_key(kind, format!("{body_key}:{kind}:{idx}"))
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EdgeConvexityKind {
    Convex,
    Concave,
    Tangent,
}

fn parse_convexity_collection(collection: &str) -> Result<EdgeConvexityKind, String> {
    match collection {
        "allConvex" => Ok(EdgeConvexityKind::Convex),
        "allConcave" => Ok(EdgeConvexityKind::Concave),
        "tangentiallyConnected" => Ok(EdgeConvexityKind::Tangent),
        other => Err(format!(
            "unknown edge collection {other:?} (want allConvex, allConcave or tangentiallyConnected)"
        )),
    }
}

fn collect_face_edge_sets(shape: &Shape) -> Result<(Vec<Shape>, Vec<Vec<Shape>>), String> {
    let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;
    let face_edge_sets = faces
        .iter()
        .map(|f| collect_unique_shapes(f, ShapeEnum::Edge, ShapeEnum::Shape))
        .collect::<Result<_, _>>()?;
    Ok((faces, face_edge_sets))
}

fn two_adjacent_faces<'a>(
    edge_shape: &Shape,
    faces: &'a [Shape],
    face_edge_sets: &[Vec<Shape>],
) -> Option<(&'a Shape, &'a Shape)> {
    let mut iter = face_edge_sets
        .iter()
        .enumerate()
        .filter(|(_, edges)| edges.iter().any(|e| e.is_same(edge_shape)))
        .map(|(fi, _)| &faces[fi]);
    Some((iter.next()?, iter.next()?))
}

fn partition_subentity_keys(keys: Vec<Vec<u8>>) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let (mut edges, mut vertices) = (Vec::new(), Vec::new());
    for key in keys {
        if let Ok(env) = ReferenceEnvelope::decode(&key) {
            if env.kind == 2 {
                edges.push(key);
            } else if env.kind == 3 {
                vertices.push(key);
            }
        }
    }
    (edges, vertices)
}

fn found_transient_key(kind: &str, key: String) -> BindTransientKeyResult {
    BindTransientKeyResult {
        found: true,
        kind: kind.into(),
        key,
    }
}

fn not_found_transient_key() -> BindTransientKeyResult {
    BindTransientKeyResult {
        found: false,
        kind: String::new(),
        key: String::new(),
    }
}

fn classify_edge_convexity(
    edge_shape: &Shape,
    face1: &Shape,
    face2: &Shape,
) -> Result<Option<([f64; 3], EdgeConvexityKind)>, String> {
    let Some(mid) = edge_midpoint(edge_shape)? else {
        return Ok(None);
    };
    let (n1, _) = face_normal_and_centroid_near(face1, mid)?;
    let (n2, c2) = face_normal_and_centroid_near(face2, mid)?;
    if n1[0] * n2[0] + n1[1] * n2[1] + n1[2] * n2[2] > 1.0 - 1e-4 {
        return Ok(Some((mid, EdgeConvexityKind::Tangent)));
    }
    let side = (c2[0] - mid[0]) * n1[0] + (c2[1] - mid[1]) * n1[1] + (c2[2] - mid[2]) * n1[2];
    Ok(Some((mid, convexity_from_side(side))))
}

fn convexity_from_side(side: f64) -> EdgeConvexityKind {
    let tol = crate::tolerances::CONFUSION_TOL;
    if side < -tol {
        EdgeConvexityKind::Convex
    } else if side > tol {
        EdgeConvexityKind::Concave
    } else {
        EdgeConvexityKind::Tangent
    }
}

fn edge_midpoint(edge_shape: &Shape) -> Result<Option<[f64; 3]>, String> {
    let edge = topods::edge(edge_shape).map_err(|c| c.to_string())?;
    if BRepTool::degenerated(&edge).unwrap_or(false) {
        return Ok(None);
    }
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|c| c.to_string())?;
    let t0 = curve.first_parameter().map_err(|c| c.to_string())?;
    let t1 = curve.last_parameter().map_err(|c| c.to_string())?;
    let mid_p = curve.value(0.5 * (t0 + t1)).map_err(|c| c.to_string())?;
    Ok(Some([mid_p.x(), mid_p.y(), mid_p.z()]))
}

fn face_normal_and_centroid_near(
    face_shape: &Shape,
    ref_pt: [f64; 3],
) -> Result<([f64; 3], [f64; 3]), String> {
    let face = topods::face(face_shape).map_err(|c| c.to_string())?;
    let surf = BRepAdaptorSurface::with_face(&face, true).map_err(|c| c.to_string())?;
    let bounds = clamped_surface_bounds(&surf)?;
    let (u, v, _) = project_point_on_surface(&surf, ref_pt, bounds)?;
    let (_, du, dv) = eval_d1(&surf, u, v)?;
    let n = oriented_unit_normal(du, dv, face_shape.orientation() == Orientation::Reversed);
    let c_pt = surf
        .value(0.5 * (bounds[0] + bounds[1]), 0.5 * (bounds[2] + bounds[3]))
        .map_err(|c| c.to_string())?;
    Ok((n, [c_pt.x(), c_pt.y(), c_pt.z()]))
}
