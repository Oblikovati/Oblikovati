// SPDX-License-Identifier: GPL-2.0-only
//! Wire-level `features.add` `"draft"` command parsing and execution (#4218).
use super::geom::{GeomFaceSelector, resolve_geom_face};
use super::refs::{PullDirectionArg, resolve_parting_tool, resolve_pull_direction};
use super::{DraftFeatureInputs, prepare_draft_definition};
use oblikovati_api::{Error, wire::AddFeatureArgs};
use oblikovati_model::{
    feature::draft::{DraftAngleMode, DraftMode, validate_angle_deg},
    history::DocumentSnapshot,
    identity::DocumentGuid,
    quantity::Dimension,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct DraftArgs {
    #[serde(default)]
    mode: String,
    #[serde(default)]
    face_refs: Option<Vec<String>>,
    #[serde(default)]
    faces_geom: Option<Vec<GeomFaceSelector>>,
    #[serde(default)]
    pull_direction: Option<PullDirectionArg>,
    #[serde(default)]
    pull_direction_geom: Option<GeomFaceSelector>,
    #[serde(default)]
    pull_face_geom: Option<GeomFaceSelector>,
    #[serde(default)]
    parting_tool: Option<String>,
    #[serde(default)]
    parting_face_geom: Option<GeomFaceSelector>,
    #[serde(default)]
    neutral_plane: Option<String>,
    #[serde(default)]
    angle: Option<AngleArg>,
    #[serde(default)]
    angle_mode: String,
    #[serde(default)]
    flip_direction: Option<bool>,
    #[serde(default)]
    direction_flipped: Option<bool>,
    #[serde(default = "default_true")]
    automatic_blending: bool,
    #[serde(default = "default_true")]
    tangent_propagation: bool,
}

#[derive(Debug, serde::Deserialize)]
#[serde(untagged)]
enum AngleArg {
    Expr(String),
    Number(f64),
}

fn default_true() -> bool {
    true
}

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let input: DraftArgs = serde_json::from_value(
        request.args.0.unwrap_or_else(|| serde_json::json!({})),
    )
    .map_err(|cause| {
        Error(format!(
            "draft arguments: expected a valid Draft object: {cause}"
        ))
    })?;
    let angle_mode = parse_angle_mode(&input.angle_mode)?;
    let user_flipped = resolve_flip_flag(input.flip_direction, input.direction_flipped)?;
    let mode = parse_mode(&input)?;

    let document = crate::part_owner::active_part(files)?;
    let owner =
        replay.ok_or_else(|| Error("draft: expected a certified part replay owner".into()))?;
    let policy = owner
        .resolution_policy()
        .ok_or_else(|| Error("draft: expected a certified part resolution policy".into()))?;
    owner.ensure_part(files, document).map_err(Error)?;
    let guid = files
        .workspace()
        .identity(document)
        .map_err(api_error)?
        .internal_name;

    let angle_deg = {
        let snapshot = files
            .workspace()
            .session(document)
            .map_err(api_error)?
            .snapshot();
        resolve_angle_deg(snapshot, input.angle.as_ref())?
    };

    let (body, faces) = resolve_draft_faces(owner, files, document, guid, &input)?;
    let parting_tool = resolve_parting_tool(
        owner,
        files,
        document,
        guid,
        &body,
        input.parting_face_geom.as_ref(),
        input.parting_tool.as_deref(),
        input.neutral_plane.as_deref(),
    )?;
    let (pull_direction, auto_flip) = resolve_pull_direction(
        owner,
        files,
        document,
        guid,
        &body,
        &faces,
        parting_tool.as_ref(),
        input.pull_direction.as_ref(),
        input.pull_direction_geom.as_ref(),
        input.pull_face_geom.as_ref(),
    )?;

    let inputs = DraftFeatureInputs {
        body,
        mode,
        pull_direction,
        parting_tool,
        faces,
        angle_deg,
        angle_mode,
        direction_flipped: user_flipped ^ auto_flip,
        automatic_blending: input.automatic_blending,
        tangent_propagation: input.tangent_propagation,
    };

    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    let prepared = prepare_draft_definition(snapshot, &inputs)?;
    let prefix = owner.candidate_prefix(files, document).map_err(Error)?;
    let ((reply, candidate), transition) = crate::part_feature_transaction::create(
        files,
        document,
        guid,
        policy,
        prefix,
        "draft",
        |candidate, ids| prepared.create(candidate, ids),
    )?;
    crate::fillet::publish_blend_candidate(files, Some(owner), document, candidate, &transition)?;
    Ok(reply)
}

