// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for all 17 `assemblyConstraints.*` wire methods.

use super::constraints_health::evaluate_health;
use super::state::{
    StoredConstraint, StoredConstraintLimits, StoredGeomRef, active_assembly, read_state,
    write_state,
};
use crate::{decode, encode};
use oblikovati_api::{Error, wire::*};
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_ASSEMBLY_CONSTRAINTS_LIST => list(files),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE => {
            let a: AddMateArgs = decode(method, request)?;
            let sol = if a.solution.eq_ignore_ascii_case("aligned") {
                "aligned"
            } else {
                "opposed"
            };
            add_simple(files, method, "mate", "Mate", &a.a, &a.b, a.offset, sol)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH => {
            let a: AddFlushArgs = decode(method, request)?;
            add_simple(files, method, "flush", "Flush", &a.a, &a.b, a.offset, "")
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE => add_angle(files, decode(method, request)?),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT => {
            let a: AddTangentArgs = decode(method, request)?;
            let sol = if a.inside { "inside" } else { "outside" };
            add_simple(files, method, "tangent", "Tangent", &a.a, &a.b, 0.0, sol)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT => {
            let a: AddInsertArgs = decode(method, request)?;
            let sol = if a.aligned { "aligned" } else { "opposed" };
            add_simple(files, method, "insert", "Insert", &a.a, &a.b, a.offset, sol)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY => {
            let a: AddSymmetryArgs = decode(method, request)?;
            add_constraint(
                files,
                NewConstraint {
                    method,
                    kind: "symmetry",
                    prefix: "Symmetry",
                    a: &a.a,
                    b: &a.b,
                    extra: Some(&a.plane),
                    value: 0.0,
                    solution: "",
                    custom_kind: "",
                    custom_params: Vec::new(),
                },
            )
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL => {
            let a: AddTransitionalArgs = decode(method, request)?;
            add_simple(
                files,
                method,
                "transitional",
                "Transitional",
                &a.a,
                &a.b,
                0.0,
                "",
            )
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE => {
            let a: AddRotateRotateArgs = decode(method, request)?;
            add_simple(
                files,
                method,
                "rotateRotate",
                "Rotation",
                &a.a,
                &a.b,
                a.ratio,
                "",
            )
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE => {
            let a: AddRotateTranslateArgs = decode(method, request)?;
            add_simple(
                files,
                method,
                "rotateTranslate",
                "Rotation-Translation",
                &a.a,
                &a.b,
                a.distance,
                "",
            )
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE => {
            let a: AddTranslateTranslateArgs = decode(method, request)?;
            add_simple(
                files,
                method,
                "translateTranslate",
                "Translation",
                &a.a,
                &a.b,
                a.ratio,
                "",
            )
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM => add_custom(files, decode(method, request)?),
        METHOD_ASSEMBLY_CONSTRAINTS_SNAP => snap(files, decode(method, request)?),
        METHOD_ASSEMBLY_CONSTRAINTS_DELETE => delete(files, decode(method, request)?),
        METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS => set_limits(files, decode(method, request)?),
        METHOD_ASSEMBLY_CONSTRAINTS_SOLVE => compute_health(files, method),
        METHOD_ASSEMBLY_CONSTRAINTS_HEALTH => compute_health(files, method),
        _ => Err(Error(format!(
            "unsupported assembly constraint method {method:?}"
        ))),
    }
}

struct NewConstraint<'a> {
    method: &'a str,
    kind: &'a str,
    prefix: &'a str,
    a: &'a ConstraintGeomRef,
    b: &'a ConstraintGeomRef,
    extra: Option<&'a ConstraintGeomRef>,
    value: f64,
    solution: &'a str,
    custom_kind: &'a str,
    custom_params: Vec<f64>,
}

#[allow(clippy::too_many_arguments)]
fn add_simple<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    kind: &str,
    prefix: &str,
    a: &ConstraintGeomRef,
    b: &ConstraintGeomRef,
    value: f64,
    solution: &str,
) -> Result<Vec<u8>, Error> {
    add_constraint(
        files,
        NewConstraint {
            method,
            kind,
            prefix,
            a,
            b,
            extra: None,
            value,
            solution,
            custom_kind: "",
            custom_params: Vec::new(),
        },
    )
}

fn list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_CONSTRAINTS_LIST)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_state(session.snapshot())?;
    encode(&ConstraintsResult {
        constraints: Some(state.constraints.iter().map(constraint_info).collect()),
    })
}

fn add_angle<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddAngleArgs,
) -> Result<Vec<u8>, Error> {
    let solution = match args.solution.as_str() {
        "directed" => "directed",
        "reference-vector" => "reference-vector",
        _ => "undirected",
    };
    let extra = if solution == "reference-vector" {
        if args.reference_vector.occurrence == 0 && args.reference_vector.entity.is_empty() {
            return Err(Error(format!(
                "{METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE}: the reference-vector angle solution needs a referenceVector entity"
            )));
        }
        Some(&args.reference_vector)
    } else {
        None
    };
    add_constraint(
        files,
        NewConstraint {
            method: METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
            kind: "angle",
            prefix: "Angle",
            a: &args.a,
            b: &args.b,
            extra,
            value: args.angle,
            solution,
            custom_kind: "",
            custom_params: Vec::new(),
        },
    )
}

fn add_custom<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddCustomArgs,
) -> Result<Vec<u8>, Error> {
    if args.kind.trim().is_empty() {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM}: custom constraint kind must be non-empty"
        )));
    }
    add_constraint(
        files,
        NewConstraint {
            method: METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
            kind: "custom",
            prefix: "Custom",
            a: &args.a,
            b: &args.b,
            extra: None,
            value: 0.0,
            solution: "",
            custom_kind: &args.kind,
            custom_params: args.params.unwrap_or_default(),
        },
    )
}

