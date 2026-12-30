// SPDX-License-Identifier: GPL-2.0-only
//! A planar face of the solid is the profile of an extrusion (#4432).

use super::extrude_ops::{COMMAND, TITLE, accept_new, body_ends_at, one_solid};
use crate::{
    steps::part::{panel, preview_view, shared::open_part_fixture, solid_pick},
    world::BddWorld,
};
use cucumber::{given, then, when};

const UP: [f64; 3] = [0.0, 0.0, 1.0];
/// The block is 40 x 30 mm, and 20 mm high (cm).
const BASE_CM2: f64 = 4.0 * 3.0;
const HEIGHT_CM: f64 = 2.0;
/// A depth that is different from the one of the block (cm).
const DEPTH_CM: f64 = 0.7;

#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with its top planar face visible"
)]
fn given_block(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-20mm.opd");
    one_solid(world, BASE_CM2 * HEIGHT_CM);
    let top = panel::face_toward(world, UP);
    let heights = solid_pick::face_heights(world, 0, &top);
    assert_eq!(heights, [HEIGHT_CM; 2], "heights of the top face");
}

#[when("the user selects that face and starts Extrude")]
fn when_select_face_first(world: &mut BddWorld) {
    let top = panel::face_toward(world, UP);
    solid_pick::click_face(world, 0, &top);
    panel::open(world, COMMAND, TITLE);
}

#[then("the face boundary supplies the profile")]
fn then_face_is_the_profile(world: &mut BddWorld) {
    // An empty field shows "0 (min 1)", thus the number alone is not sufficient.
    panel::field_holds(world, "Profiles", "1 (min 1)");
}

/// The preview is only an area on the screen, thus also make the solid and measure it.
#[then("the preview originates at the selected face")]
fn then_starts_at_the_face(world: &mut BddWorld) {
    panel::enter(world, "Distance", &format!("{} mm", 10.0 * DEPTH_CM));
    preview_view::shown_on_a_side(world);
    accept_new(world);
    body_ends_at(world, 0, 0.0, HEIGHT_CM + DEPTH_CM);
    one_solid(world, BASE_CM2 * (HEIGHT_CM + DEPTH_CM));
}
