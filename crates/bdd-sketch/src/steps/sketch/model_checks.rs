// SPDX-License-Identifier: GPL-2.0-only
//! The bodies, the sketches and the camera of the document around the edited sketch (#4430).

use crate::{
    steps::sketch3d::shared_live::{list_sketches3d, sketch3d_entities},
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::{json::EmptyObject, wire::SketchInfo};
use std::time::Duration;

const SETTLE_TIME: Duration = Duration::from_secs(3);
/// The direction of an oblique view has no part along an axis that is larger than this.
const OBLIQUE: f64 = 0.95;

pub(super) fn settles(is_right: impl Fn() -> bool, message: impl FnOnce() -> String) {
    let settled = wait_for(SETTLE_TIME, || is_right().then_some(()));
    assert!(settled.is_some(), "{}", message());
}

/// All solid bodies of the part are visible, or all are hidden. The part has one at minimum.
///
/// # Example
/// `model_checks::bodies_are_shown(world, false)`
pub(super) fn bodies_are_shown(world: &BddWorld, shown: bool) {
    let visible = || -> Vec<bool> {
        let client = world.client().expect("wire client");
        let listed = client.body().list(&EmptyObject::default());
        let bodies = listed.expect("body.list").bodies.unwrap_or_default();
        let solids = bodies.into_iter().filter(|body| body.solid);
        solids.map(|body| body.visible).collect()
    };
    settles(
        || !visible().is_empty() && visible().iter().all(|body| *body == shown),
        || {
            format!(
                "solid bodies: expected visible = {shown}, got {:?}",
                visible()
            )
        },
    );
}

fn sketches(world: &BddWorld) -> Vec<SketchInfo> {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    listed.sketches.unwrap_or_default()
}

/// The sketch named `name` is visible, or it is hidden.
///
/// # Example
/// `model_checks::sketch_is_shown(world, "Sketch2", false)`
pub(super) fn sketch_is_shown(world: &BddWorld, name: &str, shown: bool) {
    let has = |row: &SketchInfo| row.name == name && row.visible == shown;
    settles(
        || sketches(world).iter().any(has),
        || {
            format!(
                "{name}: expected visible = {shown}, got {:?}",
                sketches(world)
            )
        },
    );
}

/// The user edits the sketch named `name`.
///
/// # Example
/// `model_checks::edited_sketch_is(world, "Sketch2")`
pub(super) fn edited_sketch_is(world: &BddWorld, name: &str) {
    let is_edited = |row: &SketchInfo| row.name == name && row.editing;
    settles(
        || sketches(world).iter().any(is_edited),
        || format!("{name}: expected in edit, got {:?}", sketches(world)),
    );
}

/// The 3D sketches have `count` curves together.
///
/// # Example
/// `model_checks::has_3d_curves(world, 2)`
pub(super) fn has_3d_curves(world: &BddWorld, count: usize) {
    let number = || -> usize {
        let sketches = list_sketches3d(world).into_iter();
        let rows = sketches.flat_map(|sketch| sketch3d_entities(world, sketch.index));
        rows.filter(|row| !row.kind.contains("point")).count()
    };
    settles(
        || number() == count,
        || format!("3D curves: expected {count}, got {}", number()),
    );
}

/// The camera looks along no axis of the model.
///
/// # Example
/// `model_checks::view_is_oblique(world)`
pub(super) fn view_is_oblique(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.getCamera");
    let (eye, target) = (&camera.eye, &camera.target);
    let toward = [eye.x - target.x, eye.y - target.y, eye.z - target.z];
    let length = toward.iter().map(|part| part * part).sum::<f64>().sqrt();
    let along = toward
        .iter()
        .fold(0.0, |most: f64, part| most.max(part.abs()));
    assert!(
        length > 0.0 && along / length < OBLIQUE,
        "camera: expected an oblique view, got the direction {toward:?}"
    );
}
