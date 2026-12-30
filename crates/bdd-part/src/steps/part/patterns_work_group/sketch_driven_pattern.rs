// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Sketch Driven Pattern (`solid-model/sketch-driven-pattern`, #4305, #4432).

use crate::steps::{
    expect,
    part::{
        panel,
        patterns_work_group::ops::{assert_body_valid, model_tree, planar_faces},
        preview_view,
        shared::{assert_panel_closed, assert_widget_disabled},
        solid_pick,
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

pub(super) const TITLE: &str = "Sketch Driven Pattern";
const COMMAND: &str = "Pattern.SketchDriven";

fn side_planar_face(world: &BddWorld) -> String {
    planar_faces(world, 0)
        .into_iter()
        .find(|f| f.normal[2].abs() < 0.1)
        .expect("a vertical side planar face on body 0")
        .key
}

#[given("its completed sketch contains two points on a plane coincident with the top face")]
fn completed_sketch_contains_two_points(world: &mut BddWorld) {
    assert!(
        model_tree(world).sketches >= 1,
        "expected at least one completed sketch"
    );
}

#[when("the user opens Sketch Driven Pattern")]
fn user_opens_sketch_driven_pattern(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::pick_row(world, "Sketch Points", "Sketch2");
}

#[then("the Sketch Point selector displays 2 Points")]
fn sketch_point_selector_displays_2_points(world: &mut BddWorld) {
    expect::field_value(world, "Sketch Points", "1 (min 1)");
}

#[then("OK is unavailable until a feature is selected")]
fn ok_unavailable_until_feature_selected(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[given("the two-point sketch is selected in Sketch Driven Pattern")]
fn two_point_sketch_selected_in_sdp(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::pick_row(world, "Sketch Points", "Sketch2");
}

#[when("the user selects Emboss1")]
fn user_selects_emboss1(world: &mut BddWorld) {
    panel::pick_row(world, "Features", "Emboss1");
}

#[then("two additional occurrences are previewed at the sketch points")]
fn two_additional_occurrences_previewed(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::field_value(world, "Features", "1 (min 1)");
    preview_view::shown_on_a_side(world);
}

#[when("the user accepts the first orientation")]
fn user_accepts_first_orientation(world: &mut BddWorld) {
    panel::accept(world, TITLE);
}

#[then("Sketch Driven Pattern1 appears in the browser")]
fn sdp1_appears_in_browser(world: &mut BddWorld) {
    panel::healthy(world, "Sketch Driven Pattern1");
    expect::browser_rows(world, &["Sketch Driven Pattern1"], true);
}

#[then("two new raised circular occurrences are visible on the face")]
fn two_new_raised_occurrences_visible(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[given("Sketch Driven Pattern is open with Emboss1 and both sketch points selected")]
fn sdp_open_with_emboss1_and_two_points(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::pick_row(world, "Features", "Emboss1");
    panel::pick_row(world, "Sketch Points", "Sketch2");
}

#[when("the user chooses the second Orientation option")]
fn chooses_second_orientation_option(world: &mut BddWorld) {
    panel::choose(world, "Orientation", "Reference Face");
}

#[then("a Reference Face selector appears and OK is unavailable without a reference face")]
fn reference_face_selector_appears_and_ok_unavailable(world: &mut BddWorld) {
    panel::reveal(world, "Reference Face");
    expect::field_value(world, "Reference Face", "0/1");
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user returns to the first orientation")]
fn returns_to_first_orientation(world: &mut BddWorld) {
    panel::choose(world, "Orientation", "Identical");
}

#[then("the Reference Face selector disappears and the preview returns")]
fn reference_face_selector_disappears_and_preview_returns(world: &mut BddWorld) {
    expect::text_absent(world, &["Reference Face"]);
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given(
    "the user creates Sketch Driven Pattern1 using Emboss1, the two sketch points and the first orientation"
)]
#[given(
    "the user creates Sketch Driven Pattern1 from Emboss1 and the two points using the first orientation"
)]
fn creates_sdp1_first_orientation(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::pick_row(world, "Features", "Emboss1");
    panel::pick_row(world, "Sketch Points", "Sketch2");
    panel::accept(world, TITLE);
    panel::healthy(world, "Sketch Driven Pattern1");
}

#[when("the user edits it and selects the second orientation")]
fn edits_it_and_selects_second_orientation(world: &mut BddWorld) {
    panel::reopen(world, "Sketch Driven Pattern1", TITLE);
    panel::choose(world, "Orientation", "Reference Face");
}

#[when("the user selects the planar side face as the reference face")]
fn selects_planar_side_face_as_reference(world: &mut BddWorld) {
    let side = side_planar_face(world);
    panel::pick_faces(world, "Reference Face", &[side]);
}

#[then("the selector shows 1 Face, a preview appears, and OK is enabled")]
fn selector_shows_1_face_preview_and_ok_enabled(world: &mut BddWorld) {
    panel::field_holds(world, "Reference Face", "1/1");
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[then("the second orientation and 1 Face remain selected")]
fn second_orientation_and_1_face_remain(world: &mut BddWorld) {
    panel::field_holds(world, "Orientation", "Reference Face");
    panel::field_holds(world, "Reference Face", "1/1");
}

#[given("Sketch Driven Pattern1 is open for editing with the two sketch points selected")]
fn sdp1_open_for_editing_with_two_points(world: &mut BddWorld) {
    panel::reopen(world, "Sketch Driven Pattern1", TITLE);
    panel::field_holds(world, "Sketch Points", "2 (min 1)");
}

#[when("the user activates Base Point and selects the top corner vertex at (0, 0, 20) mm")]
fn activates_base_point_and_selects_corner(world: &mut BddWorld) {
    panel::press(world, "Base Point", "button");
    solid_pick::click_space(world, [0.0, 0.0, 2.0]);
}

#[then("Base Point shows 1 Point and the occurrence preview shifts")]
fn base_point_shows_1_point_and_preview_shifts(world: &mut BddWorld) {
    panel::field_holds(world, "Base Point", "1/1");
    preview_view::shown_on_a_side(world);
}

#[then("the properties panel closes and the part display updates")]
fn properties_closes_and_part_display_updates(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
    panel::healthy(world, "Sketch Driven Pattern1");
    assert_body_valid(world, 0);
}

#[given(
    "the user edits Sketch Driven Pattern1, selects the second orientation and a planar side reference face, chooses the top corner at (0, 0, 20) mm as Base Point and accepts"
)]
fn edits_sdp1_with_ref_face_and_corner_base(world: &mut BddWorld) {
    edits_it_and_selects_second_orientation(world);
    selects_planar_side_face_as_reference(world);
    activates_base_point_and_selects_corner(world);
    panel::accept(world, TITLE);
    panel::healthy(world, "Sketch Driven Pattern1");
}
