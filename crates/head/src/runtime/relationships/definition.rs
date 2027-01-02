// SPDX-License-Identifier: GPL-2.0-only
//! The inputs of the constraint window as a request, and a saved constraint as inputs.

use super::joint_inputs::{corner, geometry};
use oblikovati_api::wire::*;
use oblikovati_gui::{
    GuiConstraintDraft, GuiConstraintKind, GuiJointInputs, GuiJointKind, GuiJointRange,
    GuiRelationshipSide,
};
use oblikovati_workspace::{RelationshipRecord, RelationshipRequest};
use serde_json::{Value, json};

const ANGLES: [&str; 3] = ["directed", "undirected", "reference-vector"];

/// The numbers behind the texts of the window, in centimeters and radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct DraftValues {
    pub(super) value: f64,
    pub(super) maximum: Option<f64>,
    pub(super) minimum: Option<f64>,
    /// The slide and the turn of a joint: start, position, end.
    pub(super) linear: [Option<f64>; 3],
    pub(super) angular: [Option<f64>; 3],
}

/// One relationship for each selection of the second button (or three Flushes for Constraint Set).
pub(super) fn requests(
    draft: &GuiConstraintDraft,
    values: &DraftValues,
) -> Result<Vec<RelationshipRequest>, String> {
    let needed = draft.kind.needed(draft.solution);
    let is_empty = |side: &&Vec<GuiRelationshipSide>| side.is_empty();
    let missing = draft.sides[..needed].iter().filter(is_empty).count();
    if missing > 0 {
        return Err(String::new());
    }
    if draft.kind == GuiConstraintKind::ConstraintSet {
        return constraint_set_requests(draft);
    }
    let second = draft.sides[1].iter();
    second.map(|b| request(draft, values, b)).collect()
}

/// A Constraint Set aligns two User Coordinate Systems by emitting three zero-offset Flush
/// constraints on their XY, YZ, and XZ planes. Checking Suppress suppresses only the third
/// generated Flush so the first two still align the occurrences until the third is restored (#4433).
fn constraint_set_requests(draft: &GuiConstraintDraft) -> Result<Vec<RelationshipRequest>, String> {
    let (a, b) = (&draft.sides[0][0], &draft.sides[1][0]);
    if !a.entity.starts_with("ucs/") || !b.entity.starts_with("ucs/") {
        return Err(CONSTRAINT_SET_ERR.into());
    }
    let flush = |(idx, plane)| constraint_set_flush(a, b, plane, draft.suppressed && idx == 2);
    Ok(["yz", "xz", "xy"]
        .into_iter()
        .enumerate()
        .map(flush)
        .collect())
}

fn constraint_set_flush(
    a: &GuiRelationshipSide,
    b: &GuiRelationshipSide,
    plane: &str,
    suppressed: bool,
) -> RelationshipRequest {
    let arguments = json!({
        "a": {"occurrence": a.component, "entity": format!("{}/{plane}", a.entity)},
        "b": {"occurrence": b.component, "entity": format!("{}/{plane}", b.entity)},
        "offset": 0.0,
    })
    .to_string();
    RelationshipRequest {
        method: METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH.to_owned(),
        arguments,
        suppressed,
        ..RelationshipRequest::default()
    }
}

fn request(
    draft: &GuiConstraintDraft,
    values: &DraftValues,
    b: &GuiRelationshipSide,
) -> Result<RelationshipRequest, String> {
    let (method, arguments) = request_method_and_args(draft, values.value, b)?;
    Ok(RelationshipRequest {
        method,
        arguments,
        name: request_name(draft),
        suppressed: draft.suppressed,
        value: (draft.kind == GuiConstraintKind::Tangent).then_some(values.value),
        limits: draft.kind.has_limits().then(|| limits(draft, values)),
        joint_limits: is_joint(draft.kind).then(|| joint_limits(draft, values)),
        joint_position: joint_position(values),
        joint_points: [&draft.sides[0][0], b].map(corner),
        joint_alignment: joint_alignment(draft),
        joint_inverted: draft.joint.inverted,
    })
}

