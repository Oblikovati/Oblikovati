// SPDX-License-Identifier: GPL-2.0-only
//! Non-modal viewport diagnostic shading and surface-to-surface deviation map handlers
//! (`inspect.setDiagnosticShading`, `inspect.deviationMap`) (`Oblikovati.API v0.169.0`, #4254, #4261).

use crate::{PartTopologyAccess, PartUpdateAccess, decode, encode};
use oblikovati_api::{
    Error,
    wire::{
        DeviationMapArgs, DeviationMapResult, DeviationSample, DiagnosticShadingArgs,
        DiagnosticShadingResult, FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM,
        FACE_EVAL_POINT_AT_PARAM, METHOD_INSPECT_DEVIATION_MAP,
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
    },
};
use oblikovati_martensite::NamedSolid;
use oblikovati_model::{
    history::DocumentEditHistory,
    identity::{DocumentGuid, ReferenceEnvelope},
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

/// All `inspect.*` wire methods.
pub const INSPECT_METHODS: [&str; 2] = [
    METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
    METHOD_INSPECT_DEVIATION_MAP,
];

const VALID_SHADING_MODES: [&str; 7] = [
    "off",
    "zebra",
    "isophotes",
    "gaussianCurvature",
    "meanCurvature",
    "minRadius",
    "draft",
];

const DEFAULT_SAMPLE_DENSITY: usize = 5;

#[derive(Clone, Debug)]
struct DocInspectState {
    shading: DiagnosticShadingArgs,
    last_overlay_active: bool,
}

impl Default for DocInspectState {
    fn default() -> Self {
        Self {
            shading: DiagnosticShadingArgs {
                mode: "off".into(),
                ..Default::default()
            },
            last_overlay_active: false,
        }
    }
}

/// Per-document viewport diagnostic shading and deviation overlay state retained on `FileHost`.
#[derive(Default)]
pub(crate) struct InspectStore {
    by_doc: BTreeMap<u64, DocInspectState>,
}

impl InspectStore {
    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
        part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        match method {
            METHOD_INSPECT_SET_DIAGNOSTIC_SHADING => self.set_diagnostic_shading(files, request),
            METHOD_INSPECT_DEVIATION_MAP => {
                self.deviation_map(files, part_update, part_topology, request)
            }
            _ => Err(Error(format!("inspect: unsupported method {method:?}"))),
        }
    }

    fn set_diagnostic_shading<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: DiagnosticShadingArgs = decode(METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, request)?;
        let doc_id = crate::part_owner::active_part(files)?;
        let mode = args.mode.trim();
        if !VALID_SHADING_MODES.contains(&mode) {
            return Err(Error(format!(
                "inspect.setDiagnosticShading mode {mode:?}: expected one of {VALID_SHADING_MODES:?}"
            )));
        }
        if args.stripe_count < 0 {
            return Err(Error(format!(
                "inspect.setDiagnosticShading stripeCount {}: expected non-negative count",
                args.stripe_count
            )));
        }
        validate_optional_vec3(args.stripe_direction.as_deref(), "stripeDirection")?;
        validate_optional_vec3(args.pull_direction.as_deref(), "pullDirection")?;
        let state = self.by_doc.entry(doc_id).or_default();
        state.shading = DiagnosticShadingArgs {
            mode: mode.to_string(),
            ..args
        };
        encode(&DiagnosticShadingResult {
            mode: mode.to_string(),
            active: mode != "off",
        })
    }

    fn deviation_map<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
        part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: DeviationMapArgs = decode(METHOD_INSPECT_DEVIATION_MAP, request)?;
        let doc_id = crate::part_owner::active_part(files)?;
        let owner: &mut dyn PartUpdateAccess<O, W, F> = match part_update.as_deref_mut() {
            Some(owner) => owner,
            None => part_topology.as_deref_mut().ok_or_else(|| {
                Error(format!(
                    "inspect.deviationMap document {doc_id}: expected an injected part replay owner"
                ))
            })?,
        };
        owner.ensure_part(files, doc_id).map_err(Error)?;
        let workspace = files.workspace();
        let session = workspace
            .session(doc_id)
            .map_err(|cause| Error(cause.to_string()))?;
        let guid = workspace
            .identity(doc_id)
            .map_err(|cause| Error(cause.to_string()))?
            .internal_name;
        let history = session.history();
        let evaluation = owner.current_part(files, doc_id).map_err(Error)?;
        let bodies: Vec<&NamedSolid> = evaluation.ordered_bodies().collect();
        if bodies.is_empty() {
            return Err(Error(
                "inspect.deviationMap: active part has no bodies".into(),
            ));
        }

        let (src_body, src_faces) = resolve_body_and_faces(
            &bodies,
            history,
            guid,
            &args.source_body_key,
            args.source_face_keys.as_deref().unwrap_or_default(),
            0,
            "source",
        )?;
        let default_target_idx = if bodies.len() > 1 { 1 } else { 0 };
        let (tgt_body, tgt_faces) = resolve_body_and_faces(
            &bodies,
            history,
            guid,
            &args.target_body_key,
            args.target_face_keys.as_deref().unwrap_or_default(),
            default_target_idx,
            "target",
        )?;

        let density = if args.sample_density <= 0 {
            DEFAULT_SAMPLE_DENSITY
        } else {
            usize::try_from(args.sample_density)
                .unwrap_or(DEFAULT_SAMPLE_DENSITY)
                .clamp(2, 32)
        };

        let samples = compute_deviation_samples(
            src_body, &src_faces, tgt_body, &tgt_faces, history, guid, density,
        )?;
        if samples.is_empty() {
            return Err(Error(
                "inspect.deviationMap: source geometry produced zero evaluable samples".into(),
            ));
        }

        let mut max_dev = 0.0_f64;
        let mut sum = 0.0_f64;
        let mut sum_sq = 0.0_f64;
        for sample in &samples {
            max_dev = max_dev.max(sample.distance);
            sum += sample.distance;
            sum_sq += sample.distance * sample.distance;
        }
        let n = samples.len() as f64;
        let mean_dev = sum / n;
        let rms_dev = (sum_sq / n).sqrt();

        self.by_doc.entry(doc_id).or_default().last_overlay_active = args.show_overlay;

        encode(&DeviationMapResult {
            unit: "cm".into(),
            max_deviation: max_dev,
            mean_deviation: mean_dev,
            rms_deviation: rms_dev,
            sample_count: samples.len() as i64,
            samples: Some(samples),
        })
    }
}

