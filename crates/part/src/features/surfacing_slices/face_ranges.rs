// SPDX-License-Identifier: GPL-2.0-only
//! The numbers of faces of the freeform primitives have limits, and a panel changes a number
//! outside them to the nearest limit (#4405).
use super::panel_parts::number;
use crate::{
    feature::freeform::{
        MAX_BOX_FACES, MAX_CYLINDER_FACES, MAX_SPHERE_SUBDIVISIONS, MAX_TORUS_FACES,
        MIN_CYLINDER_DIAMETER_FACES, MIN_TORUS_FACES,
    },
    features::{quantity_check::extract_quantity_value, spec::InitialPanelValues},
};
use oblikovati_parameters::ParameterSheet;

/// The limits of the definition for a field, or nothing for a field that is no number of faces.
fn limits(command: &str, field: &str) -> Option<[u32; 2]> {
    match (command, field) {
        ("Freeform.Cylinder", "around") => Some([MIN_CYLINDER_DIAMETER_FACES, MAX_CYLINDER_FACES]),
        ("Freeform.Cylinder", "along") => Some([1, MAX_CYLINDER_FACES]),
        ("Freeform.Torus", "around" | "along") => Some([MIN_TORUS_FACES, MAX_TORUS_FACES]),
        ("Freeform.Sphere", "around" | "along") => Some([1, MAX_SPHERE_SUBDIVISIONS]),
        ("Freeform.Box" | "Freeform.Plane", "faces") => Some([1, MAX_BOX_FACES]),
        _ => None,
    }
}

/// Put the number of `field` into its limits.
pub(super) fn follow_edit(
    command: &str,
    field: &str,
    values: &mut InitialPanelValues,
    sheet: &ParameterSheet,
) {
    let Some(limits) = limits(command, field) else {
        return;
    };
    let given = values
        .get(field)
        .and_then(|value| extract_quantity_value(value, sheet));
    // A text that is no number stays, and its field shows the reason.
    let Some((Ok(given), _)) = given else {
        return;
    };
    let [least, most] = limits.map(f64::from);
    let inside = given.value.clamp(least, most);
    if inside != given.value {
        values.insert(field.into(), number(inside));
    }
}

#[cfg(test)]
#[path = "face_ranges_tests.rs"]
mod tests;
