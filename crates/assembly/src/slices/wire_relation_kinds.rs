// SPDX-License-Identifier: GPL-2.0-only
//! The requests that add a constraint, each as one uniform draft (#4302, #4380).

use crate::{
    document::AssemblyDocument,
    eval::ComponentSnapshotRegistry,
    positioning::{
        GeometrySource, directed_axis, extras::ConstraintExtras, mate_sense, snapped_kind,
    },
    slices::wire::{decode_json, wire_err},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

/// A constraint before it has an identity and a name.
#[derive(Clone, Debug, Default)]
pub(super) struct ConstraintDraft {
    pub(super) kind: String,
    pub(super) prefix: &'static str,
    pub(super) a: ConstraintGeomRef,
    pub(super) b: ConstraintGeomRef,
    pub(super) value: f64,
    pub(super) solution: &'static str,
    pub(super) extras: ConstraintExtras,
}

type Draft = Result<ConstraintDraft, DomainError>;

impl ConstraintDraft {
    fn new(
        kind: &str,
        prefix: &'static str,
        [a, b]: [ConstraintGeomRef; 2],
        value: f64,
        solution: &'static str,
    ) -> Self {
        Self {
            kind: kind.into(),
            prefix,
            a,
            b,
            value,
            solution,
            extras: ConstraintExtras::default(),
        }
    }
}

/// Read a request that adds a constraint; `None` for each other method.
pub(super) fn draft(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    method: &str,
    json: &str,
) -> Option<Draft> {
    Some(match method {
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE => mate(method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH => flush(method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE => angle(doc, components, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT => tangent(method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT => insert(method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY => symmetry(method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_SNAP => snap(doc, components, method, json),
        _ => return draft_motion_or_custom(method, json),
    })
}

fn draft_motion_or_custom(method: &str, json: &str) -> Option<Draft> {
    Some(match method {
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE => rotate_rotate(method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE => rotate_translate(method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE => translate_translate(method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL => transitional(method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM => custom(method, json),
        _ => return None,
    })
}

fn mate(method: &str, json: &str) -> Draft {
    let args: AddMateArgs = decode_json(method, json)?;
    let solution = match args.solution.to_ascii_lowercase().as_str() {
        "" | "opposed" => "opposed",
        "aligned" => "aligned",
        "undirected" => "undirected",
        other => {
            let known = mate_sense(other).err().unwrap_or_default();
            return Err(wire_err(method, known));
        }
    };
    let sides = [args.a, args.b];
    Ok(ConstraintDraft::new(
        "mate",
        "Mate",
        sides,
        args.offset,
        solution,
    ))
}

fn flush(method: &str, json: &str) -> Draft {
    let args: AddFlushArgs = decode_json(method, json)?;
    let sides = [args.a, args.b];
    Ok(ConstraintDraft::new(
        "flush",
        "Flush",
        sides,
        args.offset,
        "",
    ))
}

fn angle(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    method: &str,
    json: &str,
) -> Draft {
    let args: AddAngleArgs = decode_json(method, json)?;
    let (solution, extras) = angle_solution(doc, components, method, &args)?;
    let draft = ConstraintDraft::new("angle", "Angle", [args.a, args.b], args.angle, solution);
    Ok(ConstraintDraft { extras, ..draft })
}

fn angle_solution(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    method: &str,
    args: &AddAngleArgs,
) -> Result<(&'static str, ConstraintExtras), DomainError> {
    let mut extras = ConstraintExtras::default();
    match args.solution.as_str() {
        "" | "undirected" => Ok(("", extras)),
        "directed" => {
            extras.about = Some(directed_axis_for(doc, components, args)?);
            Ok(("directed", extras))
        }
        "reference-vector" => {
            extras.third = Some(reference_vector(method, args.reference_vector.clone())?);
            Ok(("reference-vector", extras))
        }
        other => Err(invalid_angle_solution(method, other)),
    }
}

fn directed_axis_for(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    args: &AddAngleArgs,
) -> Result<[f64; 3], DomainError> {
    directed_axis(&GeometrySource::new(doc, components), [&args.a, &args.b])
}

fn invalid_angle_solution(method: &str, other: &str) -> DomainError {
    let known = ["undirected", "directed", "reference-vector"];
    wire_err(method, format!("solution in {known:?}, got {other:?}"))
}

fn reference_vector(
    method: &str,
    reference: ConstraintGeomRef,
) -> Result<ConstraintGeomRef, DomainError> {
    if !reference.entity.trim().is_empty() {
        return Ok(reference);
    }
    let detail = "referenceVector with an entity for the solution \"reference-vector\", got none";
    Err(wire_err(method, detail))
}

fn tangent(method: &str, json: &str) -> Draft {
    let args: AddTangentArgs = decode_json(method, json)?;
    let solution = if args.inside { "inside" } else { "outside" };
    let sides = [args.a, args.b];
    Ok(ConstraintDraft::new(
        "tangent", "Tangent", sides, 0.0, solution,
    ))
}

fn insert(method: &str, json: &str) -> Draft {
    let args: AddInsertArgs = decode_json(method, json)?;
    let solution = if args.aligned { "aligned" } else { "opposed" };
    let sides = [args.a, args.b];
    Ok(ConstraintDraft::new(
        "insert",
        "Insert",
        sides,
        args.offset,
        solution,
    ))
}

fn symmetry(method: &str, json: &str) -> Draft {
    let args: AddSymmetryArgs = decode_json(method, json)?;
    let mut draft = ConstraintDraft::new("symmetry", "Symmetry", [args.a, args.b], 0.0, "");
    draft.extras.third = Some(args.plane);
    Ok(draft)
}

fn snap(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    method: &str,
    json: &str,
) -> Draft {
    let args: SnapConstraintArgs = decode_json(method, json)?;
    let src = GeometrySource::new(doc, components);
    let kind = snapped_kind(&src, [&args.a, &args.b], &args.prefer)?;
    let (prefix, sol) = snap_defaults(kind);
    Ok(ConstraintDraft::new(
        kind,
        prefix,
        [args.a, args.b],
        0.0,
        sol,
    ))
}

fn snap_defaults(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "flush" => ("Flush", ""),
        "insert" => ("Insert", "opposed"),
        "tangent" => ("Tangent", "outside"),
        _ => ("Mate", "opposed"),
    }
}

fn rotate_rotate(method: &str, json: &str) -> Draft {
    let args: AddRotateRotateArgs = decode_json(method, json)?;
    let ratio = usable(method, "ratio", args.ratio)?;
    let sides = [args.a, args.b];
    Ok(ConstraintDraft::new(
        "rotateRotate",
        "RotateRotate",
        sides,
        ratio,
        "",
    ))
}

fn rotate_translate(method: &str, json: &str) -> Draft {
    let args: AddRotateTranslateArgs = decode_json(method, json)?;
    let distance = usable(method, "distance", args.distance)?;
    let sides = [args.a, args.b];
    Ok(ConstraintDraft::new(
        "rotateTranslate",
        "RotateTranslate",
        sides,
        distance,
        "",
    ))
}

fn translate_translate(method: &str, json: &str) -> Draft {
    let args: AddTranslateTranslateArgs = decode_json(method, json)?;
    let ratio = usable(method, "ratio", args.ratio)?;
    let (kind, prefix) = ("translateTranslate", "TranslateTranslate");
    Ok(ConstraintDraft::new(
        kind,
        prefix,
        [args.a, args.b],
        ratio,
        "",
    ))
}

/// The value that a constraint of this kind can take; some kinds have none.
pub(super) fn driven_value(kind: &str, value: f64) -> Result<f64, DomainError> {
    let method = METHOD_ASSEMBLY_CONSTRAINTS_SET_VALUE;
    match kind {
        "mate" | "flush" | "angle" | "insert" if value.is_finite() => Ok(value),
        "mate" | "flush" | "angle" | "insert" => {
            Err(wire_err(method, format!("finite value, got {value}")))
        }
        "rotateRotate" | "rotateTranslate" | "translateTranslate" => usable(method, "value", value),
        _ => Err(wire_err(
            method,
            format!("a constraint with an offset, an angle, or a ratio, got kind {kind:?}"),
        )),
    }
}

/// A motion ratio of zero would couple nothing.
fn usable(method: &str, name: &str, value: f64) -> Result<f64, DomainError> {
    if value.is_finite() && value != 0.0 {
        return Ok(value);
    }
    Err(wire_err(
        method,
        format!("non-zero finite {name}, got {value}"),
    ))
}

fn transitional(method: &str, json: &str) -> Draft {
    let args: AddTransitionalArgs = decode_json(method, json)?;
    let sides = [args.a, args.b];
    Ok(ConstraintDraft::new(
        "transitional",
        "Transitional",
        sides,
        0.0,
        "",
    ))
}

fn custom(method: &str, json: &str) -> Draft {
    let args: AddCustomArgs = decode_json(method, json)?;
    let kind = args.kind.trim();
    if kind.is_empty() {
        let detail = format!("non-empty custom constraint kind, got {:?}", args.kind);
        return Err(wire_err(method, detail));
    }
    let params = args.params.unwrap_or_default();
    let value = params.first().copied().unwrap_or(0.0);
    let mut draft = ConstraintDraft::new(kind, "Custom", [args.a, args.b], value, "");
    draft.extras.params = params;
    Ok(draft)
}
