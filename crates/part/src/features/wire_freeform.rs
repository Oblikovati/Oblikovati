// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `freeform.*` wire handlers (`setLevel`, `moveVertices`, `creaseEdges`, `getCage`, `convertToNurbs`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        freeform::{
            FreeformBoxDirection, FreeformCylinderDirection, FreeformDefinition, FreeformPrimitive,
        },
        non_parametric_base::{
            BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
            BsplinePoint3, BsplineSurfaceModel, NonParametricBaseDefinition,
            NonParametricBaseOutputType,
        },
        part::PartFeatureDefinition,
    },
    features::{
        wire::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use std::{collections::BTreeMap, f64::consts::TAU};

/// Per-feature freeform subdivision cage edits owned by [`PartDocument`].
#[derive(Clone, Debug, Default)]
pub(crate) struct FreeformCageState {
    pub(crate) level: i64,
    pub(crate) vertex_offsets: BTreeMap<i64, [f64; 3]>,
    pub(crate) edge_creases: BTreeMap<[i64; 2], f64>,
}

pub(crate) fn try_dispatch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_FREEFORM_SET_LEVEL => handle_set_level(doc, json),
        METHOD_FREEFORM_MOVE_VERTICES => handle_move_vertices(doc, json),
        METHOD_FREEFORM_CREASE_EDGES => handle_crease_edges(doc, json),
        METHOD_FREEFORM_GET_CAGE => handle_get_cage(doc, json),
        METHOD_FREEFORM_CONVERT_TO_NURBS => handle_convert_to_nurbs(doc, eval, json),
        _ => return None,
    })
}

fn handle_set_level(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: SetFreeformLevelArgs = decode_json(METHOD_FREEFORM_SET_LEVEL, json)?;
    let (detail, _) = resolve_freeform(doc, args.id, METHOD_FREEFORM_SET_LEVEL)?;
    if !(0..=6).contains(&args.level) {
        return Err(wire_err(
            METHOD_FREEFORM_SET_LEVEL,
            format!("level in 0..=6, got {}", args.level),
        ));
    }
    doc.freeform_cages_mut().entry(args.id).or_default().level = args.level;
    encode_json(&FeatureDetailResult { feature: detail })
}

fn handle_move_vertices(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: MoveFreeformVerticesArgs = decode_json(METHOD_FREEFORM_MOVE_VERTICES, json)?;
    let (detail, count) = resolve_freeform(doc, args.id, METHOD_FREEFORM_MOVE_VERTICES)?;
    let verts = args.vertices.unwrap_or_default();
    check_indices(count, &verts, METHOD_FREEFORM_MOVE_VERTICES)?;
    let state = doc.freeform_cages_mut().entry(args.id).or_default();
    for v in verts {
        let entry = state.vertex_offsets.entry(v).or_insert([0.0; 3]);
        entry[0] += args.translation[0];
        entry[1] += args.translation[1];
        entry[2] += args.translation[2];
    }
    encode_json(&FeatureDetailResult { feature: detail })
}

fn handle_crease_edges(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: CreaseFreeformEdgesArgs = decode_json(METHOD_FREEFORM_CREASE_EDGES, json)?;
    let (detail, count) = resolve_freeform(doc, args.id, METHOD_FREEFORM_CREASE_EDGES)?;
    if !args.sharpness.is_finite() || !(0.0..=1.0).contains(&args.sharpness) {
        return Err(wire_err(
            METHOD_FREEFORM_CREASE_EDGES,
            format!("sharpness in 0..=1, got {}", args.sharpness),
        ));
    }
    let edges = args.edges.unwrap_or_default();
    if edges.is_empty() {
        return Err(wire_err(METHOD_FREEFORM_CREASE_EDGES, "at least one edge"));
    }
    for e in &edges {
        check_indices(count, e, METHOD_FREEFORM_CREASE_EDGES)?;
    }
    let state = doc.freeform_cages_mut().entry(args.id).or_default();
    for e in edges {
        let canon = if e[0] <= e[1] { e } else { [e[1], e[0]] };
        state.edge_creases.insert(canon, args.sharpness);
    }
    encode_json(&FeatureDetailResult { feature: detail })
}

