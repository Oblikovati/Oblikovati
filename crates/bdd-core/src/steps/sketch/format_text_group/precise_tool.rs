// SPDX-License-Identifier: GPL-2.0-only
//! The Point command with Precise Input in the live window (#4430). Each step uses the mouse and
//! the keys, and then compares the points of the sketch and the texts of the view.

use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::wait::wait_for;
use crate::world::BddWorld;
use oblikovati_api::wire::SketchEntityInfo;
use std::time::Duration;

pub type Place = [f64; 2];

/// The place of the scenarios, in millimeters.
pub const TYPED: Place = [5.0, 6.0];

pub const CHANGE_TIME: Duration = Duration::from_millis(3000);

/// The scenario state has the pixel of the triad under this name.
pub const TRIAD_NOTE: &str = "triad_pixel";

// tol:spatial a typed position goes through no solver; this is far below the shown digits, in cm.
pub const SAME_CM: f64 = 1e-6;

pub const MM_PER_CM: f64 = 10.0;

/// The defining points of an entity, in centimeters.
pub fn ends_of(entity: &SketchEntityInfo) -> Vec<Place> {
    let points = entity.points.iter().flatten().flatten();
    points
        .filter_map(|at| Some([*at.first()?, *at.get(1)?]))
        .collect()
}

/// The places of all points of the sketch, in millimeters.
pub fn points(world: &BddWorld) -> Vec<Place> {
    let entities = active_sketch_entities(world).into_iter();
    let points = entities.filter(|entity| entity.kind == "point");
    let place = |entity: SketchEntityInfo| {
        let ends = ends_of(&entity);
        Some(ends.first()?.map(|part| part * MM_PER_CM))
    };
    points.filter_map(place).collect()
}

/// Two places in millimeters are the same point.
pub fn is_same(first: Place, second: Place) -> bool {
    (first[0] - second[0]).hypot(first[1] - second[1]) < SAME_CM * MM_PER_CM
}

pub fn has_point(world: &BddWorld, place: Place) -> bool {
    points(world).iter().any(|at| is_same(*at, place))
}

/// The sketch gets, or loses, its point at `at`, in millimeters.
pub fn point_is_there(world: &BddWorld, at: Place, there: bool) {
    let done = wait_for(CHANGE_TIME, || {
        (has_point(world, at) == there).then_some(())
    });
    let found = || points(world);
    done.unwrap_or_else(|| {
        panic!(
            "point at {at:?}: expected there = {there}, got {:?}",
            found()
        )
    });
}

/// Check the point of an earlier Precise Input step; false in a scenario without that window.
///
/// # Example
/// `sketch::typed_point_returned(world)`
pub fn typed_point_returned(world: &BddWorld) -> bool {
    let is_typed = world.sketch.kv.contains_key(TRIAD_NOTE);
    if is_typed {
        point_is_there(world, TYPED, true);
    }
    is_typed
}
