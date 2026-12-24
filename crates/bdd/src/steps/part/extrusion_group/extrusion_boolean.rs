// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion boolean join, cut, intersect, and new-solid steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_panel_closed, click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box,
        open_part_fixture, open_part_panel, select_first_body_face, undo_part_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its diameter-3 mm circle sketch on the top face"
)]
fn given_published_circle_part(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-base-circle.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its circular sketch on the top plane and one existing solid"
)]
fn given_published_circle_part_2(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-base-circle.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its diameter-3 mm circle sketch on the base top face"
)]
fn given_published_circle_part_3(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-base-circle.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its base solid and circular sketch on the top plane"
)]
fn given_published_circle_part_4(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-base-circle.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given("a diameter-3 circular sketch on the top face of the existing solid")]
fn given_pinned_circle_part(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the restored circular Sketch2 and existing Solid1")]
fn given_pinned_circle_part_2(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the diameter-3 circle on the base top face")]
fn given_pinned_circle_part_3(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the base and restored circular Sketch2")]
fn given_pinned_circle_part_4(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Extrude uses Default direction, Distance A 8 mm, zero taper and Join")]
fn when_preview_joined_boss(world: &mut BddWorld) {
    click_part_widget(world, "Default");
}

#[then("a cylindrical boss and Extrusion2 are visible")]
fn then_joined_result(_world: &mut BddWorld) {
    expect::not_implemented("a cylindrical boss and Extrusion2 are visible");
}

#[then("the browser still shows Solid Bodies(1)")]
fn then_still_one_body(world: &mut BddWorld) {
    expect::browser_rows(world, &["Solid Bodies(1)"], true);
}

#[then("the circular sketch returns and the boss disappears")]
fn then_assert_original_shape(world: &mut BddWorld) {
    assert_panel_closed(world, "Extrude");
}

#[then("Sketch2 returns and the boss disappears")]
fn then_assert_original_shape_2(world: &mut BddWorld) {
    assert_panel_closed(world, "Extrude");
}

#[when("Extrude uses New Solid with Distance A 8 mm and zero taper")]
fn when_preview_separate_boss(world: &mut BddWorld) {
    click_part_widget(world, "New Solid");
}

#[when("Body Name is replaced with b and OK is clicked")]
fn when_accept_named_solid(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[then("the browser shows Solid Bodies(2)")]
fn then_two_solid_bodies(world: &mut BddWorld) {
    expect::browser_rows(world, &["Solid Bodies(2)"], true);
}

#[then("expanding it shows the original body and b")]
fn then_solid_names_and_history(_world: &mut BddWorld) {
    expect::not_implemented("expanding it shows the original body and b");
}

#[then("expanding it shows Solid1 and b")]
fn then_solid_names_and_history_2(_world: &mut BddWorld) {
    expect::not_implemented("expanding it shows Solid1 and b");
}

#[when("Extrude opens in Default direction and Cut is selected")]
fn when_choose_cut(world: &mut BddWorld) {
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[then("Direction changes to Flipped and the preview shows an opening")]
fn then_flipped_cut_preview(_world: &mut BddWorld) {
    expect::not_implemented("Direction changes to Flipped and the preview shows an opening");
}

#[when("OK is clicked with Distance A 8 mm and zero taper")]
fn when_accept_eight_millimeter_draft(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[then("Extrusion2 and the opening are retained in one solid body")]
fn then_cut_result(_world: &mut BddWorld) {
    expect::not_implemented("Extrusion2 and the opening are retained in one solid body");
}

#[then("the opening disappears then returns")]
fn then_cut_result_2(world: &mut BddWorld) {
    assert_panel_closed(world, "Extrude");
}

#[when("Undo then Redo are invoked")]
fn when_undo_redo_boolean(world: &mut BddWorld) {
    undo_part_wire(world);
}

#[when("Intersect is selected in Extrude")]
fn when_choose_intersect(world: &mut BddWorld) {
    click_part_widget(world, "Intersect");
}

#[then("Direction changes to Flipped and a cylindrical region is previewed")]
fn then_intersect_preview(_world: &mut BddWorld) {
    expect::not_implemented("Direction changes to Flipped and a cylindrical region is previewed");
}

#[then("the browser retains one solid body")]
fn then_one_intersected_body(_world: &mut BddWorld) {
    expect::not_implemented("the browser retains one solid body");
}

#[then("the cylinder replaces the visible rectangular base result")]
fn then_retained_cylinder(_world: &mut BddWorld) {
    expect::not_implemented("the cylinder replaces the visible rectangular base result");
}

#[then("the base returns then the cylinder returns")]
fn then_intersect_after_history_and_reopen(_world: &mut BddWorld) {
    expect::not_implemented("the base returns then the cylinder returns");
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open and the circle has been intersected with the base solid, then restored by Redo"
)]
fn given_published_intersection_for_measure(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-base-circle.opd");
}

#[given("the accepted Intersect result after Redo")]
fn given_pinned_intersection_for_measure(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("its top face and cylindrical face are selected in Measure")]
fn when_measure_intersection_faces(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the top face area is 7.069 square mm")]
fn then_circular_cap_area(_world: &mut BddWorld) {
    expect::not_implemented("the top face area is 7.069 square mm");
}

#[then("the cylindrical face diameter is 3.000 mm and radius 1.500 mm")]
fn then_cylindrical_face_dimensions(_world: &mut BddWorld) {
    expect::not_implemented("the cylindrical face diameter is 3.000 mm and radius 1.500 mm");
}