fn handle_get_cage(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: FreeformGetCageArgs = decode_json(METHOD_FREEFORM_GET_CAGE, json)?;
    let def = resolve_def(doc, args.id, METHOD_FREEFORM_GET_CAGE)?;
    let (mut vertices, faces) = build_cage_geometry(&def);
    let mut creased_edges = Vec::new();
    let state = doc.freeform_cages().get(&args.id);
    let level = state.map(|s| s.level).unwrap_or(0);
    if let Some(st) = state {
        for (&idx, &delta) in &st.vertex_offsets {
            if let Ok(u) = usize::try_from(idx)
                && let Some(v) = vertices.get_mut(u)
            {
                v[0] += delta[0];
                v[1] += delta[1];
                v[2] += delta[2];
            }
        }
        for (&[a, b], &sharpness) in &st.edge_creases {
            creased_edges.push(FreeformCageEdge { a, b, sharpness });
        }
    }
    encode_json(&FreeformGetCageResult {
        id: args.id,
        level,
        vertices: Some(vertices),
        faces: Some(faces),
        creased_edges: (!creased_edges.is_empty()).then_some(creased_edges),
    })
}

fn handle_convert_to_nurbs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FreeformConvertToNurbsArgs = decode_json(METHOD_FREEFORM_CONVERT_TO_NURBS, json)?;
    let def = resolve_def(doc, args.id, METHOD_FREEFORM_CONVERT_TO_NURBS)?;
    let (mut vertices, faces) = build_cage_geometry(&def);
    if let Some(st) = doc.freeform_cages().get(&args.id) {
        for (&idx, &delta) in &st.vertex_offsets {
            if let Ok(u) = usize::try_from(idx)
                && let Some(v) = vertices.get_mut(u)
            {
                v[0] += delta[0];
                v[1] += delta[1];
                v[2] += delta[2];
            }
        }
    }
    let brep_faces: Vec<BrepFaceModel> = faces
        .iter()
        .filter_map(|f| quad_to_bspline_face(&vertices, f.vertices.as_deref()?))
        .collect();
    if brep_faces.is_empty() {
        return Err(wire_err(
            METHOD_FREEFORM_CONVERT_TO_NURBS,
            "non-empty cage faces",
        ));
    }
    let solid = true;
    let face_indices: Vec<i32> = (0..brep_faces.len() as i32).collect();
    let body = BrepBodyModel {
        solid,
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel {
                faces: face_indices,
            }],
            wires: Vec::new(),
        }],
        faces: brep_faces,
        edges: Vec::new(),
        vertices: Vec::new(),
    };
    let npb = NonParametricBaseDefinition::new(body, NonParametricBaseOutputType::Solid)
        .map_err(|e| wire_err(METHOD_FREEFORM_CONVERT_TO_NURBS, e))?;
    let name = if args.name.trim().is_empty() {
        format!("FreeformNurbs{}", doc.features().features().len() + 1)
    } else {
        args.name.trim().to_owned()
    };
    if args.replace {
        doc.set_suppressed(FeatureId(args.id), true)?;
    }
    let new_id = doc.append_feature(
        &name,
        PartFeatureDefinition::NonParametricBase(Box::new(npb)),
    )?;
    let _ = eval.evaluate(doc)?;
    let idx = doc.features().features().len().saturating_sub(1) as i64;
    encode_json(&FreeformConvertToNurbsResult {
        feature: FeatureDetail {
            feature_info: FeatureInfo {
                id: new_id.0,
                name,
                kind: "non-parametric-base".into(),
                suppressed: false,
                health: "healthy".into(),
            },
            index: idx,
            scalars: None,
            slots: None,
            args: Default::default(),
            inputs: None,
            outputs: None,
        },
        outputs: FeatureOutputs::default(),
    })
}

