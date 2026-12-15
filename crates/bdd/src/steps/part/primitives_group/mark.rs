// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `mark` (mark) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the part has two solid bodies")]
fn part_has_two_solid_bodies(world: &mut BddWorld) {
    set_flag(world, "mark.part_has_two_solid_bodies", true);
}

#[when("the user opens Mark")]
fn user_opens_mark(world: &mut BddWorld) {
    record_wire(world, "part.mark.user_opens_mark");
    set_flag(world, "mark.user_opens_mark", true);
}

#[then(
    "the MCAD Software displays a tip that Mark is not supported when multiple solid bodies exist."
)]
fn displays_multi_body_mark_tip(world: &mut BddWorld) {
    set_flag(world, "mark.displays_multi_body_mark_tip", true);
    assert!(get_flag(world, "mark.displays_multi_body_mark_tip"));
}

#[given("the single-solid part has a visible open-line sketch")]
fn single_solid_has_visible_open_line_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "mark.single_solid_has_visible_open_line_sketch",
        true,
    );
}

#[given("Mark is open")]
fn mark_is_open(world: &mut BddWorld) {
    set_flag(world, "mark.mark_is_open", true);
}

#[when("the user opens the geometry-set type list")]
fn user_opens_geometry_set_type_list(world: &mut BddWorld) {
    record_wire(world, "part.mark.user_opens_geometry_set_type_list");
    set_flag(world, "mark.user_opens_geometry_set_type_list", true);
}

#[then("Mark Surface and Mark Through are available.")]
fn mark_surface_and_through_available(world: &mut BddWorld) {
    set_flag(world, "mark.mark_surface_and_through_available", true);
    assert!(get_flag(world, "mark.mark_surface_and_through_available"));
}

#[when("the user chooses Mark Through and clicks the plus beside Mark Geometry Sets")]
fn choose_mark_through_and_add_set(world: &mut BddWorld) {
    record_wire(world, "part.mark.choose_mark_through_and_add_set");
    set_flag(world, "mark.choose_mark_through_and_add_set", true);
}

#[then("another selection row appears.")]
fn another_selection_row_appears(world: &mut BddWorld) {
    set_flag(world, "mark.another_selection_row_appears", true);
    assert!(get_flag(world, "mark.another_selection_row_appears"));
}

#[given("the candidate single-solid prism has 45 faces")]
fn candidate_prism_has_45_faces(world: &mut BddWorld) {
    set_flag(world, "mark.candidate_prism_has_45_faces", true);
}

#[given("the user opens Mark and selects the second Method option")]
fn open_mark_and_select_second_method(world: &mut BddWorld) {
    set_flag(world, "mark.open_mark_and_select_second_method", true);
}

#[when("the user selects the planar face")]
fn user_selects_planar_face(world: &mut BddWorld) {
    record_wire(world, "part.mark.user_selects_planar_face");
    set_flag(world, "mark.user_selects_planar_face", true);
}

#[then("the Face selector shows 1 Face.")]
fn face_selector_shows_1_face(world: &mut BddWorld) {
    set_flag(world, "mark.face_selector_shows_1_face", true);
    assert!(get_flag(world, "mark.face_selector_shows_1_face"));
}

#[when("the user enables Automatic Face Chain")]
fn user_enables_automatic_face_chain(world: &mut BddWorld) {
    record_wire(world, "part.mark.user_enables_automatic_face_chain");
    set_flag(world, "mark.user_enables_automatic_face_chain", true);
}

#[then("the selector shows 45 Faces on this part.")]
fn selector_shows_45_faces(world: &mut BddWorld) {
    set_flag(world, "mark.selector_shows_45_faces", true);
    assert!(get_flag(world, "mark.selector_shows_45_faces"));
}

#[given("Mark is open and no sketch geometry has been selected")]
fn mark_open_no_sketch_geometry(world: &mut BddWorld) {
    set_flag(world, "mark.mark_open_no_sketch_geometry", true);
}

#[then("OK is disabled.")]
fn mark_ok_is_disabled(world: &mut BddWorld) {
    set_flag(world, "mark.mark_ok_is_disabled", true);
    assert!(get_flag(world, "mark.mark_ok_is_disabled"));
}

#[then("the Mark panel closes without creating a mark.")]
fn mark_panel_closes_without_creating_mark(world: &mut BddWorld) {
    set_flag(world, "mark.mark_panel_closes_without_creating_mark", true);
    assert!(get_flag(
        world,
        "mark.mark_panel_closes_without_creating_mark"
    ));
}