fn request_method_and_args(
    draft: &GuiConstraintDraft,
    value: f64,
    b: &GuiRelationshipSide,
) -> Result<(String, String), String> {
    let (method, mut arguments) = method(draft, value)?;
    arguments["a"] = reference(&draft.sides[0][0]);
    arguments["b"] = reference(b);
    Ok((method.to_owned(), arguments.to_string()))
}

fn joint_alignment(draft: &GuiConstraintDraft) -> [Option<ConstraintGeomRef>; 2] {
    [0, 1].map(|i| draft.joint.alignment[i].as_ref().map(geometry))
}

fn request_name(draft: &GuiConstraintDraft) -> String {
    if draft.sides[1].len() == 1 && !is_automatic_name(draft) {
        draft.name.clone()
    } else {
        String::new()
    }
}

/// "Slider:1" of a joint that is now rotational. The assembly gives it a name of its new type.
fn is_automatic_name(draft: &GuiConstraintDraft) -> bool {
    let GuiConstraintKind::Joint(kind) = draft.kind else {
        return false;
    };
    let mut others = GuiJointKind::ALL.into_iter().filter(|other| *other != kind);
    others.any(|other| {
        let rest = draft.name.strip_prefix(other.label());
        let number = rest.and_then(|rest| rest.strip_prefix(':'));
        number.is_some_and(|number| number.parse::<u64>().is_ok())
    })
}

const fn is_joint(kind: GuiConstraintKind) -> bool {
    matches!(kind, GuiConstraintKind::Joint(_))
}

fn joint_limits(draft: &GuiConstraintDraft, values: &DraftValues) -> JointLimits {
    let ([linear_min, _, linear_max], [angular_min, _, angular_max]) =
        (values.linear, values.angular);
    let drop = draft.joint.drop_angular_on_commit;
    let (ang_min, ang_max) = (angular_min.filter(|_| !drop), angular_max.filter(|_| !drop));
    JointLimits {
        has_linear_min: linear_min.is_some(),
        linear_min: linear_min.unwrap_or_default(),
        has_linear_max: linear_max.is_some(),
        linear_max: linear_max.unwrap_or_default(),
        has_angular_min: ang_min.is_some(),
        angular_min: ang_min.unwrap_or_default(),
        has_angular_max: ang_max.is_some(),
        angular_max: ang_max.unwrap_or_default(),
    }
}

/// None for a joint that rests at zero and for each constraint.
fn joint_position(values: &DraftValues) -> Option<[f64; 2]> {
    let position = [values.linear[1], values.angular[1]];
    let moves = position.iter().any(Option::is_some);
    moves.then(|| position.map(Option::unwrap_or_default))
}

const fn joint_method(kind: GuiJointKind) -> &'static str {
    match kind {
        // The window resolves Automatic when it has the two origins.
        GuiJointKind::Automatic | GuiJointKind::Rigid => METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
        GuiJointKind::Rotational => METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        GuiJointKind::Slider => METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        GuiJointKind::Cylindrical => METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
        GuiJointKind::Planar => METHOD_ASSEMBLY_JOINTS_ADD_PLANAR,
        GuiJointKind::Ball => METHOD_ASSEMBLY_JOINTS_ADD_BALL,
    }
}

const CONSTRAINT_SET_ERR: &str = "Constraint Set: expected a user coordinate system on each side. \
    This version has no user coordinate systems in an assembly.";

fn method(draft: &GuiConstraintDraft, value: f64) -> Result<(&'static str, Value), String> {
    let is_second = draft.solution == 1;
    let name = match draft.kind {
        GuiConstraintKind::Mate if is_second => METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
        GuiConstraintKind::Mate => METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        GuiConstraintKind::Angle => METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
        GuiConstraintKind::Tangent => METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
        GuiConstraintKind::Insert => METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
        GuiConstraintKind::Symmetry => METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY,
        GuiConstraintKind::Rotation => METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
        GuiConstraintKind::RotationTranslation => METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE,
        GuiConstraintKind::Transitional => METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL,
        GuiConstraintKind::Joint(kind) => joint_method(kind),
        GuiConstraintKind::ConstraintSet => return Err(CONSTRAINT_SET_ERR.into()),
    };
    Ok((name, own_arguments(draft, value)))
}

