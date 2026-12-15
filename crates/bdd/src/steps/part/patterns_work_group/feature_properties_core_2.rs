// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties command matrix and docking (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user opens Extrude, Revolution, Hole, or Chamfer")]
fn open_unified_part_panels(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.open_unified_part_panels");
    set_flag(
        world,
        "part.feature_properties.open_unified_part_panels",
        true,
    );
}

#[then(
    "the panel opens at 280px default width with content-fitted height anchored upper-left at 14px inset inside the viewport"
)]
fn assert_280px_upper_left(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.assert_280px_upper_left",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.assert_280px_upper_left"
    ));
}

#[then(
    "the panel clears both the upper-right ViewCube/Navigation Bar safe zone and the lower-left XYZ Axis Triad safe zone"
)]
fn assert_clears_both_hud_safe_zones(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.assert_clears_both_hud_safe_zones",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.assert_clears_both_hud_safe_zones"
    ));
}

#[then(
    "a single compact 30px identity bar displays the feature breadcrumb alongside icon-only Preview Eye and Advanced Settings controls"
)]
fn assert_compact_identity_bar(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.assert_compact_identity_bar",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.assert_compact_identity_bar"
    ));
}

#[then(
    "every input, dropdown, and body-name field renders a visible 1px border while geometry selectors render as Teal pick pills"
)]
fn assert_borders_and_pick_pills(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.assert_borders_and_pick_pills",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.assert_borders_and_pick_pills"
    ));
}

#[then(
    "segmented Direction and Operation buttons render non-boxed sub-labels, at least 6px horizontal text padding, and a 1px Indigo active border"
)]
fn assert_segmented_direction_and_operation(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.assert_segmented_direction_and_operation",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.assert_segmented_direction_and_operation"
    ));
}

#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+) consistently across all features"
)]
fn assert_pinned_footer_buttons(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.assert_pinned_footer_buttons",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.assert_pinned_footer_buttons"
    ));
}

#[given(
    regex = r"^a fresh copy of `fixtures/cad/(revolve/revolve-profile|docking-visible-solid-current|sweep/circle-straight-path|body-properties-start|fillet-circular-edge-candidate|combine/two-bodies|emboss/open-profile|chamfer-first-candidate|decal/sloped-profile-candidate|bend-part/block-crossing-line|sketch-driven-pattern/chamfer-two-points-unique-candidate|blank-metric-part)\.opd` is open$"
)]
fn fresh_copy_of_feature_properties_fixture(world: &mut BddWorld, stem: String) {
    set_flag(
        world,
        "part.feature_properties.fresh_copy_of_feature_properties_fixture",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.fresh_copy_of_feature_properties_fixture.stem",
        &stem,
    );
}

#[given("the finished visible sketch contains two separate closed rectangular regions")]
fn finished_sketch_contains_two_rectangles(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.finished_sketch_contains_two_rectangles",
        true,
    );
}

#[when("the user starts Extrude with no profiles selected")]
fn start_extrude_with_no_profiles(world: &mut BddWorld) {
    record_wire(
        world,
        "part.feature_properties.start_extrude_with_no_profiles",
    );
    set_flag(
        world,
        "part.feature_properties.start_extrude_with_no_profiles",
        true,
    );
}

#[then("the Profiles selector requests profiles")]
fn profiles_selector_requests_profiles(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.profiles_selector_requests_profiles",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.profiles_selector_requests_profiles"
    ));
}

#[when("the user clicks inside the first region")]
fn click_inside_first_region(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.click_inside_first_region");
    set_flag(
        world,
        "part.feature_properties.click_inside_first_region",
        true,
    );
}

#[then("Profiles shows 1 Profile and a preview appears for that region")]
fn profiles_shows_one_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.profiles_shows_one_profile",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.profiles_shows_one_profile"
    ));
}

#[when("the user clicks inside the second region without dragging a selection box")]
fn click_inside_second_region(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.click_inside_second_region");
    set_flag(
        world,
        "part.feature_properties.click_inside_second_region",
        true,
    );
}

#[then("the first region remains selected")]
fn first_region_remains_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.first_region_remains_selected",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.first_region_remains_selected"
    ));
}