fn parse_mode(input: &DraftArgs) -> Result<DraftMode, Error> {
    let raw = input.mode.trim();
    if raw.is_empty() {
        if input
            .parting_tool
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
            || input.parting_face_geom.is_some()
        {
            return Ok(DraftMode::PartingTool);
        }
        if input
            .neutral_plane
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
        {
            return Ok(DraftMode::FixedPlane);
        }
        return Ok(DraftMode::FixedEdge);
    }
    match raw.to_ascii_lowercase().as_str() {
        "fixed-edge" | "fixededge" | "fixed_edge" => Ok(DraftMode::FixedEdge),
        "fixed-plane" | "fixedplane" | "fixed_plane" => Ok(DraftMode::FixedPlane),
        "parting-line" | "partingline" | "parting_line" | "parting-tool" | "partingtool"
        | "parting_tool" => Ok(DraftMode::PartingTool),
        _ => Err(Error(format!(
            "draft mode {:?}: expected one of [\"fixed-edge\", \"fixed-plane\", \"parting-line\", \"parting-tool\"]",
            input.mode
        ))),
    }
}

fn parse_angle_mode(raw: &str) -> Result<DraftAngleMode, Error> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "absolute" => Ok(DraftAngleMode::Absolute),
        "relative" => Ok(DraftAngleMode::Relative),
        _ => Err(Error(format!(
            "draft angleMode {raw:?}: expected one of [\"absolute\", \"relative\"]"
        ))),
    }
}

fn resolve_flip_flag(
    flip_direction: Option<bool>,
    direction_flipped: Option<bool>,
) -> Result<bool, Error> {
    match (flip_direction, direction_flipped) {
        (Some(a), Some(b)) if a != b => Err(Error(format!(
            "draft flipDirection ({a}) and directionFlipped ({b}) disagree"
        ))),
        (Some(v), _) | (_, Some(v)) => Ok(v),
        (None, None) => Ok(false),
    }
}

fn resolve_angle_deg(snapshot: &DocumentSnapshot, angle: Option<&AngleArg>) -> Result<f64, Error> {
    let angle = angle.ok_or_else(|| {
        Error(
            "draft angle: expected an angle expression or finite angle value in (0, 90) degrees"
                .into(),
        )
    })?;
    let angle_deg = match angle {
        AngleArg::Number(value) => {
            if !value.is_finite() {
                return Err(Error(format!(
                    "draft angle {value}: expected a finite angle in (0, 90) degrees"
                )));
            }
            snapshot
                .parameters
                .units()
                .from_preferred(*value, Dimension::Angle)
                .value
                .to_degrees()
        }
        AngleArg::Expr(source) => {
            let trimmed = source.trim();
            if trimmed.is_empty() {
                return Err(Error(
                    "draft angle \"\": expected a non-empty angle expression in (0, 90) degrees"
                        .into(),
                ));
            }
            let quantity = snapshot
                .parameters
                .evaluate_scalar_expression(trimmed, Dimension::Angle)
                .map_err(|cause| Error(format!("draft angle {source:?}: {cause}")))?;
            quantity.value.to_degrees()
        }
    };
    validate_angle_deg(angle_deg).map_err(Error)?;
    Ok(angle_deg)
}

fn resolve_draft_faces<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    owner: &dyn crate::PartUpdateAccess<O, W, F>,
    files: &FileWorkspace<O, W, F>,
    document: u64,
    guid: DocumentGuid,
    input: &DraftArgs,
) -> Result<(Vec<u8>, Vec<Vec<u8>>), Error> {
    let mut body: Option<Vec<u8>> = None;
    let mut faces: Vec<Vec<u8>> = Vec::new();

    for (index, key_hex) in input
        .face_refs
        .as_deref()
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let face = crate::reference_bytes::hex_bytes(key_hex)?;
        let candidate_body = crate::hole::current_face_body(owner, files, document, guid, &face)?;
        ensure_same_body(
            &mut body,
            candidate_body,
            &format!("draft faceRefs[{index}]"),
        )?;
        faces.push(face);
    }

    for (index, selector) in input
        .faces_geom
        .as_deref()
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let label = format!("draft facesGeom[{index}]");
        let (candidate_body, face) =
            resolve_geom_face(owner, files, document, guid, selector, &label)?;
        ensure_same_body(&mut body, candidate_body, &label)?;
        faces.push(face);
    }

    let target_body = body.ok_or_else(|| {
        Error("draft faces: expected at least one face via faceRefs or facesGeom".into())
    })?;
    Ok((target_body, faces))
}

fn ensure_same_body(
    body: &mut Option<Vec<u8>>,
    candidate: Vec<u8>,
    label: &str,
) -> Result<(), Error> {
    if body.as_ref().is_some_and(|existing| existing != &candidate) {
        return Err(Error(format!(
            "{label}: expected all drafted faces on the same current solid body"
        )));
    }
    *body = Some(candidate);
    Ok(())
}

fn api_error(cause: impl std::fmt::Display) -> Error {
    Error(cause.to_string())
}
