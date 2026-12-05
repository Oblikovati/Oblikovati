// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `analysis.continuity` (G3, #4254): evaluates G0/G1/G2/G3 geometric
//! continuity between a pair of surface edges or curve endpoints on any analytic or NURBS B-Rep.

use super::continuity_eval::{eval_curve_endpoint_pair, eval_surface_edge_pair};
use crate::{PartTopologyAccess, PartUpdateAccess, decode, encode};
use oblikovati_api::Error;
use oblikovati_martensite::NamedSolid;
use oblikovati_model::{history::DocumentEditHistory, identity::DocumentGuid};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::{Deserialize, Serialize};

/// Exact wire method name matching `Oblikovati.API` `bc7cdfc`.
pub const METHOD_ANALYSIS_CONTINUITY: &str = "analysis.continuity";

const DEFAULT_SAMPLES: usize = 17;
const DEFAULT_POS_TOL_CM: f64 = 0.001;
const DEFAULT_TANGENT_TOL_DEG: f64 = 0.5;
const DEFAULT_CURV_TOL_REL: f64 = 0.05;
const DEFAULT_RATE_TOL_REL: f64 = 0.10;

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ContinuityEntityRef {
    #[serde(default)]
    pub(super) body_index: i64,
    #[serde(default)]
    pub(super) body_key: String,
    #[serde(default)]
    pub(super) edge_key: String,
    #[serde(default)]
    pub(super) face_key: String,
    #[serde(default)]
    pub(super) endpoint: String,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContinuityTolerances {
    #[serde(default)]
    position: f64,
    #[serde(default)]
    tangent_deg: f64,
    #[serde(default)]
    curvature_rel: f64,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AnalysisContinuityArgs {
    #[serde(default)]
    document: Option<u64>,
    a: ContinuityEntityRef,
    b: ContinuityEntityRef,
    #[serde(default)]
    samples: usize,
    #[serde(default)]
    tolerances: Option<ContinuityTolerances>,
    #[serde(default)]
    curvature_normalization: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ContinuitySample {
    pub(super) t: f64,
    pub(super) point_a: [f64; 3],
    pub(super) point_b: [f64; 3],
    pub(super) g0_gap: f64,
    pub(super) g1_angle_deg: f64,
    pub(super) g2_curv_diff: f64,
    #[serde(skip_serializing_if = "is_zero_f64")]
    pub(super) g3_rate_diff: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AnalysisContinuityResult {
    mode: String,
    curvature_normalization: String,
    max_g0_gap: f64,
    max_g1_angle_deg: f64,
    max_g2_curv_diff: f64,
    #[serde(skip_serializing_if = "is_zero_f64")]
    max_g3_rate_diff: f64,
    pass_g0: bool,
    pass_g1: bool,
    pass_g2: bool,
    pass_g3: bool,
    achieved: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    samples: Vec<ContinuitySample>,
}

fn is_zero_f64(v: &f64) -> bool {
    *v == 0.0
}

#[derive(Clone, Copy)]
pub(super) enum CurvatureNorm {
    Max,
    Sum,
    Relative,
}

impl CurvatureNorm {
    fn parse(raw: &str) -> Result<(Self, &'static str), Error> {
        match raw.trim() {
            "" | "max" => Ok((Self::Max, "max")),
            "sum" => Ok((Self::Sum, "sum")),
            "relative" => Ok((Self::Relative, "relative")),
            other => Err(Error(format!(
                "analysis.continuity curvatureNormalization {other:?}: expected \"max\", \"sum\", or \"relative\""
            ))),
        }
    }

    pub(super) fn diff(self, ka: f64, kb: f64) -> f64 {
        let num = (ka - kb).abs();
        let denom = match self {
            Self::Max => ka.abs().max(kb.abs()),
            Self::Sum => ka.abs() + kb.abs(),
            Self::Relative => ka.abs(),
        };
        if ka.abs() <= 1e-12 && kb.abs() <= 1e-12 {
            return 0.0;
        }
        if denom <= 1e-12 {
            return num;
        }
        num / denom
    }
}

pub(super) fn handle_analysis_continuity<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: AnalysisContinuityArgs = decode(METHOD_ANALYSIS_CONTINUITY, encoded)?;
    let (norm, norm_label) = CurvatureNorm::parse(&args.curvature_normalization)?;
    let (pos_tol, tan_tol, curv_tol) = resolve_tolerances(args.tolerances.as_ref());
    let document = super::resolve_document(files, args.document)?;

    let owner: &mut dyn PartUpdateAccess<O, W, F> = match part_update.as_deref_mut() {
        Some(owner) => owner,
        None => part_topology.as_deref_mut().ok_or_else(|| {
            Error(format!(
                "analysis.continuity document {document}: expected an injected part replay or topology owner"
            ))
        })?,
    };
    owner.ensure_part(files, document).map_err(Error)?;
    let workspace = files.workspace();
    let session = workspace
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?;
    let guid = workspace
        .identity(document)
        .map_err(|cause| Error(cause.to_string()))?
        .internal_name;
    let history = session.history();
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    let bodies: Vec<_> = evaluation.ordered_bodies().collect();

    let body_a = select_body(&bodies, history, guid, &args.a, "a")?;
    let body_b = select_body(&bodies, history, guid, &args.b, "b")?;

    let faces_a = body_a.face_reference_keys(history, guid).map_err(Error)?;
    let faces_b = body_b.face_reference_keys(history, guid).map_err(Error)?;
    let curve_mode = !args.a.endpoint.trim().is_empty()
        || !args.b.endpoint.trim().is_empty()
        || (faces_a.is_empty() && faces_b.is_empty());

    let (mode_label, samples) = if curve_mode {
        let sample = eval_curve_endpoint_pair(body_a, &args.a, body_b, &args.b, history, guid, norm)
            .map_err(Error)?;
        ("curveEndpoint".to_string(), vec![sample])
    } else {
        let count = if args.samples == 0 {
            DEFAULT_SAMPLES
        } else {
            args.samples.clamp(2, 256)
        };
        let list = eval_surface_edge_pair(
            body_a, &args.a, body_b, &args.b, history, guid, count, norm,
        )
        .map_err(Error)?;
        ("surfaceEdge".to_string(), list)
    };

    let result = summarize_samples(mode_label, norm_label, samples, pos_tol, tan_tol, curv_tol);
    encode(&result)
}

fn resolve_tolerances(tol: Option<&ContinuityTolerances>) -> (f64, f64, f64) {
    let pos = tol
        .map(|t| t.position)
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(DEFAULT_POS_TOL_CM);
    let tan = tol
        .map(|t| t.tangent_deg)
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(DEFAULT_TANGENT_TOL_DEG);
    let curv = tol
        .map(|t| t.curvature_rel)
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(DEFAULT_CURV_TOL_REL);
    (pos, tan, curv)
}

fn select_body<'a>(
    bodies: &[&'a NamedSolid],
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    side: &ContinuityEntityRef,
    label: &str,
) -> Result<&'a NamedSolid, Error> {
    let trimmed = side.body_key.trim();
    if !trimmed.is_empty() {
        for &body in bodies {
            if let Ok(raw) = body.body_reference_key(history, guid)
                && super::hex_encode(raw).eq_ignore_ascii_case(trimmed)
            {
                return Ok(body);
            }
        }
        return Err(Error(format!(
            "analysis.continuity {label}.bodyKey {trimmed:?}: body not found"
        )));
    }
    let idx = usize::try_from(side.body_index)
        .ok()
        .filter(|i| *i < bodies.len())
        .ok_or_else(|| {
            Error(format!(
                "analysis.continuity {label}.bodyIndex {}: expected 0..{}",
                side.body_index,
                bodies.len()
            ))
        })?;
    Ok(bodies[idx])
}

fn summarize_samples(
    mode: String,
    norm_label: &'static str,
    samples: Vec<ContinuitySample>,
    pos_tol: f64,
    tan_tol: f64,
    curv_tol: f64,
) -> AnalysisContinuityResult {
    let mut max_g0 = 0.0_f64;
    let mut max_g1 = 0.0_f64;
    let mut max_g2 = 0.0_f64;
    let mut max_g3 = 0.0_f64;
    for s in &samples {
        max_g0 = max_g0.max(s.g0_gap);
        max_g1 = max_g1.max(s.g1_angle_deg);
        max_g2 = max_g2.max(s.g2_curv_diff);
        max_g3 = max_g3.max(s.g3_rate_diff);
    }
    let pass_g0 = max_g0 <= pos_tol;
    let pass_g1 = pass_g0 && max_g1 <= tan_tol;
    let pass_g2 = pass_g1 && max_g2 <= curv_tol;
    let pass_g3 = pass_g2 && max_g3 <= DEFAULT_RATE_TOL_REL;
    let achieved = if pass_g3 {
        "G3"
    } else if pass_g2 {
        "G2"
    } else if pass_g1 {
        "G1"
    } else if pass_g0 {
        "G0"
    } else {
        "none"
    };
    AnalysisContinuityResult {
        mode,
        curvature_normalization: norm_label.into(),
        max_g0_gap: max_g0,
        max_g1_angle_deg: max_g1,
        max_g2_curv_diff: max_g2,
        max_g3_rate_diff: max_g3,
        pass_g0,
        pass_g1,
        pass_g2,
        pass_g3,
        achieved: achieved.into(),
        samples,
    }
}
