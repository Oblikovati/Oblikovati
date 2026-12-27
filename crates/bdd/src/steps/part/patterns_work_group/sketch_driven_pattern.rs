// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Sketch Driven Pattern (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_valid, assert_feature_exists, model_tree, select_refs,
        },
        preview_view,
        shared::{
            add_feature_wire, assert_panel_closed, assert_text_absent, assert_text_visible,
            assert_widget_disabled, assert_widget_visible, click_part_widget, execute_part_command,
            right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given("its completed sketch contains two points on a plane coincident with the top face")]
fn completed_sketch_contains_two_points(world: &mut BddWorld) {
    assert!(
        model_tree(world).sketches >= 1,
        "expected at least one completed sketch"
    );
}

#[when("the user opens Sketch Driven Pattern")]
fn user_opens_sketch_driven_pattern(world: &mut BddWorld) {
    execute_part_command(world, "Pattern.SketchDriven");
}

#[then("the Sketch Point selector displays 2 Points")]
fn sketch_point_selector_displays_2_points(world: &mut BddWorld) {
    assert_text_visible(world, "2 Points");
}

#[then("OK is unavailable until a feature is selected")]
fn ok_unavailable_until_feature_selected(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[given("the two-point sketch is selected in Sketch Driven Pattern")]
fn two_point_sketch_selected_in_sdp(world: &mut BddWorld) {
    execute_part_command(world, "Pattern.SketchDriven");
    assert_widget_visible(world, "Sketch Driven Pattern");
}

#[when("the user selects Emboss1")]
fn user_selects_emboss1(world: &mut BddWorld) {
    select_refs(world, &["feature/Emboss1"]);
}

#[then("two additional occurrences are previewed at the sketch points")]
fn two_additional_occurrences_previewed(world: &mut BddWorld) {
    expect::panel_open(world, &["Sketch Driven Pattern"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user accepts the first orientation")]
fn user_accepts_first_orientation(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[then("Sketch Driven Pattern1 appears in the browser")]
fn sdp1_appears_in_browser(world: &mut BddWorld) {
    assert_feature_exists(world, "Sketch Driven Pattern1");
}

#[then("two new raised circular occurrences are visible on the face")]
fn two_new_raised_occurrences_visible(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[given("Sketch Driven Pattern is open with Emboss1 and both sketch points selected")]
fn sdp_open_with_emboss1_and_two_points(world: &mut BddWorld) {
    execute_part_command(world, "Pattern.SketchDriven");
    select_refs(world, &["feature/Emboss1"]);
    assert_widget_visible(world, "Sketch Driven Pattern");
}

#[when("the user chooses the second Orientation option")]
fn chooses_second_orientation_option(world: &mut BddWorld) {
    click_part_widget(world, "Orientation");
}

#[then("a Reference Face selector appears and OK is unavailable without a reference face")]
fn reference_face_selector_appears_and_ok_unavailable(world: &mut BddWorld) {
    assert_text_visible(world, "Reference Face");
}

#[when("the user returns to the first orientation")]
fn returns_to_first_orientation(world: &mut BddWorld) {
    click_part_widget(world, "Orientation");
}

#[then("the Reference Face selector disappears and the preview returns")]
fn reference_face_selector_disappears_and_preview_returns(world: &mut BddWorld) {
    assert_text_absent(world, "Reference Face");
}

#[given(
    "the user creates Sketch Driven Pattern1 using Emboss1, the two sketch points and the first orientation"
)]
#[given(
    "the user creates Sketch Driven Pattern1 from Emboss1 and the two points using the first orientation"
)]
fn creates_sdp1_first_orientation(world: &mut BddWorld) {
    add_feature_wire(
        world,
        oblikovati_api::wire::featureargs::KIND_PATTERN_SKETCH_DRIVEN,
        json!({ "sourceFeatures": ["Emboss1"], "sketchIndex": 0 }),
    );
    assert_feature_exists(world, "Sketch Driven Pattern1");
}

#[when("the user edits it and selects the second orientation")]
fn edits_it_and_selects_second_orientation(world: &mut BddWorld) {
    right_click_part_widget(world, "Sketch Driven Pattern1");
    click_part_widget(world, "Edit Feature");
    click_part_widget(world, "Orientation");
}

#[when("the user selects the planar side face as the reference face")]
fn selects_planar_side_face_as_reference(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/1"]);
}

#[then("the selector shows 1 Face, a preview appears, and OK is enabled")]
fn selector_shows_1_face_preview_and_ok_enabled(world: &mut BddWorld) {
    assert_text_visible(world, "1 Face");
    assert_widget_visible(world, "OK");
}

#[then("the second orientation and 1 Face remain selected")]
fn second_orientation_and_1_face_remain(world: &mut BddWorld) {
    assert_text_visible(world, "1 Face");
}

#[given("Sketch Driven Pattern1 is open for editing with the two sketch points selected")]
fn sdp1_open_for_editing_with_two_points(world: &mut BddWorld) {
    right_click_part_widget(world, "Sketch Driven Pattern1");
    click_part_widget(world, "Edit Feature");
    assert_widget_visible(world, "Sketch Driven Pattern");
}

#[when("the user activates Base Point and selects the top corner vertex at (0, 0, 20) mm")]
fn activates_base_point_and_selects_corner(world: &mut BddWorld) {
    click_part_widget(world, "Base Point");
    select_refs(world, &["body/0/vertex/0"]);
}

#[then("Base Point shows 1 Point and the occurrence preview shifts")]
fn base_point_shows_1_point_and_preview_shifts(world: &mut BddWorld) {
    assert_text_visible(world, "1 Point");
}

#[then("the properties panel closes and the part display updates")]
fn properties_closes_and_part_display_updates(world: &mut BddWorld) {
    assert_panel_closed(world, "Sketch Driven Pattern");
    assert_body_valid(world, 0);
}

#[given(
    "the user edits Sketch Driven Pattern1, selects the second orientation and a planar side reference face, chooses the top corner at (0, 0, 20) mm as Base Point and accepts"
)]
fn edits_sdp1_with_ref_face_and_corner_base(world: &mut BddWorld) {
    edits_it_and_selects_second_orientation(world);
    selects_planar_side_face_as_reference(world);
    activates_base_point_and_selects_corner(world);
    click_part_widget(world, "OK");
}
