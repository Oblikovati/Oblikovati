// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `positionalReps.*` (6) and `lodReps.*` (5) (#4308).

use super::{
    RepsMutContext, RepsReadContext, decode, encode, err,
    reps::{alloc_rep_id, change_occurrence, find_occ_name, rep_name},
    state::{StoredLod, StoredPositional},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn pos_list(ctx: &RepsReadContext<'_>) -> Result<String, DomainError> {
    encode(&PositionalsResult {
        representations: Some(ctx.state.positionals.iter().map(positional_info).collect()),
    })
}

pub(super) fn lod_list(ctx: &RepsReadContext<'_>) -> Result<String, DomainError> {
    encode(&LODsResult {
        representations: Some(ctx.state.lods.iter().map(lod_info).collect()),
    })
}

pub(super) fn apply_mut(
    ctx: &mut RepsMutContext<'_>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_POSITIONAL_REPS_CAPTURE => pos_capture(ctx, decode(method, request_json)?),
        METHOD_POSITIONAL_REPS_ACTIVATE => pos_activate(ctx, decode(method, request_json)?),
        METHOD_POSITIONAL_REPS_DELETE => pos_delete(ctx, decode(method, request_json)?),
        METHOD_POSITIONAL_REPS_SET_OVERRIDE => pos_set_override(ctx, decode(method, request_json)?),
        METHOD_POSITIONAL_REPS_SET_FLEXIBLE => pos_set_flexible(ctx, decode(method, request_json)?),
        METHOD_LOD_REPS_CAPTURE => lod_capture(ctx, decode(method, request_json)?),
        METHOD_LOD_REPS_ACTIVATE => lod_activate(ctx, decode(method, request_json)?),
        METHOD_LOD_REPS_DELETE => lod_delete(ctx, decode(method, request_json)?),
        METHOD_LOD_REPS_SET_SUPPRESSED => lod_set_suppressed(ctx, decode(method, request_json)?),
        _ => Err(err(format!(
            "unsupported positional/LOD representation method {method:?}"
        ))),
    }
}

fn pos_capture(ctx: &mut RepsMutContext<'_>, args: CaptureRepArgs) -> Result<String, DomainError> {
    let rep = StoredPositional {
        id: alloc_rep_id(&mut ctx.state.next_rep_id),
        name: rep_name(&args.name, "Position", ctx.state.positionals.len() + 1),
        active: false,
        constraint_values: ctx.constraints.iter().copied().collect(),
        joint_values: joint_positions(ctx),
        flexible: flexible_flags(ctx),
    };
    ctx.state.positionals.push(rep.clone());
    encode(&PositionalResult {
        representation: positional_info(&rep),
    })
}

fn flexible_flags(ctx: &RepsMutContext<'_>) -> BTreeMap<String, bool> {
    ctx.occurrences
        .iter()
        .map(|row| (row.name.clone(), row.flexible))
        .collect()
}

/// The position of each joint that a representation can drive. Without it, the captured position
/// does not come back after another representation moved the joint (#4391).
fn joint_positions(ctx: &RepsMutContext<'_>) -> BTreeMap<u64, f64> {
    let joints = ctx.joints.iter();
    joints
        .filter_map(|(id, kind, _, linear, angular)| match kind.as_str() {
            "slider" => Some((*id, *linear)),
            "rotational" | "cylindrical" => Some((*id, *angular)),
            _ => None,
        })
        .collect()
}

fn pos_activate(ctx: &mut RepsMutContext<'_>, args: RepRef) -> Result<String, DomainError> {
    let found = ctx
        .state
        .positionals
        .iter()
        .find(|p| p.id == args.id)
        .cloned()
        .ok_or_else(|| {
            err(format!(
                "{METHOD_POSITIONAL_REPS_ACTIVATE}: no positional representation with id {}",
                args.id
            ))
        })?;
    drive_relations(ctx, &found);
    for row in ctx.occurrences.iter_mut() {
        if let Some(&flex) = found.flexible.get(&row.name) {
            row.flexible = flex;
        }
    }
    let mut out = None;
    for p in &mut ctx.state.positionals {
        p.active = p.id == args.id;
        if p.active {
            out = Some(p.clone());
        }
    }
    let activated =
        out.ok_or_else(|| err(format!("no positional representation with id {}", args.id)))?;
    encode(&PositionalResult {
        representation: positional_info(&activated),
    })
}

/// The solver runs after the command and moves the components to these values.
fn drive_relations(ctx: &mut RepsMutContext<'_>, rep: &StoredPositional) {
    for (id, value) in ctx.constraints.iter_mut() {
        *value = rep.constraint_values.get(id).copied().unwrap_or(*value);
    }
    for (id, kind, _, linear, angular) in ctx.joints.iter_mut() {
        let driven = if kind == "slider" { linear } else { angular };
        *driven = rep.joint_values.get(id).copied().unwrap_or(*driven);
    }
}

fn pos_delete(ctx: &mut RepsMutContext<'_>, args: RepRef) -> Result<String, DomainError> {
    ctx.state.positionals.retain(|p| p.id != args.id);
    encode(&PositionalsResult {
        representations: Some(ctx.state.positionals.iter().map(positional_info).collect()),
    })
}

