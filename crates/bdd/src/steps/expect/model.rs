// SPDX-License-Identifier: GPL-2.0-only
//! Checks of the active document, its solid bodies, and the camera.

use crate::{steps::shell::active_document_type, world::BddWorld};
use oblikovati_api::{json::EmptyObject, wire::BodyInfo};

// tol:angular a standard view is exact; the value absorbs the round-off of the wire numbers.
const VIEW_AXIS_TOLERANCE: f64 = 1e-6;

fn solids(world: &BddWorld) -> Vec<BodyInfo> {
    let client = world.client().expect("wire client");
    let listed = client.body().list(&EmptyObject::default());
    let bodies = listed.expect("body.list").bodies.unwrap_or_default();
    bodies.into_iter().filter(|body| body.solid).collect()
}

/// The active document has `count` solid bodies.
///
/// # Example
/// `expect::solid_count(world, 1)`
pub(crate) fn solid_count(world: &BddWorld, count: usize) {
    let found = solids(world).len();
    assert_eq!(found, count, "solid bodies: expected {count}, got {found}");
}

/// The active document has a visible solid body.
///
/// # Example
/// `expect::solid_visible(world)`
pub(crate) fn solid_visible(world: &BddWorld) {
    let bodies = solids(world);
    let shown = bodies.iter().any(|body| body.visible);
    assert!(
        shown,
        "solid bodies: expected a visible one, got {bodies:?}"
    );
}

/// The active document has the wire type `kind`: `part`, `assembly`, or `drawing`.
///
/// # Example
/// `expect::active_document(world, "part")`
pub(crate) fn active_document(world: &BddWorld, kind: &str) {
    let found = active_document_type(world);
    assert_eq!(found.as_deref(), Some(kind), "type of the active document");
}

/// The camera looks at the model from the side `side` of the view cube.
///
/// # Example
/// `expect::standard_view(world, "top")`
pub(crate) fn standard_view(world: &BddWorld, side: &str) {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.getCamera");
    let (eye, target) = (&camera.eye, &camera.target);
    let toward = [eye.x - target.x, eye.y - target.y, eye.z - target.z];
    let length = toward.iter().map(|part| part * part).sum::<f64>().sqrt();
    let along: f64 = toward.iter().zip(cube_side(side)).map(|(a, b)| a * b).sum();
    assert!(
        length > 0.0 && 1.0 - along / length <= VIEW_AXIS_TOLERANCE,
        "camera: expected the {side} view, got the direction {toward:?}"
    );
}

/// The model Y axis points up, and the front side is at positive Z.
fn cube_side(side: &str) -> [f64; 3] {
    match side {
        "top" => [0.0, 1.0, 0.0],
        "bottom" => [0.0, -1.0, 0.0],
        "front" => [0.0, 0.0, 1.0],
        "back" => [0.0, 0.0, -1.0],
        "right" => [1.0, 0.0, 0.0],
        "left" => [-1.0, 0.0, 0.0],
        other => panic!("view side {other:?}: expected top, bottom, front, back, right, or left"),
    }
}
