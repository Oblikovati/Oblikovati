// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `assemblyFeatures.*` edge/face creation, scalar edit, participants, and suppression (#4308).

use super::{
    RepsMutContext, decode, encode, err,
    features::{commit_new_feature, features_result},
    state::{StoredAssemblyFeature, StoredScalar},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use std::f64::consts::TAU;

pub(super) fn apply_mut(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER => add_chamfer(ctx, decode(method, request_json)?),
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET => add_fillet(ctx, decode(method, request_json)?),
        METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE => add_move_face(ctx, decode(method, request_json)?),
        METHOD_ASSEMBLY_FEATURES_EDIT => edit_feature(ctx, decode(method, request_json)?),
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS => {
            set_participants(ctx, decode(method, request_json)?)
        }
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS => {
            set_participant_paths(ctx, decode(method, request_json)?)
        }
        METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED => {
            set_suppressed(ctx, decode(method, request_json)?)
        }
        _ => Err(err(format!(
            "unsupported assembly feature method {method:?}"
        ))),
    }
}

fn add_chamfer(
    ctx: &mut RepsMutContext<'_>,
    args: AddAssemblyChamferArgs,
) -> Result<String, DomainError> {
    if args.distance <= 0.0 {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER}: distance {} must be positive",
            args.distance
        )));
    }
    let edges = args.edges.unwrap_or_default();
    if edges.is_empty() {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER}: no edges given"
        )));
    }
    let edge_refs: Vec<(u64, String)> = edges.into_iter().map(|r| (r.occurrence, r.edge)).collect();
    let scalars = vec![StoredScalar {
        index: 0,
        label: "Distance".into(),
        unit: "cm".into(),
        value: args.distance,
        integer: false,
    }];
    commit_new_feature(
        ctx,
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
        "AssemblyChamfer",
        "Chamfer",
        Some(&edge_refs),
        scalars,
    )
}

fn add_fillet(
    ctx: &mut RepsMutContext<'_>,
    args: AddAssemblyFilletArgs,
) -> Result<String, DomainError> {
    if args.radius <= 0.0 {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_FILLET}: radius {} must be positive",
            args.radius
        )));
    }
    let edges = args.edges.unwrap_or_default();
    if edges.is_empty() {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_FILLET}: no edges given"
        )));
    }
    let edge_refs: Vec<(u64, String)> = edges.into_iter().map(|r| (r.occurrence, r.edge)).collect();
    let scalars = vec![StoredScalar {
        index: 0,
        label: "Radius".into(),
        unit: "cm".into(),
        value: args.radius,
        integer: false,
    }];
    commit_new_feature(
        ctx,
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
        "AssemblyFillet",
        "Fillet",
        Some(&edge_refs),
        scalars,
    )
}

fn add_move_face(
    ctx: &mut RepsMutContext<'_>,
    args: AddAssemblyMoveFaceArgs,
) -> Result<String, DomainError> {
    let faces = args.faces.unwrap_or_default();
    if faces.is_empty() {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE}: no faces given"
        )));
    }
    let face_refs: Vec<(u64, String)> = faces.into_iter().map(|r| (r.occurrence, r.face)).collect();
    let scalars = vec![
        StoredScalar {
            index: 0,
            label: "DX".into(),
            unit: "cm".into(),
            value: args.translation[0],
            integer: false,
        },
        StoredScalar {
            index: 1,
            label: "DY".into(),
            unit: "cm".into(),
            value: args.translation[1],
            integer: false,
        },
        StoredScalar {
            index: 2,
            label: "DZ".into(),
            unit: "cm".into(),
            value: args.translation[2],
            integer: false,
        },
    ];
    commit_new_feature(
        ctx,
        METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
        "AssemblyMoveFace",
        "MoveFace",
        Some(&face_refs),
        scalars,
    )
}

fn edit_feature(
    ctx: &mut RepsMutContext<'_>,
    args: EditAssemblyFeatureArgs,
) -> Result<String, DomainError> {
    let edits = args.scalars.unwrap_or_default();
    let feat = ctx
        .state
        .features
        .iter_mut()
        .find(|f| f.id == args.id)
        .ok_or_else(|| {
            err(format!(
                "{METHOD_ASSEMBLY_FEATURES_EDIT}: no assembly feature with id {}",
                args.id
            ))
        })?;
    if feat.scalars.is_empty() {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_EDIT}: feature {} ({}) has no editable scalars",
            feat.id, feat.kind
        )));
    }
    let planned = plan_scalar_edits(feat, &edits)?;
    for (pos, val) in planned {
        feat.scalars[pos].value = val;
    }
    let out = feat.clone();
    encode(&AssemblyFeatureResult {
        feature: out.to_wire(),
    })
}

