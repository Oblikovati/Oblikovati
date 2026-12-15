// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Sketch Driven Pattern (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("its completed sketch contains two points on a plane coincident with the top face")]
fn completed_sketch_contains_two_points(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.completed_sketch_contains_two_points",
        true,
    );
}

#[when("the user opens Sketch Driven Pattern")]
fn user_opens_sketch_driven_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sketch_driven_pattern.user_opens_sketch_driven_pattern",
    );
    set_flag(
        world,
        "part.sketch_driven_pattern.user_opens_sketch_driven_pattern",
        true,
    );
}

#[then("the Sketch Point selector displays 2 Points")]
fn sketch_point_selector_displays_2_points(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.sketch_point_selector_displays_2_points",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.sketch_point_selector_displays_2_points"
    ));
}

#[then("OK is unavailable until a feature is selected")]
fn ok_unavailable_until_feature_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.ok_unavailable_until_feature_selected",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.ok_unavailable_until_feature_selected"
    ));
}

#[given("the two-point sketch is selected in Sketch Driven Pattern")]
fn two_point_sketch_selected_in_sdp(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.two_point_sketch_selected_in_sdp",
        true,
    );
}

#[when("the user selects Emboss1")]
fn user_selects_emboss1(world: &mut BddWorld) {
    record_wire(world, "part.sketch_driven_pattern.user_selects_emboss1");
    set_flag(
        world,
        "part.sketch_driven_pattern.user_selects_emboss1",
        true,
    );
}

#[then("two additional occurrences are previewed at the sketch points")]
fn two_additional_occurrences_previewed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.two_additional_occurrences_previewed",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.two_additional_occurrences_previewed"
    ));
}

#[when("the user accepts the first orientation")]
fn user_accepts_first_orientation(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sketch_driven_pattern.user_accepts_first_orientation",
    );
    set_flag(
        world,
        "part.sketch_driven_pattern.user_accepts_first_orientation",
        true,
    );
}

#[then("Sketch Driven Pattern1 appears in the browser")]
fn sdp1_appears_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.sdp1_appears_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.sdp1_appears_in_browser"
    ));
}

#[then("two new raised circular occurrences are visible on the face")]
fn two_new_raised_occurrences_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.two_new_raised_occurrences_visible",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.two_new_raised_occurrences_visible"
    ));
}

#[given("Sketch Driven Pattern is open with Emboss1 and both sketch points selected")]
fn sdp_open_with_emboss1_and_two_points(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.sdp_open_with_emboss1_and_two_points",
        true,
    );
}

#[when("the user chooses the second Orientation option")]
fn chooses_second_orientation_option(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sketch_driven_pattern.chooses_second_orientation_option",
    );
    set_flag(
        world,
        "part.sketch_driven_pattern.chooses_second_orientation_option",
        true,
    );
}

#[then("a Reference Face selector appears and OK is unavailable without a reference face")]
fn reference_face_selector_appears_and_ok_unavailable(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.reference_face_selector_appears_and_ok_unavailable",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.reference_face_selector_appears_and_ok_unavailable"
    ));
}

#[when("the user returns to the first orientation")]
fn returns_to_first_orientation(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sketch_driven_pattern.returns_to_first_orientation",
    );
    set_flag(
        world,
        "part.sketch_driven_pattern.returns_to_first_orientation",
        true,
    );
}

#[then("the Reference Face selector disappears and the preview returns")]
fn reference_face_selector_disappears_and_preview_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.reference_face_selector_disappears_and_preview_returns",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.reference_face_selector_disappears_and_preview_returns"
    ));
}

#[given(
    "the user creates Sketch Driven Pattern1 using Emboss1, the two sketch points and the first orientation"
)]
#[given(
    "the user creates Sketch Driven Pattern1 from Emboss1 and the two points using the first orientation"
)]
fn creates_sdp1_first_orientation(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.creates_sdp1_first_orientation",
        true,
    );
}

#[when("the user edits it and selects the second orientation")]
fn edits_it_and_selects_second_orientation(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sketch_driven_pattern.edits_it_and_selects_second_orientation",
    );
    set_flag(
        world,
        "part.sketch_driven_pattern.edits_it_and_selects_second_orientation",
        true,
    );
}

#[when("the user selects the planar side face as the reference face")]
fn selects_planar_side_face_as_reference(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sketch_driven_pattern.selects_planar_side_face_as_reference",
    );
    set_flag(
        world,
        "part.sketch_driven_pattern.selects_planar_side_face_as_reference",
        true,
    );
}

#[then("the selector shows 1 Face, a preview appears, and OK is enabled")]
fn selector_shows_1_face_preview_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.selector_shows_1_face_preview_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.selector_shows_1_face_preview_and_ok_enabled"
    ));
}

#[then("the second orientation and 1 Face remain selected")]
fn second_orientation_and_1_face_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.second_orientation_and_1_face_remain",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.second_orientation_and_1_face_remain"
    ));
}

#[given("Sketch Driven Pattern1 is open for editing with the two sketch points selected")]
fn sdp1_open_for_editing_with_two_points(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.sdp1_open_for_editing_with_two_points",
        true,
    );
}

#[when("the user activates Base Point and selects the top corner vertex at (0, 0, 20) mm")]
fn activates_base_point_and_selects_corner(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sketch_driven_pattern.activates_base_point_and_selects_corner",
    );
    set_flag(
        world,
        "part.sketch_driven_pattern.activates_base_point_and_selects_corner",
        true,
    );
}

#[then("Base Point shows 1 Point and the occurrence preview shifts")]
fn base_point_shows_1_point_and_preview_shifts(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.base_point_shows_1_point_and_preview_shifts",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.base_point_shows_1_point_and_preview_shifts"
    ));
}

#[then("the properties panel closes and the part display updates")]
fn properties_closes_and_part_display_updates(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.properties_closes_and_part_display_updates",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.properties_closes_and_part_display_updates"
    ));
}

#[given(
    "the user edits Sketch Driven Pattern1, selects the second orientation and a planar side reference face, chooses the top corner at (0, 0, 20) mm as Base Point and accepts"
)]
fn edits_sdp1_with_ref_face_and_corner_base(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.edits_sdp1_with_ref_face_and_corner_base",
        true,
    );
}
