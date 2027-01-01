// SPDX-License-Identifier: GPL-2.0-only
//! The size of a Rotational Scale as a line in the model, which the user can drag. The line goes
//! from the pivot to the far side of the objects, thus its length changes as the objects do.
use super::{FACTOR, NORMAL_AXES, PIVOT, PLANES, ROTATIONAL_SCALE_SPEC, panel};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    features::{
        extrude::distance_handle::{DistanceHandle, HandleUnit},
        panel_input::PanelInput,
        spec::InitialPanelValues,
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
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
    let base = input.points(PIVOT)?.pop().unwrap_or_default();
    let plane = input.choice_as(super::PLANE, &PLANES)?;
    let plane = PLANES.iter().position(|(_, name)| *name == plane);
    let normal = NORMAL_AXES[plane.unwrap_or_default()];
    let factor = input.number(FACTOR)?;
    let far = farthest(&reaches(&mut input, base)?, normal);
    Ok(far.map(|far| line(base, far, factor)).into_iter().collect())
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

fn line(base: [f64; 3], (axis, reach): (usize, f64), factor: f64) -> DistanceHandle {
    let mut direction = [0.0; 3];
    direction[axis] = reach.signum();
    DistanceHandle {
        field: FACTOR,
        base,
        direction,
        length: reach.abs() * factor,
        ratio: 1.0 / reach.abs(),
        unit: HandleUnit::Scale,
    }
}