fn plan_scalar_edits(
    feat: &StoredAssemblyFeature,
    edits: &[ScalarEdit],
) -> Result<Vec<(usize, f64)>, DomainError> {
    let mut planned = Vec::with_capacity(edits.len());
    for edit in edits {
        let pos = feat
            .scalars
            .iter()
            .position(|s| s.index == edit.index)
            .ok_or_else(|| {
                err(format!(
                    "{METHOD_ASSEMBLY_FEATURES_EDIT}: scalar index {} out of range",
                    edit.index
                ))
            })?;
        let parsed: f64 = edit.value.trim().parse().map_err(|_| {
            err(format!(
                "{METHOD_ASSEMBLY_FEATURES_EDIT}: invalid scalar value {:?}",
                edit.value
            ))
        })?;
        if !parsed.is_finite() {
            return Err(err(format!(
                "{METHOD_ASSEMBLY_FEATURES_EDIT}: scalar value must be finite"
            )));
        }
        let label = feat.scalars[pos].label.as_str();
        if (label == "Distance" || label == "Radius") && parsed <= 0.0 {
            return Err(err(format!(
                "{METHOD_ASSEMBLY_FEATURES_EDIT}: {label} {parsed} must be positive"
            )));
        }
        if label == "Angle" && (parsed <= 0.0 || parsed > TAU + crate::tolerances::ZERO_NORM_TOL) {
            return Err(err(format!(
                "{METHOD_ASSEMBLY_FEATURES_EDIT}: Angle {parsed} must be in (0, 2π]"
            )));
        }
        planned.push((pos, parsed));
    }
    Ok(planned)
}

fn set_participants(
    ctx: &mut RepsMutContext<'_>,
    args: SetAssemblyParticipantsArgs,
) -> Result<String, DomainError> {
    let ids = args.participants.unwrap_or_default();
    for &occ_id in &ids {
        if !ctx.occurrences.iter().any(|r| r.session_id == occ_id) {
            return Err(err(format!(
                "{METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS}: no occurrence with id {occ_id} in the assembly"
            )));
        }
    }
    let updated = edit_feature_in_state(
        ctx.state,
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
        args.id,
        |feat| feat.participants = ids,
    )?;
    encode(&AssemblyFeatureResult {
        feature: updated.to_wire(),
    })
}

fn set_participant_paths(
    ctx: &mut RepsMutContext<'_>,
    args: SetAssemblyParticipantPathsArgs,
) -> Result<String, DomainError> {
    let raw_paths: Vec<Vec<String>> = args
        .paths
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .collect();
    for path in &raw_paths {
        let first = path.first().map(String::as_str).unwrap_or("");
        if first.is_empty() || !ctx.occurrences.iter().any(|r| r.name == first) {
            return Err(err(format!(
                "{METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS}: path {path:?} resolves to no occurrence in the assembly"
            )));
        }
    }
    let updated = edit_feature_in_state(
        ctx.state,
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
        args.id,
        |feat| feat.participant_paths = raw_paths,
    )?;
    encode(&AssemblyFeatureResult {
        feature: updated.to_wire(),
    })
}

fn edit_feature_in_state(
    state: &mut super::state::AssemblyRepsState,
    method: &str,
    id: u64,
    mutate: impl FnOnce(&mut StoredAssemblyFeature),
) -> Result<StoredAssemblyFeature, DomainError> {
    let feat = state
        .features
        .iter_mut()
        .find(|f| f.id == id)
        .ok_or_else(|| err(format!("{method}: no assembly feature with id {id}")))?;
    mutate(feat);
    Ok(feat.clone())
}

fn set_suppressed(
    ctx: &mut RepsMutContext<'_>,
    args: SetAssemblyFeaturesSuppressedArgs,
) -> Result<String, DomainError> {
    let ids = args.i_ds.unwrap_or_default();
    for feat in &mut ctx.state.features {
        if ids.contains(&feat.id) {
            feat.suppressed = args.suppressed;
        }
    }
    encode(&features_result(ctx.state, ctx.end_of_features))
}
