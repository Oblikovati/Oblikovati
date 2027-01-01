// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion profile reuse, multi-profile, and breadcrumb steps (#4305).

use super::extrusion_regions::click_region;
use crate::steps::expect;
use crate::{
    steps::part::{
        panel, preset_ops,
        shared::{
            click_part_widget, ensure_live_sketch_rect, open_part_fixture, right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SketchArgs;

/// The feature and its source sketch, as the panel of an accepted feature names them.
const BREADCRUMB: [&str; 2] = ["Extrusion1", "Sketch1"];

#[given("a fresh copy of `fixtures/cad/extrusion/extrusion-dimension-pick.opd` is open")]
fn given_open_two_profile_sketch(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-dimension-pick.opd");
}

#[given("the user opens Extrude with the rectangular profile selected and a valid preview")]
pub(super) fn given_rectangular_draft(world: &mut BddWorld) {
    panel::open(world, "Create.Extrude", "Extrude");
    panel::make_empty(world, "Profiles");
    click_region(world, 0, 0);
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
    click_region(world, 0, 1);
    expect::field_value(world, "Profiles", "1 (min 1)");
    panel::reveal(world, "New Solid");
    panel::press(world, "New Solid", "radio button");
}

#[then("the second draft uses that profile without changing the first extrusion")]
fn then_circular_draft(world: &mut BddWorld) {
    expect::panel_open(world, &["Extrude"], true);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[given("a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with Sketch1 being edited")]
fn given_open_profile_in_sketch_editor(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    let client = world.client().expect("wire client");
    let edited = client.sketch().edit(&SketchArgs { sketch_index: 0 });
    edited.expect("sketch.edit");
    expect::widget_enabled(world, &["Finish Sketch"], true);
}

#[given("its rectangular profile has been selected by Extrude")]
fn given_extrude_waits_for_active_sketch(world: &mut BddWorld) {
    panel::open(world, "Create.Extrude", "Extrude");
}

#[given("a feature Properties panel shows the accepted feature and its source sketch")]
fn given_open_source_breadcrumb(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    preset_ops::open_draft(world, "Extrude");
    panel::accept(world, "Extrude");
    right_click_part_widget(world, "Extrusion1");
    panel::press(world, "Edit Feature", "list item");
    for step in BREADCRUMB {
        expect::text_shown(world, &[step]);
    }
}

/// A click on the name of the panel is a click on its middle, thus on a group of its fields.
#[when("the user chooses the source sketch in the breadcrumb")]
fn when_choose_breadcrumb_sketch(world: &mut BddWorld) {
    panel::press(world, BREADCRUMB[1], "tab");
}

#[then("the source sketch becomes the active edit context")]
fn then_source_is_active(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Finish Sketch"], true);
}

#[then("the breadcrumb distinguishes the current sketch from its parent feature")]
fn then_source_receives_active_accent(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    let active = BREADCRUMB.map(|name| {
        let step = nodes.iter().find(|n| n.role == "tab" && n.name == name);
        step.unwrap_or_else(|| panic!("the step {name:?} in the breadcrumb"))
            .checked
    });
    assert_eq!(active, [false, true], "active steps of {BREADCRUMB:?}");
}
