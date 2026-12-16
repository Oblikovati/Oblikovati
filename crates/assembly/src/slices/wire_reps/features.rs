// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `assemblyFeatures.*` list and core creation methods (#4308).

use super::{
    RepsMutContext, RepsReadContext, decode, encode, err, features_edit,
    state::{AssemblyRepsState, StoredAssemblyFeature, StoredScalar},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use std::f64::consts::TAU;

pub(super) fn list(ctx: &RepsReadContext<'_>) -> Result<String, DomainError> {
    encode(&features_result(ctx.state, ctx.end_of_features))
}

pub(super) fn apply_mut(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_ASSEMBLY_FEATURES_ADD => add_box_cut(ctx, decode(method, request_json)?),
        METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT => add_proxy_cut(ctx, decode(method, request_json)?),
        METHOD_ASSEMBLY_FEATURES_ADD_HOLE => add_hole(ctx, decode(method, request_json)?),
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE => add_extrude(ctx, decode(method, request_json)?),
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE => add_revolve(ctx, decode(method, request_json)?),
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP => add_sweep(ctx, decode(method, request_json)?),
        _ => features_edit::apply_mut(ctx, method, request_json),
    }
}

fn add_box_cut(
    ctx: &mut RepsMutContext<'_>,
    args: AddAssemblyFeatureArgs,
) -> Result<String, DomainError> {
    validate_boolean_op(&args.operation, METHOD_ASSEMBLY_FEATURES_ADD)?;
    for axis in 0..3 {
        if args.tool_max[axis] <= args.tool_min[axis] {
            return Err(err(format!(
                "{METHOD_ASSEMBLY_FEATURES_ADD}: toolMax[{axis}] ({}) must exceed toolMin[{axis}] ({})",
                args.tool_max[axis], args.tool_min[axis]
            )));
        }
    }
    commit_new_feature(
        ctx,
        METHOD_ASSEMBLY_FEATURES_ADD,
        "AssemblyCut",
        "AssemblyCut",
        None,
        Vec::new(),
    )
}

fn add_proxy_cut(
    ctx: &mut RepsMutContext<'_>,
    args: AddProxyCutFeatureArgs,
) -> Result<String, DomainError> {
    validate_boolean_op(&args.operation, METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT)?;
    if !ctx.occurrences.iter().any(|r| r.session_id == args.source) {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT}: no occurrence with id {} in the assembly",
            args.source
        )));
    }
    let participants: Vec<u64> = ctx
        .occurrences
        .iter()
        .filter(|r| r.session_id != args.source)
        .map(|r| r.session_id)
        .collect();
    let feat = push_feature(
        ctx.state,
        "AssemblyProxyCut",
        "AssemblyProxyCut",
        participants,
        Vec::new(),
    );
    encode(&AssemblyFeatureResult {
        feature: feat.to_wire(),
    })
}

fn add_hole(
    ctx: &mut RepsMutContext<'_>,
    args: AddAssemblyHoleArgs,
) -> Result<String, DomainError> {
    normalize_vec3(args.axis, METHOD_ASSEMBLY_FEATURES_ADD_HOLE, "axis")?;
    if args.diameter <= 0.0 {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_HOLE}: diameter {} must be positive",
            args.diameter
        )));
    }
    if args.depth <= 0.0 {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_HOLE}: depth {} must be positive",
            args.depth
        )));
    }
    commit_new_feature(
        ctx,
        METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
        "AssemblyHole",
        "Hole",
        None,
        Vec::new(),
    )
}

fn add_extrude(
    ctx: &mut RepsMutContext<'_>,
    args: AddAssemblyExtrudeArgs,
) -> Result<String, DomainError> {
    validate_boolean_op(&args.operation, METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE)?;
    validate_sketch_profile(
        args.sketch_index,
        args.profile_index,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
    )?;
    if args.distance <= 0.0 {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE}: distance {} must be positive",
            args.distance
        )));
    }
    let scalars = vec![StoredScalar {
        index: 0,
        label: "Distance".into(),
        unit: "cm".into(),
        value: args.distance,
        integer: false,
    }];
    commit_new_feature(
        ctx,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        "AssemblyExtrude",
        "Extrude",
        None,
        scalars,
    )
}

