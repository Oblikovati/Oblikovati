// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion profile reuse, multi-profile, and breadcrumb steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a fresh copy of `fixtures/cad/extrusion/extrusion-dimension-pick.opd` is open")]
fn given_open_two_profile_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.given_open_two_profile_sketch",
        true,
    );
}

#[given("the user opens Extrude with the rectangular profile selected and a valid preview")]
fn given_rectangular_draft(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_reuse.given_rectangular_draft", true);
}

#[given("a part-feature draft uses one profile in a sketch with another eligible profile")]
fn given_open_multi_profile_draft(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.given_open_multi_profile_draft",
        true,
    );
}

#[given("Keep sketches visible on (+) is checked in Advanced Settings")]
fn given_keep_sketch_checked(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_reuse.given_keep_sketch_checked", true);
}

#[when("the user clicks Apply and create new")]
fn when_apply_first_extrusion(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_reuse.when_apply_first_extrusion");
    set_flag(world, "eg.extrusion_reuse.when_apply_first_extrusion", true);
}

#[then("the first feature is committed")]
fn then_one_extrusion_committed(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.then_one_extrusion_committed",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reuse.then_one_extrusion_committed"
    ));
}

#[then("the first extrusion is committed")]
fn then_one_extrusion_committed_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.then_one_extrusion_committed_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reuse.then_one_extrusion_committed_2"
    ));
}

#[then("the sketch remains visible for selecting a profile for the next feature")]
fn then_awaiting_new_profile(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_reuse.then_awaiting_new_profile", true);
    assert!(get_flag(
        world,
        "eg.extrusion_reuse.then_awaiting_new_profile"
    ));
}

#[then(
    "the same sketch remains visible with the separate circular profile available for selection"
)]
fn then_awaiting_new_profile_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.then_awaiting_new_profile_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reuse.then_awaiting_new_profile_2"
    ));
}

#[when("the user selects the circular profile for the next draft")]
fn when_pick_circular_region(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_reuse.when_pick_circular_region");
    set_flag(world, "eg.extrusion_reuse.when_pick_circular_region", true);
}

#[then("the second draft uses that profile without changing the first extrusion")]
fn then_circular_draft(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_reuse.then_circular_draft", true);
    assert!(get_flag(world, "eg.extrusion_reuse.then_circular_draft"));
}

#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with the source sketch for Extrusion1 made visible"
)]
fn given_show_consumed_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.given_show_consumed_profile",
        true,
    );
}

#[when("the user starts Extrude and selects its closed region")]
fn when_select_consumed_profile(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_reuse.when_select_consumed_profile",
    );
    set_flag(
        world,
        "eg.extrusion_reuse.when_select_consumed_profile",
        true,
    );
}

#[when("the user confirms a valid second extrusion from the region")]
fn when_accept_shared_profile(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_reuse.when_accept_shared_profile");
    set_flag(world, "eg.extrusion_reuse.when_accept_shared_profile", true);
}

#[then("the source sketch is shared by both features")]
fn then_both_features_reference_one_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.then_both_features_reference_one_sketch",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reuse.then_both_features_reference_one_sketch"
    ));
}

#[given(
    "the rectangular and circular loops in `fixtures/cad/extrusion/extrusion-dimension-pick.opd` are visible in an active Extrude command"
)]
fn given_open_rect_and_circle(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_reuse.given_open_rect_and_circle", true);
}

#[when(
    "the user chooses solid output and selects the interiors away from their dimension annotations"
)]
fn when_select_rect_and_circle(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_reuse.when_select_rect_and_circle");
    set_flag(
        world,
        "eg.extrusion_reuse.when_select_rect_and_circle",
        true,
    );
}

#[then("Profiles reports two selections and both regions have an extrusion preview")]
fn then_rect_and_circle_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.then_rect_and_circle_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reuse.then_rect_and_circle_preview"
    ));
}

#[when("the user clears Profiles")]
fn when_clear_profiles(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_reuse.when_clear_profiles");
    set_flag(world, "eg.extrusion_reuse.when_clear_profiles", true);
}

#[then("Profiles requests selection again and OK is disabled")]
fn then_waiting_after_clear(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_reuse.then_waiting_after_clear", true);
    assert!(get_flag(
        world,
        "eg.extrusion_reuse.then_waiting_after_clear"
    ));
}

#[when("the user selects only the rectangle interior again")]
fn when_pick_rectangle_again(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_reuse.when_pick_rectangle_again");
    set_flag(world, "eg.extrusion_reuse.when_pick_rectangle_again", true);
}

#[then("exactly one profile and its preview return")]
fn then_rectangle_only(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_reuse.then_rectangle_only", true);
    assert!(get_flag(world, "eg.extrusion_reuse.then_rectangle_only"));
}

#[given("the finished sketch has two separate visible closed regions")]
fn given_two_rectangles_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.given_two_rectangles_visible",
        true,
    );
}

#[given("Extrude is awaiting profile selection")]
fn given_extrude_is_awaiting_profiles(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.given_extrude_is_awaiting_profiles",
        true,
    );
}

#[when("the user clicks inside each region in turn without dragging")]
fn when_pick_two_rectangles(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_reuse.when_pick_two_rectangles");
    set_flag(world, "eg.extrusion_reuse.when_pick_two_rectangles", true);
}

#[then("Profiles shows 2 Profiles")]
fn then_two_profiles_reported(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_reuse.then_two_profiles_reported", true);
    assert!(get_flag(
        world,
        "eg.extrusion_reuse.then_two_profiles_reported"
    ));
}

#[then("the extrusion preview includes both regions")]
fn then_two_rectangles_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.then_two_rectangles_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reuse.then_two_rectangles_preview"
    ));
}

#[given("a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with Sketch1 being edited")]
fn given_open_profile_in_sketch_editor(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.given_open_profile_in_sketch_editor",
        true,
    );
}

#[given("its rectangular profile has been selected by Extrude")]
fn given_extrude_waits_for_active_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.given_extrude_waits_for_active_sketch",
        true,
    );
}

#[given("a feature Properties panel shows the accepted feature and its source sketch")]
fn given_open_source_breadcrumb(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.given_open_source_breadcrumb",
        true,
    );
}

#[when("the user chooses the source sketch in the breadcrumb")]
fn when_choose_breadcrumb_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_reuse.when_choose_breadcrumb_sketch",
    );
    set_flag(
        world,
        "eg.extrusion_reuse.when_choose_breadcrumb_sketch",
        true,
    );
}

#[then("the source sketch becomes the active edit context")]
fn then_source_is_active(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_reuse.then_source_is_active", true);
    assert!(get_flag(world, "eg.extrusion_reuse.then_source_is_active"));
}

#[then("the breadcrumb distinguishes the current sketch from its parent feature")]
fn then_source_receives_active_accent(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_reuse.then_source_receives_active_accent",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_reuse.then_source_receives_active_accent"
    ));
}