fn quad_to_bspline_face(verts: &[[f64; 3]], idx: &[i64]) -> Option<BrepFaceModel> {
    if idx.len() < 3 {
        return None;
    }
    let pt = |k: i64| verts.get(usize::try_from(k).ok()?).copied();
    let (p00, p10, p11) = (pt(idx[0])?, pt(idx[1])?, pt(idx[2])?);
    let p01 = idx.get(3).and_then(|&k| pt(k)).unwrap_or(p11);
    let poles = vec![
        BsplinePoint3 {
            x: p00[0],
            y: p00[1],
            z: p00[2],
        },
        BsplinePoint3 {
            x: p01[0],
            y: p01[1],
            z: p01[2],
        },
        BsplinePoint3 {
            x: p10[0],
            y: p10[1],
            z: p10[2],
        },
        BsplinePoint3 {
            x: p11[0],
            y: p11[1],
            z: p11[2],
        },
    ];
    Some(BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: "bspline".into(),
            bspline: Some(BsplineSurfaceModel {
                degree_u: 1,
                degree_v: 1,
                poles_u: 2,
                poles_v: 2,
                poles,
                weights: None,
                knots_u: vec![0.0, 0.0, 1.0, 1.0],
                knots_v: vec![0.0, 0.0, 1.0, 1.0],
                periodic_u: false,
                periodic_v: false,
            }),
            ..Default::default()
        },
        loops: Vec::new(),
        param_reversed: false,
        curves_on_surface: Vec::new(),
        associative_id: 0,
    })
}

fn resolve_def(
    doc: &PartDocument,
    id: u64,
    method: &str,
) -> Result<FreeformDefinition, DomainError> {
    let feat = doc
        .features()
        .get(FeatureId(id))
        .map_err(|_| wire_err(method, format!("existing feature id {id}")))?;
    let PartFeatureDefinition::Freeform(def) = feat.definition() else {
        return Err(wire_err(
            method,
            format!("freeform feature, got {}", feat.definition().kind()),
        ));
    };
    Ok(def.as_ref().clone())
}

fn resolve_freeform(
    doc: &PartDocument,
    id: u64,
    method: &str,
) -> Result<(FeatureDetail, usize), DomainError> {
    let idx = doc
        .features()
        .features()
        .iter()
        .position(|f| f.id() == FeatureId(id))
        .ok_or_else(|| wire_err(method, format!("existing feature id {id}")))?;
    let feat = &doc.features().features()[idx];
    let def = resolve_def(doc, id, method)?;
    let (verts, _) = build_cage_geometry(&def);
    let detail = FeatureDetail {
        feature_info: FeatureInfo {
            id,
            name: feat.name().to_owned(),
            kind: feat.definition().kind().to_owned(),
            suppressed: feat.suppressed(),
            health: "healthy".into(),
        },
        index: idx as i64,
        scalars: None,
        slots: None,
        args: Default::default(),
        inputs: None,
        outputs: None,
    };
    Ok((detail, verts.len().max(8)))
}

fn check_indices(limit: usize, indices: &[i64], method: &str) -> Result<(), DomainError> {
    if indices.is_empty() {
        return Err(wire_err(method, "at least one cage vertex index"));
    }
    let lim = limit as i64;
    for &i in indices {
        if i < 0 || i >= lim {
            return Err(wire_err(
                method,
                format!("vertex index in 0..{limit}, got {i}"),
            ));
        }
    }
    Ok(())
}

