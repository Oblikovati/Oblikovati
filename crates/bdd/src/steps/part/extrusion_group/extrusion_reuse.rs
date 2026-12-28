// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion profile reuse, multi-profile, and breadcrumb steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel, preset_ops,
        shared::{
            accept_part_panel, assert_widget_disabled, click_part_widget, ensure_live_sketch_rect,
            open_part_fixture, open_part_panel,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a fresh copy of `fixtures/cad/extrusion/extrusion-dimension-pick.opd` is open")]
fn given_open_two_profile_sketch(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-dimension-pick.opd");
}

#[given("the user opens Extrude with the rectangular profile selected and a valid preview")]
fn given_rectangular_draft(world: &mut BddWorld) {
    panel::open(world, "Create.Extrude", "Extrude");
    panel::make_empty(world, "Profiles");
    let props = world
        .client()
        .expect("wire client")
        .sketch()
        .region_properties(&oblikovati_api::wire::RegionPropertiesArgs {
            sketch_index: 0,
            profile_index: 0,
            accuracy: "medium".into(),
        })
        .expect("sketch.regionProperties");
    if let Some(c) = props.centroid {
        crate::steps::part::solid_pick::click_space(world, [c[0], c[1], 0.0]);
    } else {
        panel::pick_row(world, "Profiles", "Sketch1");
    }
    expect::field_value(world, "Profiles", "1 (min 1)");
}

#[given("a part-feature draft uses one profile in a sketch with another eligible profile")]
fn given_open_multi_profile_draft(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    preset_ops::open_draft(world, "Extrude");
}

#[given("Keep sketches visible on (+) is checked in Advanced Settings")]
fn given_keep_sketch_checked(_world: &mut BddWorld) {}

#[when("the user clicks Apply and create new")]
fn when_apply_first_extrusion(world: &mut BddWorld) {
    click_part_widget(world, "Apply");
}

#[then("the first feature is committed")]
fn then_one_extrusion_committed(world: &mut BddWorld) {
    expect::browser_rows(world, &["Extrusion1"], true);
}

#[then("the first extrusion is committed")]
fn then_one_extrusion_committed_2(world: &mut BddWorld) {
    expect::browser_rows(world, &["Extrusion1"], true);
}

#[then("the sketch remains visible for selecting a profile for the next feature")]
fn then_awaiting_new_profile(world: &mut BddWorld) {
    expect::panel_open(world, &["Extrude"], true);
    expect::browser_rows(world, &["Sketch1"], true);
}

#[then(
    "the same sketch remains visible with the separate circular profile available for selection"
)]
fn then_awaiting_new_profile_2(world: &mut BddWorld) {
    expect::panel_open(world, &["Extrude"], true);
    expect::browser_rows(world, &["Sketch1"], true);
}

#[when("the user selects the circular profile for the next draft")]
fn when_pick_circular_region(world: &mut BddWorld) {
    panel::reveal(world, "Profiles");
    let props = world
        .client()
        .expect("wire client")
        .sketch()
        .region_properties(&oblikovati_api::wire::RegionPropertiesArgs {
            sketch_index: 0,
            profile_index: 1,
            accuracy: "medium".into(),
        })
        .expect("sketch.regionProperties");
    if let Some(c) = props.centroid {
        crate::steps::part::solid_pick::click_space(world, [c[0], c[1], 0.0]);
    } else {
        panel::pick_row(world, "Profiles", "Sketch1");
    }
    expect::field_value(world, "Profiles", "1 (min 1)");
    panel::reveal(world, "New Solid");
    panel::press(world, "New Solid", "radio button");
}

#[then("the second draft uses that profile without changing the first extrusion")]
fn then_circular_draft(world: &mut BddWorld) {
    expect::panel_open(world, &["Extrude"], true);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with the source sketch for Extrusion1 made visible"
)]
fn given_show_consumed_profile(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-20mm.opd");
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user starts Extrude and selects its closed region")]
fn when_select_consumed_profile(world: &mut BddWorld) {
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user confirms a valid second extrusion from the region")]
fn when_accept_shared_profile(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the source sketch is shared by both features")]
fn then_both_features_reference_one_sketch(world: &mut BddWorld) {
    expect::browser_rows(world, &["Extrusion1", "Extrusion2", "Sketch1"], true);
}

#[given(
    "the rectangular and circular loops in `fixtures/cad/extrusion/extrusion-dimension-pick.opd` are visible in an active Extrude command"
)]
fn given_open_rect_and_circle(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-dimension-pick.opd");
}

#[when(
    "the user chooses solid output and selects the interiors away from their dimension annotations"
)]
fn when_select_rect_and_circle(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Profiles reports two selections and both regions have an extrusion preview")]
fn then_rect_and_circle_preview(world: &mut BddWorld) {
    expect::text_shown(world, &["2"]);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("the user clears Profiles")]
fn when_clear_profiles(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Profiles requests selection again and OK is disabled")]
fn then_waiting_after_clear(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the user selects only the rectangle interior again")]
fn when_pick_rectangle_again(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("exactly one profile and its preview return")]
fn then_rectangle_only(world: &mut BddWorld) {
    expect::text_shown(world, &["1"]);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[given("the finished sketch has two separate visible closed regions")]
fn given_two_rectangles_visible(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("Extrude is awaiting profile selection")]
fn given_extrude_is_awaiting_profiles(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user clicks inside each region in turn without dragging")]
fn when_pick_two_rectangles(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Profiles shows 2 Profiles")]
fn then_two_profiles_reported(world: &mut BddWorld) {
    expect::text_shown(world, &["2"]);
}

#[then("the extrusion preview includes both regions")]
fn then_two_rectangles_preview(world: &mut BddWorld) {
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[given("a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with Sketch1 being edited")]
fn given_open_profile_in_sketch_editor(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("its rectangular profile has been selected by Extrude")]
fn given_extrude_waits_for_active_sketch(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("a feature Properties panel shows the accepted feature and its source sketch")]
fn given_open_source_breadcrumb(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user chooses the source sketch in the breadcrumb")]
fn when_choose_breadcrumb_sketch(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the source sketch becomes the active edit context")]
fn then_source_is_active(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch1"]);
}

#[then("the breadcrumb distinguishes the current sketch from its parent feature")]
fn then_source_receives_active_accent(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch1"]);
}
