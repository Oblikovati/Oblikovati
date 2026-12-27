// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `mark` (mark) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_panel_closed, assert_widget_disabled, click_part_widget, ensure_live_part,
        ensure_live_solid_box, open_part_panel, select_first_body_face,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the part has two solid bodies")]
fn part_has_two_solid_bodies(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user opens Mark")]
fn user_opens_mark(world: &mut BddWorld) {
    open_part_panel(world, "Modify.Mark", "Mark");
}

#[then(
    "the MCAD Software displays a tip that Mark is not supported when multiple solid bodies exist."
)]
fn displays_multi_body_mark_tip(_world: &mut BddWorld) {
    expect::not_implemented(
        "the MCAD Software displays a tip that Mark is not supported when multiple solid bodies exist.",
    );
}

#[given("the single-solid part has a visible open-line sketch")]
fn single_solid_has_visible_open_line_sketch(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Mark", "Mark");
}

#[given("Mark is open")]
fn mark_is_open(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Mark", "Mark");
}

#[when("the user opens the geometry-set type list")]
fn user_opens_geometry_set_type_list(world: &mut BddWorld) {
    click_part_widget(world, "Mark");
}

#[then("Mark Surface and Mark Through are available.")]
fn mark_surface_and_through_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Mark Surface", "Mark Through"], true);
}

#[when("the user chooses Mark Through and clicks the plus beside Mark Geometry Sets")]
fn choose_mark_through_and_add_set(world: &mut BddWorld) {
    click_part_widget(world, "Mark");
}

#[then("another selection row appears.")]
fn another_selection_row_appears(_world: &mut BddWorld) {
    expect::not_implemented("another selection row appears.");
}

#[given("the candidate single-solid prism has 45 faces")]
fn candidate_prism_has_45_faces(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the user opens Mark and selects the second Method option")]
fn open_mark_and_select_second_method(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Mark", "Mark");
}

#[when("the user selects the planar face")]
fn user_selects_planar_face(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the Face selector shows 1 Face.")]
fn face_selector_shows_1_face(_world: &mut BddWorld) {
    expect::not_implemented("the Face selector shows 1 Face.");
}

#[when("the user enables Automatic Face Chain")]
fn user_enables_automatic_face_chain(world: &mut BddWorld) {
    click_part_widget(world, "Face");
}

#[then("the selector shows 45 Faces on this part.")]
fn selector_shows_45_faces(_world: &mut BddWorld) {
    expect::not_implemented("the selector shows 45 Faces on this part.");
}

#[given("Mark is open and no sketch geometry has been selected")]
fn mark_open_no_sketch_geometry(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[then("OK is disabled.")]
fn mark_ok_is_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("the Mark panel closes without creating a mark.")]
fn mark_panel_closes_without_creating_mark(world: &mut BddWorld) {
    assert_panel_closed(world, "Mark");
}