fn build_cage_geometry(def: &FreeformDefinition) -> (Vec<[f64; 3]>, Vec<FreeformCageFace>) {
    let mut verts = Vec::new();
    let mut faces = Vec::new();
    for prim in def.primitives() {
        let base = verts.len() as i64;
        match prim {
            FreeformPrimitive::Box(s) => {
                let (z0, z1) = match s.direction {
                    FreeformBoxDirection::OneSide => (0.0, s.height_cm),
                    FreeformBoxDirection::Symmetric => (-s.height_cm * 0.5, s.height_cm * 0.5),
                };
                let (hx, hy) = (s.length_cm * 0.5, s.width_cm * 0.5);
                let [cx, cy] = s.center_cm;
                verts.extend_from_slice(&[
                    [cx - hx, cy - hy, z0],
                    [cx + hx, cy - hy, z0],
                    [cx + hx, cy + hy, z0],
                    [cx - hx, cy + hy, z0],
                    [cx - hx, cy - hy, z1],
                    [cx + hx, cy - hy, z1],
                    [cx + hx, cy + hy, z1],
                    [cx - hx, cy + hy, z1],
                ]);
                for q in [
                    [0, 3, 2, 1],
                    [4, 5, 6, 7],
                    [0, 1, 5, 4],
                    [1, 2, 6, 5],
                    [2, 3, 7, 6],
                    [3, 0, 4, 7],
                ] {
                    faces.push(FreeformCageFace {
                        vertices: Some(q.iter().map(|&k| base + k).collect()),
                    });
                }
            }
            FreeformPrimitive::Plane(s) => {
                let (hx, hy) = (s.length_cm * 0.5, s.width_cm * 0.5);
                let [cx, cy] = s.center_cm;
                verts.extend_from_slice(&[
                    [cx - hx, cy - hy, 0.0],
                    [cx + hx, cy - hy, 0.0],
                    [cx + hx, cy + hy, 0.0],
                    [cx - hx, cy + hy, 0.0],
                ]);
                faces.push(FreeformCageFace {
                    vertices: Some(vec![base, base + 1, base + 2, base + 3]),
                });
            }
            FreeformPrimitive::Cylinder(s) => {
                let n = s.diameter_faces.max(3) as usize;
                let (z0, z1) = match s.direction {
                    FreeformCylinderDirection::OneSide => (0.0, s.height_cm),
                    FreeformCylinderDirection::Symmetric => (-s.height_cm * 0.5, s.height_cm * 0.5),
                };
                for z in [z0, z1] {
                    for i in 0..n {
                        let a = TAU * (i as f64 / n as f64);
                        verts.push([
                            s.center_cm[0] + s.radius_cm * a.cos(),
                            s.center_cm[1] + s.radius_cm * a.sin(),
                            z,
                        ]);
                    }
                }
                let ni = n as i64;
                for i in 0..ni {
                    let j = (i + 1) % ni;
                    faces.push(FreeformCageFace {
                        vertices: Some(vec![base + i, base + j, base + ni + j, base + ni + i]),
                    });
                }
            }
            FreeformPrimitive::Sphere(s) => push_octa_cage(
                &mut verts,
                &mut faces,
                base,
                [s.center_cm[0], s.center_cm[1], 0.0],
                s.radius_cm,
            ),
            FreeformPrimitive::Torus(s) => push_octa_cage(
                &mut verts,
                &mut faces,
                base,
                [s.center_cm[0], s.center_cm[1], 0.0],
                s.radius_cm + s.ring_cm,
            ),
            FreeformPrimitive::Quadball(s) => push_octa_cage(
                &mut verts,
                &mut faces,
                base,
                [s.center_cm[0], s.center_cm[1], 0.0],
                s.radius_cm,
            ),
        }
    }
    (verts, faces)
}

fn push_octa_cage(
    verts: &mut Vec<[f64; 3]>,
    faces: &mut Vec<FreeformCageFace>,
    base: i64,
    c: [f64; 3],
    r: f64,
) {
    verts.extend_from_slice(&[
        [c[0] - r, c[1] - r, c[2] - r],
        [c[0] + r, c[1] - r, c[2] - r],
        [c[0] + r, c[1] + r, c[2] - r],
        [c[0] - r, c[1] + r, c[2] - r],
        [c[0] - r, c[1] - r, c[2] + r],
        [c[0] + r, c[1] - r, c[2] + r],
        [c[0] + r, c[1] + r, c[2] + r],
        [c[0] - r, c[1] + r, c[2] + r],
    ]);
    for q in [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
    ] {
        faces.push(FreeformCageFace {
            vertices: Some(q.iter().map(|&k| base + k).collect()),
        });
    }
}