/// The arguments that only this kind of relationship has.
fn own_arguments(draft: &GuiConstraintDraft, value: f64) -> Value {
    let is_second = draft.solution == 1;
    let third = || draft.sides[2].first().map(reference).unwrap_or_default();
    // The second solution of a motion turns the second component in the other direction.
    let motion = if is_second { -value } else { value };
    match draft.kind {
        GuiConstraintKind::Mate => json!({"offset": value}),
        GuiConstraintKind::Angle => json!({"angle": value,
            "solution": ANGLES[draft.solution.min(2)], "referenceVector": angle_vector(draft)}),
        GuiConstraintKind::Tangent => json!({"inside": !is_second}),
        GuiConstraintKind::Insert => json!({"offset": value, "aligned": is_second}),
        GuiConstraintKind::Symmetry => json!({"plane": third()}),
        GuiConstraintKind::Rotation => json!({"ratio": motion}),
        GuiConstraintKind::RotationTranslation => json!({"distance": motion}),
        GuiConstraintKind::Joint(_) => json!({"flip": draft.joint.flip, "gap": value}),
        GuiConstraintKind::Transitional | GuiConstraintKind::ConstraintSet => json!({}),
    }
}

/// The contract wants the vector also for a solution that does not use it.
fn angle_vector(draft: &GuiConstraintDraft) -> Value {
    match draft.sides[2].first() {
        Some(side) => reference(side),
        None => json!({"occurrence": 0, "entity": ""}),
    }
}

fn reference(side: &GuiRelationshipSide) -> Value {
    json!({"occurrence": side.component, "entity": side.entity})
}

fn limits(draft: &GuiConstraintDraft, values: &DraftValues) -> ConstraintLimits {
    ConstraintLimits {
        has_min: values.minimum.is_some(),
        min: values.minimum.unwrap_or_default(),
        has_max: values.maximum.is_some(),
        max: values.maximum.unwrap_or_default(),
        has_resting: draft.resting,
        resting: if draft.resting { values.value } else { 0.0 },
    }
}

/// A saved relationship without its sides, because their labels come from the assembly.
pub(super) fn saved_draft(record: &RelationshipRecord) -> Result<GuiConstraintDraft, String> {
    match record {
        RelationshipRecord::Constraint { info, .. } => saved_constraint(info),
        RelationshipRecord::Joint { info, .. } => saved_joint(info),
    }
}

fn saved_joint(info: &JointInfo) -> Result<GuiConstraintDraft, String> {
    let kind = parse_saved_joint_kind(info)?;
    let [turn, slide] = saved_limits(info);
    let joint = GuiJointInputs {
        flip: info.flip,
        angular: joint_range(info.angular_position, turn, "deg"),
        linear: joint_range(info.linear_position, slide, "mm"),
        ..GuiJointInputs::default()
    };
    Ok(GuiConstraintDraft {
        kind: GuiConstraintKind::Joint(kind),
        value: value_text(info.gap, "mm"),
        name: info.name.clone(),
        suppressed: info.suppressed,
        preview: true,
        joint,
        ..GuiConstraintDraft::default()
    })
}

fn parse_saved_joint_kind(info: &JointInfo) -> Result<GuiJointKind, String> {
    GuiJointKind::ALL
        .into_iter()
        .find(|kind| kind.label().eq_ignore_ascii_case(&info.type_))
        .ok_or_else(|| {
            format!(
                "edit {}: expected a joint type of Place Joint, got {:?}",
                info.name, info.type_
            )
        })
}

/// The first and the last position of the turn, and then of the slide.
pub(super) fn saved_limits(info: &JointInfo) -> [[Option<f64>; 2]; 2] {
    let limits = info.limits.as_deref().cloned().unwrap_or_default();
    let turn = [
        limits.has_angular_min.then_some(limits.angular_min),
        limits.has_angular_max.then_some(limits.angular_max),
    ];
    let slide = [
        limits.has_linear_min.then_some(limits.linear_min),
        limits.has_linear_max.then_some(limits.linear_max),
    ];
    [turn, slide]
}

