// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Non-p Scale and Rotational Scale.
use super::{
    super::{
        object_copy::{KIND_OBJECT_COPY, ObjectSource, scale_factor, three},
        source_args::SourceArgs,
    },
    ANGLE, AXIS_PLANE, DIVISIONS, FACTOR, KIND_AXIS_SCALE, KIND_ROTATIONAL_SCALE, NORMAL_AXES,
    PIVOT, PLANE, PLANES, ROTATE_PIVOT, SCALES, SOURCE, STEP,
};
use crate::{
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
    },
    surfacing::{
        object_change::{ObjectChange, ScaleAxes},
        object_placement::ObjectPlacement,
    },
};
use serde_json::Value;

pub(crate) const AXIS_SCALE_ARGS: ArgTable = ArgTable {
    text: &[AXIS_PLANE],
    list: &[SCALES, PIVOT],
    object: &[SOURCE],
    ..NO_ARGS
};
pub(crate) const ROTATIONAL_SCALE_ARGS: ArgTable = ArgTable {
    integer: &[STEP, DIVISIONS],
    text: &[FACTOR, ANGLE],
    list: &[PIVOT, ROTATE_PIVOT],
    object: &[SOURCE],
    choice: &[(PLANE, &[PLANES[0].1, PLANES[1].1, PLANES[2].1])],
    ..NO_ARGS
};

/// Change the size of an object in X, Y and Z about a pivot.
pub(crate) fn add_axis_scale(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_AXIS_SCALE;
    let given = SourceArgs { args, kind };
    let read = |text: &str, label: &str| scale_factor(doc, text, label);
    let placement = ObjectPlacement {
        scale: three(given, SCALES, 1.0, read)?,
        ..Default::default()
    };
    let axes = scale_axes(doc, eval, given)?;
    let source = ObjectSource::read(doc, eval, given)?;
    let [_, pivot] = pivots(doc, eval, (given, &source))?;
    source.scaled(doc, kind, placement, ([pivot; 2], axes))
}

/// The place of the turn and the place of the scale: the given ones, or those of the object.
fn pivots(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (given, source): (SourceArgs<'_>, &ObjectSource),
) -> Result<[[f64; 3]; 2], DomainError> {
    if let Some(pivot) = given.vector(PIVOT)? {
        return Ok([given.vector(ROTATE_PIVOT)?.unwrap_or(pivot), pivot]);
    }
    let part = eval.evaluate(doc)?;
    let slot = source.feature().and_then(|id| part.slot_from(id));
    let own = slot.map(|slot| part.slot_pivots(doc, slot));
    let own = own.unwrap_or_default();
    Ok([own.rotate, own.scale])
}

/// The axes that the plane has now; none when the scale goes along the axes of the part.
fn scale_axes(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    given: SourceArgs<'_>,
) -> Result<Option<ScaleAxes>, DomainError> {
    let Some(plane) = given.text(AXIS_PLANE) else {
        return Ok(None);
    };
    let found = eval.evaluate(doc)?.item_axes(doc, plane);
    let refuse = |cause| wire_err(format!("{} {plane:?}", given.label(AXIS_PLANE)), cause);
    let [_, x_axis, y_axis] = found.map_err(refuse)?;
    Ok(Some(ScaleAxes {
        plane: plane.to_owned(),
        x_axis,
        y_axis,
    }))
}

/// Change the size of an object in a plane, and turn it in that plane, about a pivot.
pub(crate) fn add_rotational_scale(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_ROTATIONAL_SCALE;
    let given = SourceArgs { args, kind };
    let placement = spiral_placement(doc, given)?;
    let source = ObjectSource::read(doc, eval, given)?;
    let pivots = pivots(doc, eval, (given, &source))?;
    if given.count(STEP, 0)? == 0 {
        return source.scaled(doc, kind, placement, (pivots, None));
    }
    let placed = ObjectChange::new(&placement, pivots, None).placed();
    let placed = placed.map_err(|cause| wire_err(given.label(PIVOT), cause))?;
    source.copy(doc, KIND_OBJECT_COPY, placed)
}

/// The change of the whole operation, or its part for one of the copies.
fn spiral_placement(
    doc: &PartDocument,
    given: SourceArgs<'_>,
) -> Result<ObjectPlacement, DomainError> {
    let factor = given.text(FACTOR).unwrap_or("1");
    let factor = scale_factor(doc, factor, &given.label(FACTOR))?;
    let angle = given.text(ANGLE).unwrap_or("0 deg");
    let angle = eval_angle_expr_rad(doc, angle, &given.label(ANGLE), 0.0)?.to_degrees();
    let plane = given.choice_or_first(PLANE, &PLANES)?;
    let plane = PLANES.iter().position(|(_, name)| *name == plane);
    let share = share_of_step(given, factor)?;
    let (mut scale, mut rotation) = ([factor.powf(share); 3], [0.0; 3]);
    let normal = NORMAL_AXES[plane.unwrap_or_default()];
    (scale[normal], rotation[normal]) = (1.0, angle * share);
    Ok(ObjectPlacement {
        rotation,
        scale,
        ..Default::default()
    })
}

/// The object itself gets the whole change. Equal factors need a scale that is more than 0.
fn share_of_step(given: SourceArgs<'_>, factor: f64) -> Result<f64, DomainError> {
    let [step, divisions] = [given.count(STEP, 0)?, given.count(DIVISIONS, 1)?];
    if step == 0 {
        return Ok(1.0);
    }
    if step >= divisions {
        let subject = format!("{} {step}", given.label(STEP));
        return Err(wire_err(
            subject,
            format!("less than {divisions} divisions"),
        ));
    }
    match factor > 0.0 {
        true => Ok(step as f64 / divisions as f64),
        false => {
            let subject = format!("{} {factor}", given.label(FACTOR));
            Err(wire_err(subject, "a scale of more than 0 for copies"))
        }
    }
}
