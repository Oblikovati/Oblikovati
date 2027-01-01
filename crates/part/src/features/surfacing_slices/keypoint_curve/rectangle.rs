// SPDX-License-Identifier: GPL-2.0-only
//! Rectangle: four lines from two corners, or from one corner with a width and a height (#4405).
use super::{KIND_KEYPOINT_CURVE, chain::Part, chain::polyline};
use crate::{
    features::{panel_input::PanelInput, wire_helpers::wire_err},
    tolerances::CONFUSION_TOL,
    vec3::{add, cross, dot, norm, normalize, scale, sub},
};
use oblikovati_foundation::DomainError;

/// The sides follow the X axis of the part, or its Y axis when X is the normal.
fn side_directions(normal: [f64; 3]) -> Option<[[f64; 3]; 2]> {
    let normal = normalize(normal, CONFUSION_TOL)?;
    let along = match normal[0].abs() <= normal[1].abs().max(normal[2].abs()) {
        true => [1.0, 0.0, 0.0],
        false => [0.0, 1.0, 0.0],
    };
    let flat = sub(along, scale(normal, dot(along, normal)));
    let width = normalize(flat, CONFUSION_TOL)?;
    Some([width, cross(normal, width)])
}

/// The four lines. A negative size goes to the other side of the corner.
fn sides(corner: [f64; 3], [width, height]: [[f64; 3]; 2]) -> Result<Vec<Part>, String> {
    if norm(width) <= CONFUSION_TOL || norm(height) <= CONFUSION_TOL {
        let sizes = [norm(width), norm(height)];
        return Err(format!("{sizes:?} cm: Width and height must be non-zero"));
    }
    let right = add(corner, width);
    polyline(
        &[corner, right, add(right, height), add(corner, height)],
        true,
    )
}

/// The lines of the rectangle. The second corner goes to the plane of the first one.
pub(super) fn rectangle(input: &mut PanelInput<'_>) -> Result<Vec<Part>, DomainError> {
    let normal = input.axis_or("axis", "origin/axis/z")?.direction;
    let directions = side_directions(normal).ok_or_else(|| input.refuse("axis", "a direction"))?;
    let points = input.points("points")?;
    let sizes = match points.as_slice() {
        [_] => [input.length_cm("width")?, input.length_cm("height")?],
        [first, second] => directions.map(|along| dot(sub(*second, *first), along)),
        _ => return Err(input.refuse("points", "one corner or two corners")),
    };
    let [width, height] = [0, 1].map(|side| scale(directions[side], sizes[side]));
    let lines = sides(points[0], [width, height]);
    lines.map_err(|cause| wire_err(format!("{KIND_KEYPOINT_CURVE} Rectangle"), cause))
}

#[cfg(test)]
#[path = "rectangle_tests.rs"]
mod tests;