fn snap<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SnapConstraintArgs,
) -> Result<Vec<u8>, Error> {
    let (kind, prefix) = match args.prefer.as_str() {
        "" | "mate" => ("mate", "Mate"),
        "flush" => ("flush", "Flush"),
        "insert" => ("insert", "Insert"),
        "tangent" => ("tangent", "Tangent"),
        other => {
            return Err(Error(format!(
                "assembly snap: unknown prefer {other:?} (want mate, flush, insert, or tangent)"
            )));
        }
    };
    add_simple(
        files,
        METHOD_ASSEMBLY_CONSTRAINTS_SNAP,
        kind,
        prefix,
        &args.a,
        &args.b,
        0.0,
        "",
    )
}

fn add_constraint<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    spec: NewConstraint<'_>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, spec.method)?;
    let stored = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Add Constraint", |snapshot, _| {
            let rows = snapshot.assembly.as_deref().ok_or_else(|| {
                Error(format!(
                    "{}: document {owner} is not an assembly",
                    spec.method
                ))
            })?;
            validate_geom_ref(rows, spec.a, spec.method)?;
            validate_geom_ref(rows, spec.b, spec.method)?;
            if let Some(c) = spec.extra {
                validate_geom_ref(rows, c, spec.method)?;
            }
            let mut state = read_state(snapshot)?;
            let id = state.next_constraint_id;
            state.next_constraint_id = id.saturating_add(1);
            let count = state
                .constraints
                .iter()
                .filter(|c| c.kind == spec.kind)
                .count()
                + 1;
            let item = StoredConstraint {
                id,
                kind: spec.kind.into(),
                name: format!("{}:{count}", spec.prefix),
                a: StoredGeomRef::from_wire(spec.a),
                b: StoredGeomRef::from_wire(spec.b),
                extra: spec.extra.map(StoredGeomRef::from_wire),
                value: spec.value,
                solution: spec.solution.into(),
                custom_kind: spec.custom_kind.into(),
                custom_params: spec.custom_params,
                limits: None,
                health: "healthy".into(),
                suppressed: false,
            };
            state.constraints.push(item.clone());
            write_state(snapshot, &state)?;
            Ok::<StoredConstraint, Error>(item)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&ConstraintResult {
        constraint: constraint_info(&stored),
    })
}

fn delete<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: DeleteAssemblyConstraintArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_CONSTRAINTS_DELETE)?;
    let remaining = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Delete Constraint", |snapshot, _| {
            let mut state = read_state(snapshot)?;
            let pos = state
                .constraints
                .iter()
                .position(|c| c.id == args.id)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_CONSTRAINTS_DELETE}: no constraint with id {}",
                        args.id
                    ))
                })?;
            state.constraints.remove(pos);
            let out = state.constraints.clone();
            write_state(snapshot, &state)?;
            Ok::<Vec<StoredConstraint>, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&ConstraintsResult {
        constraints: Some(remaining.iter().map(constraint_info).collect()),
    })
}

fn set_limits<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetConstraintLimitsArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS)?;
    let stored = StoredConstraintLimits::from_wire(&args.limits);
    if stored.has_min && stored.has_max && stored.min > stored.max {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS}: min {} exceeds max {}",
            stored.min, stored.max
        )));
    }
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit Constraint", |snapshot, _| {
            let mut state = read_state(snapshot)?;
            let item = state
                .constraints
                .iter_mut()
                .find(|c| c.id == args.id)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS}: no constraint with id {}",
                        args.id
                    ))
                })?;
            item.limits = stored.any().then_some(stored);
            let out = item.clone();
            write_state(snapshot, &state)?;
            Ok::<StoredConstraint, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&ConstraintResult {
        constraint: constraint_info(&updated),
    })
}

fn compute_health<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, method)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let rows = session
        .snapshot()
        .assembly
        .as_deref()
        .ok_or_else(|| Error(format!("{method}: document {owner} is not an assembly")))?;
    let state = read_state(session.snapshot())?;
    encode(&evaluate_health(rows, &state))
}

pub(crate) fn validate_geom_ref(
    rows: &[AssemblyOccurrenceRecipe],
    g: &ConstraintGeomRef,
    method: &str,
) -> Result<(), Error> {
    if !rows.iter().any(|r| r.session_id == g.occurrence) {
        return Err(Error(format!(
            "{method}: no occurrence with id {} in the assembly",
            g.occurrence
        )));
    }
    if g.entity.trim().is_empty() {
        return Err(Error(format!(
            "{method}: geometry reference on occurrence {} requires a non-empty entity key",
            g.occurrence
        )));
    }
    Ok(())
}

fn constraint_info(c: &StoredConstraint) -> AssemblyConstraintInfo {
    AssemblyConstraintInfo {
        id: c.id,
        type_: c.kind.clone(),
        name: c.name.clone(),
        a: c.a.to_wire(),
        b: c.b.to_wire(),
        value: c.value,
        solution: c.solution.clone(),
        limits: c.limits.as_ref().map(|l| Box::new(l.to_wire())),
        health: c.health.clone(),
        suppressed: c.suppressed,
    }
}
