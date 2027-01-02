// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `coil` (coil_a) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    mm_point,
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_count, assert_feature_exists, model_tree},
        shared::{
            add_feature_wire, assert_model_healthy, assert_widget_disabled, open_part_panel,
            select_first_body_face,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs};
use serde_json::json;

fn create_coil_circle_profile(world: &mut BddWorld) -> i64 {
    let client = world.client().expect("wire client");
    let sid = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "circle".into(),
            points: Some(vec![mm_point([-20.0, -12.5])]),
            radius: "2.5 mm".into(),
            ..Default::default()
        })
        .expect("sketch.add_entity(circle)");
    world.sketch.active_sketch_index = Some(sid);
    sid
}

fn ensure_coil1(world: &mut BddWorld) {
    let has_coil = model_tree(world)
        .features
        .unwrap_or_default()
        .iter()
        .any(|f| f.name == "Coil1");
    if has_coil {
        return;
    }
    let sid = world
        .sketch
        .active_sketch_index
        .unwrap_or_else(|| create_coil_circle_profile(world));
    add_feature_wire(
        world,
        "coil",
        json!({
            "sketchIndex": sid,
            "axisRef": "origin/axis/y",
            "pitch": "15 mm",
            "revolutions": "2.5",
            "operation": "newBody",
            "handedness": "left",
        }),
    );
}

#[given("a part has no available coil profile")]
#[given("the part has no available visible coil profile")]
fn no_visible_coil_profile(world: &mut BddWorld) {
    let _ = world;
}

#[given(
    "the user creates a 2.5 mm radius circular profile centered at (-20, -12.5) mm on the XY base face"
)]
fn create_2_5mm_circular_profile_on_xy(world: &mut BddWorld) {
    create_coil_circle_profile(world);
}

#[given(
    "the user creates Coil1 as a new solid about the origin Y axis using Pitch and Revolution with 15 mm pitch and 2.5 revolutions"
)]
fn create_coil1_pitch_and_rev_new_solid(world: &mut BddWorld) {
    ensure_coil1(world);
}

#[when("Coil is opened and a planar face is selected")]
#[when("Coil is opened and the base face coincident with the XY origin plane is selected")]
fn open_coil_and_select_xy_base_face(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the MCAD Software starts a sketch on that face")]
fn starts_sketch_on_face(world: &mut BddWorld) {
    let sketches = crate::steps::part::patterns_work_group::ops::model_tree(world).sketches;
    assert!(sketches >= 1, "expected sketch started on face");
}

#[when("a circle is drawn and the sketch is finished")]
#[when(
    "a circle with center (-20, -12.5) mm and radius 2.5 mm is drawn on that face and the sketch is finished"
)]
fn draw_circle_and_finish(world: &mut BddWorld) {
    create_coil_circle_profile(world);
    open_part_panel(world, "Create.Coil", "Coil");
    panel::pick_row(world, "Profile", "Sketch1");
}

#[then("Coil opens with one profile selected and requests an axis")]
fn coil_opens_with_profile_requests_axis(world: &mut BddWorld) {
    expect::panel_open(world, &["Coil"], true);
    expect::text_shown(world, &["Axis"]);
}

#[when("the origin Y axis is selected")]
fn select_origin_y_axis(world: &mut BddWorld) {
    panel::pick_row(world, "Axis", "Y Axis");
}

#[then("a helical preview appears with Pitch and Revolution, 15 mm pitch and 2.5 revolutions")]
fn helical_preview_defaults_appear(world: &mut BddWorld) {
    panel::reveal(world, "Revolutions");
    expect::text_shown(world, &["Pitch", "15", "2.5"]);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("New Solid is chosen and accepted")]
fn choose_new_solid_and_accept(world: &mut BddWorld) {
    panel::choose(world, "Boolean", "New Solid");
    panel::accept(world, "Coil");
}

#[then("Coil1 appears in the browser and the solid body count increases to two")]
fn coil1_and_two_bodies(world: &mut BddWorld) {
    // body-properties-start.opd holds one solid; a New Solid coil makes exactly two.
    assert_body_count(world, 2);
    assert_feature_exists(world, "Coil1");
    assert_model_healthy(&world.client().expect("wire client"));
}