fn add_revolve(
    ctx: &mut RepsMutContext<'_>,
    args: AddAssemblyRevolveArgs,
) -> Result<String, DomainError> {
    validate_boolean_op(&args.operation, METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE)?;
    validate_sketch_profile(
        args.sketch_index,
        args.profile_index,
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
    )?;
    normalize_vec3(args.axis, METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE, "axis")?;
    if args.angle <= 0.0 || args.angle > TAU + crate::tolerances::ZERO_NORM_TOL {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE}: angle {} must be in (0, 2π]",
            args.angle
        )));
    }
    let scalars = vec![StoredScalar {
        index: 0,
        label: "Angle".into(),
        unit: "rad".into(),
        value: args.angle,
        integer: false,
    }];
    commit_new_feature(
        ctx,
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
        "AssemblyRevolve",
        "Revolve",
        None,
        scalars,
    )
}

fn add_sweep(
    ctx: &mut RepsMutContext<'_>,
    args: AddAssemblySweepArgs,
) -> Result<String, DomainError> {
    validate_boolean_op(&args.operation, METHOD_ASSEMBLY_FEATURES_ADD_SWEEP)?;
    validate_sketch_profile(
        args.sketch_index,
        args.profile_index,
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
    )?;
    let path_len = args.path.as_ref().map_or(0, Vec::len);
    if path_len < 2 {
        return Err(err(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_SWEEP}: path needs at least two points, got {path_len}"
        )));
    }
    let scalars = vec![StoredScalar {
        index: 0,
        label: "Twist".into(),
        unit: "rad".into(),
        value: 0.0,
        integer: false,
    }];
    commit_new_feature(
        ctx,
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
        "AssemblySweep",
        "Sweep",
        None,
        scalars,
    )
}

pub(super) fn commit_new_feature(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    kind: &str,
    prefix: &str,
    entity_refs: Option<&[(u64, String)]>,
    scalars: Vec<StoredScalar>,
) -> Result<String, DomainError> {
    if let Some(refs) = entity_refs {
        for (occ_id, key) in refs {
            if !ctx.occurrences.iter().any(|r| r.session_id == *occ_id) {
                return Err(err(format!(
                    "{method}: no occurrence with id {occ_id} in the assembly"
                )));
            }
            if key.trim().is_empty() {
                return Err(err(format!(
                    "{method}: reference key on occurrence {occ_id} cannot be empty"
                )));
            }
        }
    }
    let participants: Vec<u64> = ctx.occurrences.iter().map(|r| r.session_id).collect();
    let stored = push_feature(ctx.state, kind, prefix, participants, scalars);
    encode(&AssemblyFeatureResult {
        feature: stored.to_wire(),
    })
}

fn push_feature(
    state: &mut AssemblyRepsState,
    kind: &str,
    prefix: &str,
    participants: Vec<u64>,
    scalars: Vec<StoredScalar>,
) -> StoredAssemblyFeature {
    let id = state.next_feature_id;
    state.next_feature_id = id.saturating_add(1);
    let count = state.features.iter().filter(|f| f.kind == kind).count() + 1;
    let feat = StoredAssemblyFeature {
        id,
        kind: kind.into(),
        name: format!("{prefix}:{count}"),
        suppressed: false,
        health: String::new(),
        participants,
        participant_paths: Vec::new(),
        scalars,
    };
    state.features.push(feat.clone());
    feat
}

pub(super) fn features_result(
    state: &AssemblyRepsState,
    end_of_features: i64,
) -> AssemblyFeaturesResult {
    AssemblyFeaturesResult {
        features: Some(
            state
                .features
                .iter()
                .map(StoredAssemblyFeature::to_wire)
                .collect(),
        ),
        end_of_features,
        rolled_back: end_of_features >= 0,
    }
}

fn validate_boolean_op(op: &str, method: &str) -> Result<(), DomainError> {
    match op.trim().to_ascii_lowercase().as_str() {
        "difference" | "cut" | "union" | "join" | "intersect" => Ok(()),
        _ => Err(err(format!(
            "{method}: unknown operation {op:?} (want difference/cut/union/join/intersect)"
        ))),
    }
}

fn validate_sketch_profile(
    sketch_index: i64,
    profile_index: i64,
    method: &str,
) -> Result<(), DomainError> {
    if sketch_index < 0 {
        return Err(err(format!(
            "{method}: sketchIndex {sketch_index} must be non-negative"
        )));
    }
    if profile_index < 0 {
        return Err(err(format!(
            "{method}: profileIndex {profile_index} must be non-negative"
        )));
    }
    Ok(())
}

fn normalize_vec3(v: [f64; 3], method: &str, label: &str) -> Result<[f64; 3], DomainError> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !len.is_finite() || len <= crate::tolerances::ZERO_NORM_TOL {
        return Err(err(format!("{method}: {label} {v:?} is not a direction")));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}
