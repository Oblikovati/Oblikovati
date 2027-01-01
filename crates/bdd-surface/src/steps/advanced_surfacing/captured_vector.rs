// SPDX-License-Identifier: GPL-2.0-only
//! The vector of the view in a captured prompt (#4405).
use super::geometry_probe::{Point3, distance};
use crate::{steps::shell::live_controls::nodes, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// The capture tells this fact, and the application shows the numbers.
const SHOWN: &str = " The current view vector is shown.";
const LABEL: &str = "Vector: (";
/// The prompt has three digits for each number.
const DIGITS: f64 = 2e-3; // tol:display

/// Check the vector of the prompt when the capture tells about it. The reply is the other text.
pub(super) fn check_view_vector(world: &BddWorld, text: &str) -> String {
    if !text.contains(SHOWN) {
        return text.into();
    }
    let camera = world.client().expect("wire client").view().camera();
    let camera = camera.expect("view.camera");
    let eye = [camera.eye.x, camera.eye.y, camera.eye.z];
    let target = [camera.target.x, camera.target.y, camera.target.z];
    let length = distance(eye, target);
    let along: Point3 = std::array::from_fn(|axis| (target[axis] - eye[axis]) / length);
    let shown = wait_for(Duration::from_secs(3), || {
        nodes(world).iter().find_map(|node| vector_in(&node.name))
    });
    let shown = shown.unwrap_or_else(|| panic!("expected {LABEL:?} in the prompt"));
    assert!(
        distance(shown, along) < DIGITS,
        "expected {along:?}, got {shown:?}"
    );
    text.replace(SHOWN, "")
}

/// # Example
/// `assert_eq!(vector_in("Vector: (0.5 1 2)"), Some([0.5, 1.0, 2.0]));`
fn vector_in(name: &str) -> Option<Point3> {
    let (_, rest) = name.split_once(LABEL)?;
    let (numbers, _) = rest.split_once(')')?;
    let numbers = numbers.split(' ').map(|number| number.parse().ok());
    numbers.collect::<Option<Vec<f64>>>()?.try_into().ok()
}

#[cfg(test)]
#[path = "captured_vector_tests.rs"]
mod tests;
