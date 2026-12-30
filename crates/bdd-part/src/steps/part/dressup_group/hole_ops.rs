// SPDX-License-Identifier: GPL-2.0-only
//! The Hole panel, and the material that a hole removes (#4401).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{body_volume_cm3, dot, planar_faces},
            preview_view,
        },
    },
    world::BddWorld,
};
use std::f64::consts::PI;

pub(super) const HOLE: &str = "Hole1";
pub(super) const TITLE: &str = "Hole";
pub(super) const END: &str = "Termination";
pub(super) const STOP: &str = "Termination Surface";
pub(super) const DIAMETER: &str = "Diameter";
pub(super) const SEAT_DIAMETER: &str = "Seat Diameter";
/// The depth (cm) of a new stepped seat in the panel.
const SEAT_DEPTH: f64 = 0.3;

pub(super) fn cylinder_cm3(diameter: f64, depth: f64) -> f64 {
    PI / 4.0 * diameter.powi(2) * depth
}

/// What a stepped seat of 6 mm removes around a bore of 4 mm.
pub(super) fn stepped_seat_cm3() -> f64 {
    cylinder_cm3(0.6, SEAT_DEPTH) - cylinder_cm3(0.4, SEAT_DEPTH)
}

/// What a conical seat of 6 mm and 90 degrees removes around a bore of 4 mm.
pub(super) fn conical_seat_cm3() -> f64 {
    let (wide, narrow): (f64, f64) = (0.3, 0.2);
    let depth = wide - narrow;
    let cone = PI * depth / 3.0 * (wide.powi(2) + wide * narrow + narrow.powi(2));
    cone - cylinder_cm3(0.4, depth)
}

/// The length (cm) of the material below the circular end of the part.
pub(super) fn depth_below_end(world: &BddWorld) -> f64 {
    let faces = planar_faces(world, 0);
    // A hole adds a second circle to the end face.
    let end = faces
        .iter()
        .find(|face| face.loop_edges.iter().all(|edges| *edges == 1));
    let axis = end.expect("a planar face with only circular edges").normal;
    let level = faces.iter().filter(|it| dot(it.normal, axis).abs() > 0.5);
    let places = level.map(|face| face.offset * dot(face.normal, axis));
    let (low, high) = places.fold((f64::MAX, f64::MIN), |(low, high), place| {
        (low.min(place), high.max(place))
    });
    high - low
}

pub(super) fn reopen(world: &mut BddWorld) {
    panel::reopen(world, HOLE, TITLE);
}

/// Accept the panel; the changed hole must have no fault.
pub(super) fn accept(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    panel::healthy(world, HOLE);
}

pub(super) fn accept_and_reopen(world: &mut BddWorld) {
    accept(world);
    reopen(world);
}

/// Hole1 is a straight bore through the part. Its volume is kept to compare a changed hole.
pub(super) fn through_hole(world: &mut BddWorld, diameter: &str) {
    reopen(world);
    for (field, value) in [(DIAMETER, diameter), (END, "Through All")] {
        panel::field_holds(world, field, value);
    }
    expect::radio_chosen(world, "Simple");
    expect::radio_chosen(world, "None");
    panel::cancel(world, TITLE);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

/// Give the through hole of 3 mm a diameter of 4 mm, and keep the volume of the part.
pub(super) fn widen_to_four(world: &mut BddWorld) {
    let before = kept_volume(world);
    reopen(world);
    panel::enter(world, DIAMETER, "4 mm");
    accept(world);
    let depth = depth_below_end(world);
    let more = cylinder_cm3(0.4, depth) - cylinder_cm3(0.3, depth);
    panel::volume_near(world, before - more);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

pub(super) fn kept_volume(world: &BddWorld) -> f64 {
    let kept = world.part.last_volume_cm3;
    kept.expect("a volume from a step before this one")
}

/// Choose the stepped seat with this diameter.
pub(super) fn stepped_seat(world: &mut BddWorld, diameter: &str) {
    panel::press(world, "Counterbore", "radio button");
    panel::enter(world, SEAT_DIAMETER, diameter);
}

pub(super) fn blind_eight(world: &mut BddWorld) {
    reopen(world);
    panel::choose(world, END, "Distance");
    panel::enter(world, "Depth", "8 mm");
}

/// Give a box this state. A click on a box that has it already would change it.
pub(super) fn check(world: &mut BddWorld, name: &str) {
    panel::reveal(world, name);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_checked = nodes.iter().any(|it| it.name == name && it.checked);
    if !is_checked {
        panel::press(world, name, "check box");
    }
    expect::widget_checked(world, &[name], true);
}

/// The panel refuses the values, and tells why.
pub(super) fn cannot_accept(world: &mut BddWorld, reason: &str) {
    expect::text_shown(world, &[reason]);
    expect::widget_enabled(world, &["OK"], false);
}

pub(super) fn can_accept(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}
