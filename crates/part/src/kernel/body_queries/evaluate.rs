// SPDX-License-Identifier: GPL-2.0-only
//! Batched face evaluation, convexity edges, and transient-key binding (#4217).
use super::{collect_unique_shapes, hex_key, require_finite_point};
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
use martensite_tkmath::gp::Point3;
use oblikovati_api::wire::{
    BindTransientKeyResult, ConvexityEdgesResult, FACE_EVAL_CLOSEST_POINT,
    FACE_EVAL_NORMAL_AT_PARAM, FACE_EVAL_POINT_AT_PARAM, FACE_EVAL_TANGENTS, FaceEvaluateResult,
    TopologyRef,
};

const DOMAIN_CLAMP: f64 = 1e6;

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
    let mut edges = 0_u64;
    let mut vertices = 0_u64;
    for key in solid.subentity_reference_keys(history, document)? {
        if let Ok(env) = ReferenceEnvelope::decode(&key) {
            if env.kind == 2 {
                edges += 1;
            } else if env.kind == 3 {
                vertices += 1;
            }
        }
    }
    let shape = solid.native_shape(history, document)?;
    let shells = collect_unique_shapes(shape, ShapeEnum::Shell, ShapeEnum::Shape)?.len() as u64;
    Ok(TransientKeyOffsets {
        edge_base: faces,
        vertex_base: faces + edges,
        shell_base: faces + edges + vertices,
        wire_base: faces + edges + vertices + shells,
    })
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
        let face = topods::face(&face_shape).map_err(|cause| cause.to_string())?;
        let surf = BRepAdaptorSurface::with_face(&face, true).map_err(|cause| cause.to_string())?;
        let reversed = face_shape.orientation() == Orientation::Reversed;
        let u_min = clamp_domain(
            surf.first_u_parameter()
                .map_err(|cause| cause.to_string())?,
        );
        let u_max = clamp_domain(surf.last_u_parameter().map_err(|cause| cause.to_string())?);
        let v_min = clamp_domain(
            surf.first_v_parameter()
                .map_err(|cause| cause.to_string())?,
        );
        let v_max = clamp_domain(surf.last_v_parameter().map_err(|cause| cause.to_string())?);

        let mut points = Vec::new();
        let mut normals = Vec::new();
        let mut u_tangents = Vec::new();
        let mut v_tangents = Vec::new();
        let mut uvs = Vec::new();

        let effective_mode = if mode.trim().is_empty() {
            FACE_EVAL_POINT_AT_PARAM
        } else {
            mode
        };
        let midpoint = [0.5 * (u_min + u_max), 0.5 * (v_min + v_max)];
        let param_inputs: &[f64] = if inputs.is_empty() { &midpoint } else { inputs };

        match effective_mode {
            FACE_EVAL_POINT_AT_PARAM => {
                for pair in param_inputs.as_chunks::<2>().0 {
                    let pt = surf
                        .value(pair[0], pair[1])
                        .map_err(|cause| format!("faceEvaluate pointAtParam: {cause}"))?;
                    points.extend_from_slice(&[pt.x(), pt.y(), pt.z()]);
                }
            }
            FACE_EVAL_NORMAL_AT_PARAM => {
                for pair in param_inputs.as_chunks::<2>().0 {
                    let (pt, du, dv) = eval_d1(&surf, pair[0], pair[1])?;
                    let n = oriented_unit_normal(du, dv, reversed);
                    points.extend_from_slice(&pt);
                    normals.extend_from_slice(&n);
                }
            }
            FACE_EVAL_TANGENTS => {
                for pair in param_inputs.as_chunks::<2>().0 {
                    let (pt, du, dv) = eval_d1(&surf, pair[0], pair[1])?;
                    points.extend_from_slice(&pt);
                    u_tangents.extend_from_slice(&du);
                    v_tangents.extend_from_slice(&dv);
                }
            }
            FACE_EVAL_CLOSEST_POINT => {
                for &target in inputs.as_chunks::<3>().0 {
                    require_finite_point(target, "input point")?;
                    let (u, v, pt) =
                        project_point_on_surface(&surf, target, [u_min, u_max, v_min, v_max])?;
                    points.extend_from_slice(&pt);
                    uvs.extend_from_slice(&[u, v]);
                }
            }
            other => {
                return Err(format!(
                    "unknown face-evaluate mode {other:?} (want {FACE_EVAL_POINT_AT_PARAM:?}, \
                     {FACE_EVAL_NORMAL_AT_PARAM:?}, {FACE_EVAL_TANGENTS:?} or {FACE_EVAL_CLOSEST_POINT:?})"
                ));
            }
        }

        Ok(FaceEvaluateResult {
            points: (!points.is_empty()).then_some(points),
            normals: (!normals.is_empty()).then_some(normals),
            u_tangents: (!u_tangents.is_empty()).then_some(u_tangents),
            v_tangents: (!v_tangents.is_empty()).then_some(v_tangents),
            u_vs: (!uvs.is_empty()).then_some(uvs),
            curvature: None,
            second_derivatives: None,
            param_range: Some(vec![u_min, v_min, u_max, v_max]),
        })
    }

    /// Classify edges of this body into convex, concave, or tangentially connected sets.
    pub fn body_convexity_edges(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        collection: &str,
    ) -> Result<ConvexityEdgesResult, String> {
        let wanted = match collection {
            "allConvex" => EdgeConvexityKind::Convex,
            "allConcave" => EdgeConvexityKind::Concave,
            "tangentiallyConnected" => EdgeConvexityKind::Tangent,
            other => {
                return Err(format!(
                    "unknown edge collection {other:?} (want allConvex, allConcave or tangentiallyConnected)"
                ));
            }
        };
        let shape = self.native_shape(history, document)?;
        let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape)?;
        let face_edge_sets: Vec<Vec<Shape>> = faces
            .iter()
            .map(|f| collect_unique_shapes(f, ShapeEnum::Edge, ShapeEnum::Shape))
            .collect::<Result<_, _>>()?;

        let mut matched = Vec::new();
        for key in self.subentity_reference_keys(history, document)? {
            let env = ReferenceEnvelope::decode(&key).map_err(|cause| cause.to_string())?;
            if env.kind != 2 {
                continue;
            }
            let edge_shape = self.native_edge(history, document, &key)?;
            let mut adjacent = Vec::new();
            for (fi, f_edges) in face_edge_sets.iter().enumerate() {
                if f_edges.iter().any(|e| e.is_same(edge_shape)) {
                    adjacent.push(&faces[fi]);
                    if adjacent.len() == 2 {
                        break;
                    }
                }
            }
            if adjacent.len() != 2 {
                continue;
            }
            let Some((mid, kind)) = classify_edge_convexity(edge_shape, adjacent[0], adjacent[1])?
            else {
                continue;
            };
            if kind == wanted {
                matched.push(TopologyRef {
                    key: hex_key(&key),
                    point: Some(mid.to_vec()),
                    kind: String::new(),
                });
            }
        }
        Ok(ConvexityEdgesResult {
            edges: (!matched.is_empty()).then_some(matched),
        })
    }

    /// Resolve a 1-based transient key back to its entity kind and persistent reference key.
    pub fn body_bind_transient_key(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        transient_key: u64,
    ) -> Result<BindTransientKeyResult, String> {
        if transient_key == 0 {
            return Ok(BindTransientKeyResult {
                found: false,
                kind: String::new(),
                key: String::new(),
            });
        }
        let face_keys = self.face_keys_in_body_order(history, document)?;
        let f_len = face_keys.len() as u64;
        if transient_key <= f_len {
            return Ok(BindTransientKeyResult {
                found: true,
                kind: "face".into(),
                key: hex_key(&face_keys[(transient_key - 1) as usize]),
            });
        }
        let mut edge_keys = Vec::new();
        let mut vertex_keys = Vec::new();
        for key in self.subentity_reference_keys(history, document)? {
            if let Ok(env) = ReferenceEnvelope::decode(&key) {
                if env.kind == 2 {
                    edge_keys.push(key);
                } else if env.kind == 3 {
                    vertex_keys.push(key);
                }
            }
        }
        let e_end = f_len + edge_keys.len() as u64;
        if transient_key <= e_end {
            return Ok(BindTransientKeyResult {
                found: true,
                kind: "edge".into(),
                key: hex_key(&edge_keys[(transient_key - f_len - 1) as usize]),
            });
        }
        let v_end = e_end + vertex_keys.len() as u64;
        if transient_key <= v_end {
            return Ok(BindTransientKeyResult {
                found: true,
                kind: "vertex".into(),
                key: hex_key(&vertex_keys[(transient_key - e_end - 1) as usize]),
            });
        }
        let shape = self.native_shape(history, document)?;
        let body_key = hex_key(self.body_reference_key(history, document)?);
        let shells = collect_unique_shapes(shape, ShapeEnum::Shell, ShapeEnum::Shape)?;
        let s_end = v_end + shells.len() as u64;
        if transient_key <= s_end {
            let idx = (transient_key - v_end - 1) as usize;
            return Ok(BindTransientKeyResult {
                found: true,
                kind: "shell".into(),
                key: format!("{body_key}:shell:{idx}"),
            });
        }
        let wires = collect_unique_shapes(shape, ShapeEnum::Wire, ShapeEnum::Face)?;
        let w_end = s_end + wires.len() as u64;
        if transient_key <= w_end {
            let idx = (transient_key - s_end - 1) as usize;
            return Ok(BindTransientKeyResult {
                found: true,
                kind: "wire".into(),
                key: format!("{body_key}:wire:{idx}"),
            });
        }
        Ok(BindTransientKeyResult {
            found: false,
            kind: String::new(),
            key: String::new(),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EdgeConvexityKind {
    Convex,
    Concave,
    Tangent,
}

fn classify_edge_convexity(
    edge_shape: &Shape,
    face1: &Shape,
    face2: &Shape,
) -> Result<Option<([f64; 3], EdgeConvexityKind)>, String> {
    let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
    if BRepTool::degenerated(&edge).unwrap_or(false) {
        return Ok(None);
    }
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
    let t0 = curve.first_parameter().map_err(|cause| cause.to_string())?;
    let t1 = curve.last_parameter().map_err(|cause| cause.to_string())?;
    let t_mid = 0.5 * (t0 + t1);
    let mid_p = curve.value(t_mid).map_err(|cause| cause.to_string())?;
    let mid = [mid_p.x(), mid_p.y(), mid_p.z()];

    let (n1, _c1) = face_normal_and_centroid_near(face1, mid)?;
    let (n2, c2) = face_normal_and_centroid_near(face2, mid)?;
    let dot_n = n1[0] * n2[0] + n1[1] * n2[1] + n1[2] * n2[2];
    if dot_n > 1.0 - 1e-4 {
        return Ok(Some((mid, EdgeConvexityKind::Tangent)));
    }
    let to_f2 = [c2[0] - mid[0], c2[1] - mid[1], c2[2] - mid[2]];
    let side = to_f2[0] * n1[0] + to_f2[1] * n1[1] + to_f2[2] * n1[2];
    let kind = if side < -crate::tolerances::CONFUSION_TOL {
        EdgeConvexityKind::Convex
    } else if side > crate::tolerances::CONFUSION_TOL {
        EdgeConvexityKind::Concave
    } else {
        EdgeConvexityKind::Tangent
    };
    Ok(Some((mid, kind)))
}

fn face_normal_and_centroid_near(
    face_shape: &Shape,
    ref_pt: [f64; 3],
) -> Result<([f64; 3], [f64; 3]), String> {
    let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
    let surf = BRepAdaptorSurface::with_face(&face, true).map_err(|cause| cause.to_string())?;
    let u0 = clamp_domain(
        surf.first_u_parameter()
            .map_err(|cause| cause.to_string())?,
    );
    let u1 = clamp_domain(surf.last_u_parameter().map_err(|cause| cause.to_string())?);
    let v0 = clamp_domain(
        surf.first_v_parameter()
            .map_err(|cause| cause.to_string())?,
    );
    let v1 = clamp_domain(surf.last_v_parameter().map_err(|cause| cause.to_string())?);
    let (u, v, _) = project_point_on_surface(&surf, ref_pt, [u0, u1, v0, v1])?;
    let (_, du, dv) = eval_d1(&surf, u, v)?;
    let n = oriented_unit_normal(du, dv, face_shape.orientation() == Orientation::Reversed);
    let c_pt = surf
        .value(0.5 * (u0 + u1), 0.5 * (v0 + v1))
        .map_err(|cause| cause.to_string())?;
    Ok((n, [c_pt.x(), c_pt.y(), c_pt.z()]))
}

type SurfaceD1 = ([f64; 3], [f64; 3], [f64; 3]);

fn eval_d1(surf: &BRepAdaptorSurface, u: f64, v: f64) -> Result<SurfaceD1, String> {
    let d1 = surf
        .d1(u, v)
        .map_err(|cause| format!("surface d1({u}, {v}): {cause}"))?;
    Ok((
        [d1.point.x(), d1.point.y(), d1.point.z()],
        [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()],
        [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()],
    ))
}

fn oriented_unit_normal(du: [f64; 3], dv: [f64; 3], reversed: bool) -> [f64; 3] {
    let nx = du[1] * dv[2] - du[2] * dv[1];
    let ny = du[2] * dv[0] - du[0] * dv[2];
    let nz = du[0] * dv[1] - du[1] * dv[0];
    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return [0.0, 0.0, if reversed { -1.0 } else { 1.0 }];
    }
    let sign = if reversed { -1.0 } else { 1.0 };
    [sign * nx / len, sign * ny / len, sign * nz / len]
}

fn project_point_on_surface(
    surf: &BRepAdaptorSurface,
    target: [f64; 3],
    bounds: [f64; 4],
) -> Result<(f64, f64, [f64; 3]), String> {
    let [u0, u1, v0, v1] = bounds;
    let mut best_u = 0.5 * (u0 + u1);
    let mut best_v = 0.5 * (v0 + v1);
    let mut best_d2 = f64::INFINITY;
    let steps = 8_usize;
    for iu in 0..=steps {
        let u = u0 + (u1 - u0) * (iu as f64 / steps as f64);
        for iv in 0..=steps {
            let v = v0 + (v1 - v0) * (iv as f64 / steps as f64);
            if let Ok(p) = surf.value(u, v) {
                let d2 = dist2([p.x(), p.y(), p.z()], target);
                if d2 < best_d2 {
                    best_d2 = d2;
                    best_u = u;
                    best_v = v;
                }
            }
        }
    }
    let (mut u, mut v) = (best_u, best_v);
    for _ in 0..16 {
        let Ok((p, du, dv)) = eval_d1(surf, u, v) else {
            break;
        };
        let r = [p[0] - target[0], p[1] - target[1], p[2] - target[2]];
        let a00 = dot3(du, du);
        let a01 = dot3(du, dv);
        let a11 = dot3(dv, dv);
        let b0 = -dot3(r, du);
        let b1 = -dot3(r, dv);
        let det = a00 * a11 - a01 * a01;
        if det.abs() <= crate::tolerances::SQUARED_SOLVER_TOL {
            break;
        }
        let step_u = (a11 * b0 - a01 * b1) / det;
        let step_v = (a00 * b1 - a01 * b0) / det;
        let nu = (u + step_u).clamp(u0, u1);
        let nv = (v + step_v).clamp(v0, v1);
        if (nu - u).abs() + (nv - v).abs() < crate::tolerances::STRICT_GEOMETRIC_TOL {
            u = nu;
            v = nv;
            break;
        }
        u = nu;
        v = nv;
    }
    let pt: Point3 = surf.value(u, v).map_err(|cause| cause.to_string())?;
    Ok((u, v, [pt.x(), pt.y(), pt.z()]))
}

fn clamp_domain(v: f64) -> f64 {
    if !v.is_finite() {
        if v.is_sign_negative() {
            -DOMAIN_CLAMP
        } else {
            DOMAIN_CLAMP
        }
    } else {
        v.clamp(-DOMAIN_CLAMP, DOMAIN_CLAMP)
    }
}

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

use crate::vec3::dot as dot3;
