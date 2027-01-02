// SPDX-License-Identifier: GPL-2.0-only
//! The size of a Rotational Scale as a line in the model, which the user can drag. The line goes
//! from the pivot to the far side of the objects, thus its length and its angle change as the
//! objects do.
use super::{ANGLE, FACTOR, NORMAL_AXES, PLANES, ROTATIONAL_SCALE_SPEC, panel};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    features::{
        extrude::distance_handle::{DistanceHandle, HandleTurn, HandleUnit},
        panel_input::PanelInput,
        spec::{InitialPanelValues, prelude::eval_angle_expr_rad},
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
    vec3,
};
use oblikovati_foundation::DomainError;

/// The line for these values of the panel; none for a pivot that the objects do not go away from.
pub(crate) fn handles(
    doc: &PartDocument,
    part: &EvaluatedPart,
    values: &InitialPanelValues,
) -> Result<Vec<DistanceHandle>, DomainError> {
    let mut input = PanelInput::new(doc, part, &ROTATIONAL_SCALE_SPEC, values);
    if input.picks(panel::OBJECTS)?.is_empty() {
        return Ok(Vec::new());
    }
    let pivots = panel::pivots(&mut input)?.first().copied();
    let pivots = pivots.unwrap_or_default();
    let plane = input.choice_as(super::PLANE, &PLANES)?;
    let plane = PLANES.iter().position(|(_, name)| *name == plane);
    let normal = NORMAL_AXES[plane.unwrap_or_default()];
    let factor = input.number(FACTOR)?;
    let far = farthest(&reaches(&mut input, pivots.scale)?, normal);
    let angle = eval_angle_expr_rad(doc, &input.expression(ANGLE)?, ANGLE, 0.0)?.to_degrees();
    let handle = far.map(|far| line(pivots.handle, far, factor, (normal, angle)));
    Ok(handle.into_iter().collect())
}

/// How far each corner of the objects is from the pivot along each axis.
fn reaches(input: &mut PanelInput<'_>, pivot: [f64; 3]) -> Result<Vec<[f64; 3]>, DomainError> {
    let (scope, guid) = (input.part.scope(), input.part.document_guid());
    let mut corners = Vec::new();
    for index in input.body_indices(panel::OBJECTS)? {
        let body = input.part.evaluation().ordered_bodies().nth(index);
        let Some(Ok(all)) = body.map(|body| body.bounding_box(scope, guid)) else {
            continue;
        };
        let [low, high] = [&all[..3], &all[3..]];
        for corner in [low, high] {
            corners.push(std::array::from_fn(|axis| corner[axis] - pivot[axis]));
        }
    }
    Ok(corners)
}

/// The axis in the plane along which the objects are farthest from the pivot, and the signed
/// distance. The first axis wins when two are equal.
fn farthest(reaches: &[[f64; 3]], normal: usize) -> Option<(usize, f64)> {
    let mut far = (0, 0.0_f64);
    for axis in (0..3).filter(|axis| *axis != normal) {
        for reach in reaches.iter().map(|corner| corner[axis]) {
            if reach.abs() > far.1.abs() + GEOMETRIC_COINCIDENCE_TOL {
                far = (axis, reach);
            }
        }
    }
    (far.1.abs() > GEOMETRIC_COINCIDENCE_TOL).then_some(far)
}

/// The line of the far side after the change of the size and the turn about the axis `normal`.
fn line(
    base: [f64; 3],
    (axis, reach): (usize, f64),
    factor: f64,
    (normal, degrees): (usize, f64),
) -> DistanceHandle {
    let turn = turn_about(normal, (axis, reach));
    DistanceHandle {
        field: FACTOR,
        base,
        direction: turned(&turn, degrees),
        length: reach.abs() * factor,
        ratio: 1.0 / reach.abs(),
        unit: HandleUnit::Scale,
        turn: Some(turn),
    }
}

fn turn_about(normal: usize, (axis, reach): (usize, f64)) -> HandleTurn {
    let (mut rest, mut turn_axis) = ([0.0; 3], [0.0; 3]);
    (rest[axis], turn_axis[normal]) = (reach.signum(), 1.0);
    HandleTurn {
        field: ANGLE,
        axis: turn_axis,
        rest,
    }
}

fn turned(turn: &HandleTurn, degrees: f64) -> [f64; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let across = vec3::cross(turn.axis, turn.rest);
    vec3::add(vec3::scale(turn.rest, cos), vec3::scale(across, sin))
}