fn validate_optional_vec3(vec: Option<&[f64]>, label: &str) -> Result<(), Error> {
    let Some(values) = vec else {
        return Ok(());
    };
    if values.is_empty() {
        return Ok(());
    }
    if values.len() != 3 || values.iter().any(|v| !v.is_finite()) {
        return Err(Error(format!(
            "inspect.setDiagnosticShading {label}: expected 3 finite components"
        )));
    }
    Ok(())
}

fn resolve_body_and_faces<'a>(
    bodies: &[&'a NamedSolid],
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    body_key: &str,
    requested_faces: &[String],
    fallback_idx: usize,
    label: &str,
) -> Result<(&'a NamedSolid, Vec<String>), Error> {
    let trimmed_key = body_key.trim();
    let body = if !trimmed_key.is_empty() {
        bodies
            .iter()
            .copied()
            .find(|b| {
                b.body_reference_key(history, guid)
                    .is_ok_and(|raw| hex_encode(raw).eq_ignore_ascii_case(trimmed_key))
            })
            .ok_or_else(|| {
                Error(format!(
                    "inspect.deviationMap {label}BodyKey {trimmed_key:?}: body not found"
                ))
            })?
    } else if !requested_faces.is_empty() {
        find_body_containing_face(bodies, history, guid, &requested_faces[0]).ok_or_else(|| {
            Error(format!(
                "inspect.deviationMap {label}FaceKeys {:?}: face not found on any body",
                requested_faces[0]
            ))
        })?
    } else {
        bodies[fallback_idx.min(bodies.len() - 1)]
    };

    let all_faces = body_face_hex_keys(body, history, guid)?;
    let faces = if requested_faces.is_empty() {
        all_faces
    } else {
        let mut selected = Vec::with_capacity(requested_faces.len());
        for fkey in requested_faces {
            let trimmed = fkey.trim();
            if !all_faces.iter().any(|f| f.eq_ignore_ascii_case(trimmed)) {
                return Err(Error(format!(
                    "inspect.deviationMap {label}FaceKeys {trimmed:?}: face not found on selected body"
                )));
            }
            selected.push(trimmed.to_string());
        }
        selected
    };
    if faces.is_empty() {
        return Err(Error(format!(
            "inspect.deviationMap {label}: selected body has no faces"
        )));
    }
    Ok((body, faces))
}

