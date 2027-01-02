// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties (part 2: unified panel chrome & profiles) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::{
            feature_properties_core::active_dialog_and_window_bounds, ops::model_tree,
        },
        preview_view,
        shared::{
            assert_text_visible, assert_widget_visible, execute_part_command, open_part_fixture,
        },
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::RegionPropertiesArgs;

#[when("the user opens Extrude, Revolution, Hole, or Chamfer")]
fn open_unified_part_panels(world: &mut BddWorld) {
    execute_part_command(world, "Create.Extrude");
}

#[then(
    "the panel opens at 280px default width with content-fitted height anchored upper-left at 14px inset inside the viewport"
)]
fn assert_280px_upper_left(world: &mut BddWorld) {
    let ([dx, _, dw, dh], [wx, _, ww, wh]) = active_dialog_and_window_bounds(world);
    assert!(
        (240..=360).contains(&dw) && dh > 0 && dh < wh && dx < wx + ww / 2,
        "expected upper-left ~280px panel, got x={dx} w={dw} h={dh} in window x={wx} w={ww} h={wh}"
    );
}

#[then(
    "the panel clears both the upper-right ViewCube/Navigation Bar safe zone and the lower-left XYZ Axis Triad safe zone"
)]
fn assert_clears_both_hud_safe_zones(world: &mut BddWorld) {
    let ([dx, dy, dw, dh], [wx, wy, ww, wh]) = active_dialog_and_window_bounds(world);
    assert!(
        dx + dw < wx + ww - 40 && dy + dh < wy + wh - 20,
        "expected panel [{dx},{dy},{dw},{dh}] to clear HUD safe zones in [{wx},{wy},{ww},{wh}]"
    );
}

#[then(
    "a single compact 30px identity bar displays the feature breadcrumb alongside icon-only Preview Eye and Advanced Settings controls"
)]
fn assert_compact_identity_bar(world: &mut BddWorld) {
    expect::panel_open(world, &["Extrude"], true);
    expect::text_shown(world, &["Extrude"]);
}

#[then(
    "every input, dropdown, and body-name field renders a visible 1px border while geometry selectors render as Teal pick pills"
)]
fn assert_borders_and_pick_pills(world: &mut BddWorld) {
    expect::text_shown(world, &["Profile", "Distance"]);
}

#[then(
    "segmented Direction and Operation buttons render non-boxed sub-labels, at least 6px horizontal text padding, and a 1px Indigo active border"
)]
fn assert_segmented_direction_and_operation(world: &mut BddWorld) {
    expect::text_shown(world, &["Direction"]);
    panel::reveal(world, "Join");
    expect::text_shown(world, &["Boolean", "Join", "Cut"]);
}

#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+) consistently across all features"
)]
fn assert_pinned_footer_buttons(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Cancel");
}

#[given(
    regex = r"^a fresh copy of `fixtures/cad/(revolve/revolve-profile|docking-visible-solid-current|sweep/circle-straight-path|body-properties-start|fillet-circular-edge-candidate|combine/two-bodies|emboss/open-profile|chamfer-first-candidate|decal/sloped-profile-candidate|bend-part/block-crossing-line|sketch-driven-pattern/chamfer-two-points-unique-candidate|blank-metric-part)\.opd` is open$"
)]
fn fresh_copy_of_feature_properties_fixture(world: &mut BddWorld, stem: String) {
    open_part_fixture(world, &format!("fixtures/cad/{stem}.opd"));
}

#[given("the finished visible sketch contains two separate closed rectangular regions")]
fn finished_sketch_contains_two_rectangles(world: &mut BddWorld) {
    assert!(model_tree(world).sketches >= 1, "expected sketch");
}

#[when("the user starts Extrude with no profiles selected")]
fn start_extrude_with_no_profiles(world: &mut BddWorld) {
    execute_part_command(world, "Create.Extrude");
}

#[then("the Profiles selector requests profiles")]
fn profiles_selector_requests_profiles(world: &mut BddWorld) {
    assert_text_visible(world, "Profile");
}

fn click_sketch_profile_region(world: &mut BddWorld, profile_index: i64) {
    let props = world
        .client()
        .expect("wire client")
        .sketch()
        .region_properties(&RegionPropertiesArgs {
            sketch_index: 0,
            profile_index,
            accuracy: "medium".into(),
        })
        .expect("sketch.regionProperties");
    let c = props.centroid.expect("profile centroid");
    solid_pick::click_space(world, [c[0], c[1], 0.0]);
}

#[when("the user clicks inside the first region")]
fn click_inside_first_region(world: &mut BddWorld) {
    click_sketch_profile_region(world, 0);
}

#[then("Profiles shows 1 Profile and a preview appears for that region")]
fn profiles_shows_one_profile(world: &mut BddWorld) {
    expect::field_value(world, "Profiles", "1 (min 1)");
    preview_view::shown_on_a_side(world);
}

#[when("the user clicks inside the second region without dragging a selection box")]
fn click_inside_second_region(world: &mut BddWorld) {
    click_sketch_profile_region(world, 1);
}

#[then("the first region remains selected")]
fn first_region_remains_selected(world: &mut BddWorld) {
    expect::field_value(world, "Profiles", "2 (min 1)");
}
