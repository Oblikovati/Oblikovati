// SPDX-License-Identifier: GPL-2.0-only
//! The relation of one constraint record.

use super::{
    equation::Motion,
    extras::ConstraintExtras,
    pose::{Pose, direction_in_component},
    primitive::{Form, Primitive},
    relation::{self, MateSense, Relation, RelationId},
    resolve::{Anchor, GeometrySource},
    vector::{Vec3, cross, dot, unit, unit_beside},
};
use crate::{document::AssemblyDocument, document_ops::doc_err, eval::ComponentSnapshotRegistry};
use oblikovati_api::wire::{AssemblyConstraintInfo, ConstraintGeomRef};
use oblikovati_foundation::DomainError;
use std::f64::consts::TAU;

/// Build the equations of `row` on the present geometry of its components. A custom constraint has
/// no equations, because an add-in solves it.
pub(crate) fn constraint_relation(
    source: &GeometrySource<'_>,
    row: &AssemblyConstraintInfo,
    extras: &ConstraintExtras,
) -> Result<Relation, DomainError> {
    let a = source.anchor(&row.a)?;
    let b = source.anchor(&row.b)?;
    require_two_bodies(&row.name, a.body, b.body)?;
    let third = match &extras.third {
        Some(reference) => Some(source.anchor(reference)?),
        None => None,
    };
    let base = Relation::new(RelationId::Constraint(row.id), a, b, Vec::new());
    by_kind(base, row, extras, third)
        .map_err(|cause| doc_err("constraint", format!("{:?}: {cause}", row.name)))
}

pub(crate) fn require_two_bodies(name: &str, a: u64, b: u64) -> Result<(), DomainError> {
    if a != b {
        return Ok(());
    }
    let expected = "expected geometry of two different components";
    Err(doc_err(
        "relationship",
        format!("{name:?} on occurrence {a} two times: {expected}"),
    ))
}

fn by_kind(
    base: Relation,
    row: &AssemblyConstraintInfo,
    extras: &ConstraintExtras,
    third: Option<Anchor>,
) -> Result<Relation, String> {
    let v = held_value(row);
    match row.type_.as_str() {
        "mate" => relation::mate(base, v, mate_sense(&row.solution)?),
        "flush" => relation::flush(base, v),
        "angle" => angle(base, v, extras, third),
        "tangent" => relation::tangent(base, row.solution == "inside", v),
        "insert" => relation::insert(base, v, row.solution == "aligned", extras.lock_rotation),
        "symmetry" => relation::symmetry(base, third.ok_or("symmetry: expected a plane")?),
        "transitional" => relation::contact(base),
        kind => coupled_by_kind(base, kind, v),
    }
}

fn coupled_by_kind(base: Relation, kind: &str, value: f64) -> Result<Relation, String> {
    match kind {
        "rotateRotate" => relation::coupled(base, [Motion::Turn, Motion::Turn], value),
        "rotateTranslate" => relation::coupled(base, [Motion::Turn, Motion::Shift], value / TAU),
        "translateTranslate" => relation::coupled(base, [Motion::Shift, Motion::Shift], value),
        _ => Ok(base),
    }
}

/// The offset or the angle inside the limits of the constraint.
fn held_value(row: &AssemblyConstraintInfo) -> f64 {
    let Some(limits) = &row.limits else {
        return row.value;
    };
    let low = if limits.has_min {
        limits.min
    } else {
        f64::NEG_INFINITY
    };
    let high = if limits.has_max {
        limits.max
    } else {
        f64::INFINITY
    };
    row.value.max(low).min(high)
}

/// Read the solution of a mate; an empty text is the default of the API.
pub(crate) fn mate_sense(solution: &str) -> Result<MateSense, String> {
    match solution {
        "" | "opposed" => Ok(MateSense::Opposed),
        "aligned" => Ok(MateSense::Aligned),
        "undirected" => Ok(MateSense::Undirected),
        other => Err(format!(
            "mate solution {other:?}: expected \"opposed\", \"aligned\", or \"undirected\""
        )),
    }
}

fn angle(
    base: Relation,
    value: f64,
    extras: &ConstraintExtras,
    third: Option<Anchor>,
) -> Result<Relation, String> {
    let captured = extras.about.map(|along| Anchor {
        body: base.a.body,
        primitive: Primitive::new(Form::Axis, [0.0; 3], along, 0.0),
    });
    match third.or(captured) {
        Some(about) => relation::swing(base, about, value),
        None => relation::opening(base, value),
    }
}

/// The axis of a new directed angle in the frame of the side `a`: square to both directions. Two
/// parallel directions do not have one, thus the axis is one that the components can turn about.
pub(crate) fn directed_axis(
    source: &GeometrySource<'_>,
    [a, b]: [&ConstraintGeomRef; 2],
) -> Result<[f64; 3], DomainError> {
    let (doc, components) = (source.doc, source.components);
    let sides = [source.anchor(a)?, source.anchor(b)?];
    let pose = super::state::pose_of(doc, sides[0].body)?;
    let far: Pose = super::state::pose_of(doc, sides[1].body)?;
    let first = sides[0].primitive.placed(&pose);
    let second = sides[1].primitive.placed(&far);
    let axis = match unit(cross(first.along, second.along)) {
        Some(axis) => axis,
        None => {
            let bodies = [sides[1].body, sides[0].body];
            free_axis(doc, components, bodies, first.along)?.unwrap_or(first.across)
        }
    };
    Ok(direction_in_component(&pose, axis))
}

/// The free turn of the first component that has one, nearest to square to `along`.
fn free_axis(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    bodies: [u64; 2],
    along: Vec3,
) -> Result<Option<Vec3>, DomainError> {
    let health = super::assess(doc, components)?;
    let rows = health.occurrences.unwrap_or_default();
    let turns = bodies.iter().flat_map(|body| {
        let own = rows.iter().filter(|row| row.occurrence == *body);
        own.flat_map(|row| row.rotation_axes.iter().flatten())
    });
    let axes = turns.map(|axis| [axis.x, axis.y, axis.z]);
    let slope = |axis: &Vec3| dot(*axis, along).abs();
    let best = axes.min_by(|a, b| slope(a).total_cmp(&slope(b)));
    Ok(best.and_then(|axis| unit_beside(axis, along)))
}