fn find_body_containing_face<'a>(
    bodies: &[&'a NamedSolid],
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    face_key: &str,
) -> Option<&'a NamedSolid> {
    let want = face_key.trim();
    for &body in bodies {
        if let Ok(keys) = body_face_hex_keys(body, history, guid)
            && keys.iter().any(|k| k.eq_ignore_ascii_case(want))
        {
            return Some(body);
        }
    }
    None
}

fn body_face_hex_keys(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> Result<Vec<String>, Error> {
    let keys = body.face_reference_keys(history, guid).map_err(Error)?;
    Ok(keys
        .into_iter()
        .filter(|k| ReferenceEnvelope::decode(k).is_ok_and(|e| e.kind == 1))
        .map(|k| hex_encode(&k))
        .collect())
}

fn compute_deviation_samples(
    src_body: &NamedSolid,
    src_faces: &[String],
    tgt_body: &NamedSolid,
    tgt_faces: &[String],
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    density: usize,
) -> Result<Vec<DeviationSample>, Error> {
    let mut src_points: Vec<[f64; 3]> = Vec::new();
    let mut src_normals: Vec<[f64; 3]> = Vec::new();

    for fkey in src_faces {
        let probe = src_body
            .body_face_evaluate(history, guid, fkey, FACE_EVAL_POINT_AT_PARAM, &[])
            .map_err(Error)?;
        let Some(range) = probe.param_range.as_deref() else {
            continue;
        };
        if range.len() < 4 {
            continue;
        }
        let (u_min, v_min, u_max, v_max) = (range[0], range[1], range[2], range[3]);
        let mut uv_inputs = Vec::with_capacity(density * density * 2);
        for iu in 0..density {
            let tu = (iu as f64 + 0.5) / (density as f64);
            let u = u_min + tu * (u_max - u_min);
            for iv in 0..density {
                let tv = (iv as f64 + 0.5) / (density as f64);
                let v = v_min + tv * (v_max - v_min);
                uv_inputs.push(u);
                uv_inputs.push(v);
            }
        }
        let eval = src_body
            .body_face_evaluate(history, guid, fkey, FACE_EVAL_NORMAL_AT_PARAM, &uv_inputs)
            .map_err(Error)?;
        let pts = eval.points.unwrap_or_default();
        let nrms = eval.normals.unwrap_or_default();
        for (&p, &n) in pts
            .as_chunks::<3>()
            .0
            .iter()
            .zip(nrms.as_chunks::<3>().0.iter())
        {
            src_points.push(p);
            src_normals.push(n);
        }
    }

    if src_points.is_empty() {
        return Ok(Vec::new());
    }

    let flat_pts: Vec<f64> = src_points.iter().flat_map(|p| *p).collect();
    let mut best_dist = vec![f64::INFINITY; src_points.len()];
    let mut best_signed = vec![0.0_f64; src_points.len()];

    for tfkey in tgt_faces {
        let proj = tgt_body
            .body_face_evaluate(history, guid, tfkey, FACE_EVAL_CLOSEST_POINT, &flat_pts)
            .map_err(Error)?;
        let proj_pts = proj.points.unwrap_or_default();
        for (idx, q) in proj_pts.as_chunks::<3>().0.iter().enumerate() {
            if idx >= src_points.len() {
                break;
            }
            let p = src_points[idx];
            let dx = p[0] - q[0];
            let dy = p[1] - q[1];
            let dz = p[2] - q[2];
            let d = (dx * dx + dy * dy + dz * dz).sqrt();
            if d < best_dist[idx] {
                best_dist[idx] = d;
                let n = src_normals[idx];
                let dot = dx * n[0] + dy * n[1] + dz * n[2];
                best_signed[idx] = if dot < 0.0 { -d } else { d };
            }
        }
    }

    let mut samples = Vec::with_capacity(src_points.len());
    for idx in 0..src_points.len() {
        let dist = if best_dist[idx].is_finite() {
            best_dist[idx]
        } else {
            0.0
        };
        samples.push(DeviationSample {
            point: src_points[idx],
            distance: dist,
            signed_distance: best_signed[idx],
        });
    }
    Ok(samples)
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}