fn joint_range(position: f64, [start, end]: [Option<f64>; 2], unit: &str) -> GuiJointRange {
    let text = |value| value_text(value, unit);
    GuiJointRange {
        start: start.map(text),
        current: text(position),
        end: end.map(text),
        ..GuiJointRange::default()
    }
}

fn saved_constraint(info: &AssemblyConstraintInfo) -> Result<GuiConstraintDraft, String> {
    let (kind, solution) = saved_kind(info)?;
    let unit = kind.value().map_or("", |(_, unit, _)| unit);
    let text = |v: f64| value_text(v, unit);
    let limits = info.limits.as_deref().cloned().unwrap_or_default();
    Ok(GuiConstraintDraft {
        kind,
        solution,
        value: saved_constraint_value(kind, info.value, unit),
        name: info.name.clone(),
        suppressed: info.suppressed,
        preview: true,
        resting: limits.has_resting,
        maximum: limits.has_max.then(|| text(limits.max)),
        minimum: limits.has_min.then(|| text(limits.min)),
        ..GuiConstraintDraft::default()
    })
}

fn saved_constraint_value(kind: GuiConstraintKind, value: f64, unit: &str) -> String {
    if unit.is_empty() {
        String::new()
    } else {
        value_text(unsigned_motion(kind, value), unit)
    }
}

/// The sign of a motion is in the solution.
const fn unsigned_motion(kind: GuiConstraintKind, value: f64) -> f64 {
    match kind {
        GuiConstraintKind::Rotation | GuiConstraintKind::RotationTranslation => value.abs(),
        _ => value,
    }
}

fn saved_kind(info: &AssemblyConstraintInfo) -> Result<(GuiConstraintKind, usize), String> {
    use GuiConstraintKind as Kind;
    let is = |solution: &str| usize::from(info.solution == solution);
    let reverse = usize::from(info.value < 0.0);
    Ok(match info.type_.as_str() {
        "mate" => (Kind::Mate, 0),
        "flush" => (Kind::Mate, 1),
        "angle" => (Kind::Angle, angle_solution(&info.solution)),
        "tangent" => (Kind::Tangent, is("outside")),
        "insert" => (Kind::Insert, is("aligned")),
        "symmetry" => (Kind::Symmetry, 0),
        "rotateRotate" => (Kind::Rotation, reverse),
        "rotateTranslate" => (Kind::RotationTranslation, reverse),
        "transitional" => (Kind::Transitional, 0),
        other => return Err(unknown_constraint_kind(&info.name, other)),
    })
}

fn unknown_constraint_kind(name: &str, other: &str) -> String {
    format!("edit {name}: expected a constraint type of Place Constraint, got {other:?}")
}

/// The record of an undirected angle has no solution name.
fn angle_solution(name: &str) -> usize {
    ANGLES.iter().position(|known| *known == name).unwrap_or(1)
}

/// A stored value in the unit of the window.
pub(in crate::runtime) fn value_text(value: f64, unit: &str) -> String {
    let shown = match unit {
        "mm" => value * 10.0,
        "deg" => value.to_degrees(),
        _ => value,
    };
    // The sum with zero removes the sign of a negative zero.
    format!("{:.3} {unit}", shown + 0.0)
}

/// The kind and the solution that a command starts with. A command for a different job has none.
pub(super) fn relationship_of(command: &str) -> Option<(GuiConstraintKind, usize)> {
    Some(match command {
        "Assembly.Constraint" => (GuiConstraintKind::Mate, 0),
        "Assembly.Flush" => (GuiConstraintKind::Mate, 1),
        "Assembly.Angle" => (GuiConstraintKind::Angle, 0),
        "Assembly.Insert" => (GuiConstraintKind::Insert, 0),
        "Assembly.Tangent" => (GuiConstraintKind::Tangent, 0),
        _ => (GuiConstraintKind::Joint(joint_kind(command)?), 0),
    })
}

fn joint_kind(command: &str) -> Option<GuiJointKind> {
    let name = command.strip_prefix("Assembly.Joint")?;
    if name.is_empty() {
        return Some(GuiJointKind::Automatic);
    }
    let mut kinds = GuiJointKind::ALL.into_iter();
    kinds.find(|kind| kind.label() == name)
}

#[cfg(test)]
#[path = "definition_tests.rs"]
mod tests;