fn pos_set_override(
    ctx: &mut RepsMutContext<'_>,
    args: SetPositionalOverrideArgs,
) -> Result<String, DomainError> {
    let is_known = match args.is_joint {
        true => ctx.joints.iter().any(|row| row.0 == args.relationship),
        false => ctx.constraints.iter().any(|row| row.0 == args.relationship),
    };
    if !is_known {
        let kind = if args.is_joint { "joint" } else { "constraint" };
        return Err(err(format!(
            "{METHOD_POSITIONAL_REPS_SET_OVERRIDE}: no {kind} with id {}",
            args.relationship
        )));
    }
    let rep = ctx
        .state
        .positionals
        .iter_mut()
        .find(|p| p.id == args.rep)
        .ok_or_else(|| {
            err(format!(
                "{METHOD_POSITIONAL_REPS_SET_OVERRIDE}: no positional representation with id {}",
                args.rep
            ))
        })?;
    if args.is_joint {
        rep.joint_values.insert(args.relationship, args.value);
    } else {
        rep.constraint_values.insert(args.relationship, args.value);
    }
    let updated = rep.clone();
    if updated.active {
        drive_relations(ctx, &updated);
    }
    encode(&PositionalResult {
        representation: positional_info(&updated),
    })
}

fn pos_set_flexible(
    ctx: &mut RepsMutContext<'_>,
    args: SetFlexibleArgs,
) -> Result<String, DomainError> {
    let occ_name = find_occ_name(
        ctx.occurrences,
        args.occurrence,
        METHOD_POSITIONAL_REPS_SET_FLEXIBLE,
    )?;
    let rep = ctx
        .state
        .positionals
        .iter_mut()
        .find(|p| p.id == args.rep)
        .ok_or_else(|| {
            err(format!(
                "{METHOD_POSITIONAL_REPS_SET_FLEXIBLE}: no positional representation with id {}",
                args.rep
            ))
        })?;
    rep.flexible.insert(occ_name, args.flexible);
    let updated = rep.clone();
    if updated.active {
        change_occurrence(ctx, args.occurrence, |row| row.flexible = args.flexible);
    }
    encode(&PositionalResult {
        representation: positional_info(&updated),
    })
}

fn lod_capture(ctx: &mut RepsMutContext<'_>, args: CaptureRepArgs) -> Result<String, DomainError> {
    let suppressed: BTreeSet<String> = ctx
        .occurrences
        .iter()
        .filter(|r| r.suppressed)
        .map(|r| r.name.clone())
        .collect();
    let id = alloc_rep_id(&mut ctx.state.next_rep_id);
    let name = rep_name(&args.name, "LevelOfDetail", ctx.state.lods.len() + 1);
    let rep = StoredLod {
        id,
        name,
        active: false,
        suppressed,
    };
    ctx.state.lods.push(rep.clone());
    encode(&LODResult {
        representation: lod_info(&rep),
    })
}

fn lod_activate(ctx: &mut RepsMutContext<'_>, args: RepRef) -> Result<String, DomainError> {
    let suppressed = ctx
        .state
        .lods
        .iter()
        .find(|l| l.id == args.id)
        .map(|l| l.suppressed.clone())
        .ok_or_else(|| {
            err(format!(
                "{METHOD_LOD_REPS_ACTIVATE}: no level-of-detail representation with id {}",
                args.id
            ))
        })?;
    for row in ctx.occurrences.iter_mut() {
        row.suppressed = suppressed.contains(&row.name);
    }
    let mut out = None;
    for l in &mut ctx.state.lods {
        l.active = l.id == args.id;
        if l.active {
            out = Some(l.clone());
        }
    }
    let activated = out.ok_or_else(|| {
        err(format!(
            "no level-of-detail representation with id {}",
            args.id
        ))
    })?;
    encode(&LODResult {
        representation: lod_info(&activated),
    })
}

fn lod_delete(ctx: &mut RepsMutContext<'_>, args: RepRef) -> Result<String, DomainError> {
    ctx.state.lods.retain(|l| l.id != args.id);
    encode(&LODsResult {
        representations: Some(ctx.state.lods.iter().map(lod_info).collect()),
    })
}

fn lod_set_suppressed(
    ctx: &mut RepsMutContext<'_>,
    args: SetSuppressedArgs,
) -> Result<String, DomainError> {
    let occ_name = find_occ_name(
        ctx.occurrences,
        args.occurrence,
        METHOD_LOD_REPS_SET_SUPPRESSED,
    )?;
    let rep = ctx
        .state
        .lods
        .iter_mut()
        .find(|l| l.id == args.rep)
        .ok_or_else(|| {
            err(format!(
                "{METHOD_LOD_REPS_SET_SUPPRESSED}: no level-of-detail representation with id {}",
                args.rep
            ))
        })?;
    if args.suppressed {
        rep.suppressed.insert(occ_name);
    } else {
        rep.suppressed.remove(&occ_name);
    }
    let updated = rep.clone();
    if updated.active {
        change_occurrence(ctx, args.occurrence, |row| row.suppressed = args.suppressed);
    }
    encode(&LODResult {
        representation: lod_info(&updated),
    })
}

fn positional_info(p: &StoredPositional) -> PositionalInfo {
    PositionalInfo {
        representation_info: RepresentationInfo {
            id: p.id,
            name: p.name.clone(),
            kind: "positional".into(),
            active: p.active,
        },
        override_count: (p.constraint_values.len() + p.joint_values.len()) as i64,
    }
}

fn lod_info(l: &StoredLod) -> LODInfo {
    LODInfo {
        representation_info: RepresentationInfo {
            id: l.id,
            name: l.name.clone(),
            kind: "levelOfDetail".into(),
            active: l.active,
        },
        suppressed_count: l.suppressed.len() as i64,
    }
}