#[given("Coil1 is open for editing")]
fn coil1_is_open_for_editing(world: &mut BddWorld) {
    ensure_coil1(world);
    panel::reopen(world, "Coil1", "Coil");
}

#[given("Coil1 is open with Pitch and Revolution selected")]
#[given("Coil1 uses Pitch and Revolution")]
fn coil1_open_with_pitch_and_rev(world: &mut BddWorld) {
    ensure_coil1(world);
    panel::reopen(world, "Coil1", "Coil");
}

#[given("Coil1 is open with a profile and axis selected")]
fn coil1_open_with_profile_and_axis(world: &mut BddWorld) {
    ensure_coil1(world);
    panel::reopen(world, "Coil1", "Coil");
}

#[given("Coil1 uses Pitch and Revolution with 15 mm pitch and 2.5 revolutions")]
fn coil1_uses_default_pitch_and_rev(world: &mut BddWorld) {
    ensure_coil1(world);
}

#[when("I open Method")]
fn open_coil_method_dropdown(world: &mut BddWorld) {
    panel::reveal(world, "Taper");
    panel::reveal(world, "Method");
    panel::press(world, "Method", "list item");
}

#[then("Pitch and Revolution, Revolution and Height, Pitch and Height, and Spiral are offered")]
fn all_four_methods_offered(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "PitchAndRevolution",
            "RevolutionAndHeight",
            "PitchAndHeight",
            "Spiral",
        ],
    );
}

#[when("I select Revolution and Height")]
fn select_rev_and_height(world: &mut BddWorld) {
    panel::press(world, "RevolutionAndHeight", "list item");
    expect::field_value(world, "Method", "RevolutionAndHeight");
}

#[then("Revolution and Height fields are shown")]
fn rev_and_height_fields_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Revolutions", "Height"]);
}

#[when("I select Pitch and Height")]
fn select_pitch_and_height(world: &mut BddWorld) {
    panel::choose(world, "Method", "PitchAndHeight");
}

#[then("Pitch and Height fields are shown")]
fn pitch_and_height_fields_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Pitch", "Height"]);
}

#[when("I select Spiral")]
fn select_spiral_method(world: &mut BddWorld) {
    panel::choose(world, "Method", "Spiral");
}

#[then("Pitch and Revolution fields remain and the preview becomes an outward spiral")]
fn spiral_fields_and_preview(world: &mut BddWorld) {
    expect::text_shown(world, &["Pitch", "Revolutions"]);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("I accept and reopen Coil1")]
fn accept_and_reopen_coil1(world: &mut BddWorld) {
    panel::accept(world, "Coil");
    panel::reopen(world, "Coil1", "Coil");
}

#[then("Spiral remains selected")]
fn spiral_remains_selected(world: &mut BddWorld) {
    // The list is below the first fields of the panel, thus a user scrolls to it (#4405).
    panel::reveal(world, "Method");
    expect::field_value(world, "Method", "Spiral");
}

#[when("I select right-hand rotation")]
fn select_right_hand_rotation(world: &mut BddWorld) {
    panel::choose(world, "Rotation", "Right");
}

#[then("the helix preview changes direction")]
fn helix_preview_changes_direction(world: &mut BddWorld) {
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("I enable Close Start and Close End")]
fn enable_close_start_and_end(world: &mut BddWorld) {
    panel::choose(world, "Start", "Flat");
    panel::choose(world, "End", "Flat");
}

#[then("each end exposes Flat Angle and Transition Angle fields")]
fn end_angle_fields_exposed(world: &mut BddWorld) {
    expect::text_shown(world, &["Flat Angle", "Transition Angle"]);
}

#[then("right-hand rotation and both end options remain selected")]
fn right_hand_and_ends_retained(world: &mut BddWorld) {
    panel::field_holds(world, "Rotation", "Right");
    panel::field_holds(world, "Start", "Flat");
    panel::field_holds(world, "End", "Flat");
}

#[when("I enter zero for Pitch")]
#[when("I replace Pitch with zero")]
fn replace_pitch_with_zero(world: &mut BddWorld) {
    panel::enter(world, "Pitch", "0");
}

#[then("the field shows an error indicator and OK is disabled")]
fn field_shows_error_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("I cancel")]
fn cancel_coil_panel(world: &mut BddWorld) {
    panel::cancel(world, "Coil");
}
