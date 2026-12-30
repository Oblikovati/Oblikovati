// SPDX-License-Identifier: GPL-2.0-only
//! Fillet flange, and the projected length of a draft flange. The application has no fillet flange.
//! It has the draft flange with the name Ruled Surface (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::{add_flat_patch, body_box},
            edit_panel::set_open_choice,
            geometry_probe::Point3,
            joints::{assert_smooth_seams, assert_tangent_to_others},
            shared::click_ui_widget,
            surfaces_ext::faces::{assert_extent, face_count},
            tool_picks::{accept, assert_value_refused, begin, made, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const FILLET_FLANGE: &str = "Fillet Flange";
const DRAFT_FLANGE: &str = "Surface.RuledSurface";
const PANEL: &str = "FlangePanel";
/// The side of the panel at x = 10 cm, in the fixture and in the panel below.
const SIDE: Point3 = [10.0, 5.0, 0.0];

#[given("Fillet Flange is active with Wall Type Draft along the view direction")]
fn given_fillet_flange_active(world: &mut BddWorld) {
    begin(world, FILLET_FLANGE);
    set_open_choice(world, "Wall Type", "Draft");
    set_open_choice(world, "Draft Vector", "View");
}

#[when("I select the panel boundary edge and set fillet radius 3 mm")]
fn when_select_panel_boundary_r3(world: &mut BddWorld) {
    pick_edge_near(world, "Edges", SIDE);
    fill_field(world, "Radius", "3 mm");
    accept(world);
}

/// The fillet is tangent to the panel, on the inner side of its edge.
#[then("a rolled fillet is built inside the boundary")]
fn then_rolled_fillet_built(world: &mut BddWorld) {
    let fillet = made(world);
    assert_tangent_to_others(world, &fillet, 1);
    let [low, high] = body_box(world, &fillet);
    assert!(
        low[0] >= SIDE[0] - 0.3 - 1e-3 && high[0] <= SIDE[0] + 1e-3,
        "expected the fillet in the last 3 mm of the panel, got {low:?} to {high:?}"
    );
}

#[then("the outline seen along the draft vector is unchanged")]
fn then_outline_unchanged(world: &mut BddWorld) {
    let fillet = made(world);
    let reach = body_box(world, &fillet)[1][0];
    assert!(
        (reach - SIDE[0]).abs() < 1e-3,
        "expected the outline at x = 10 cm, got {reach}"
    );
}

/// A flat panel, with the fillet flange panel open and one side of the flat panel picked.
#[given("a fillet flange preview")]
fn given_fillet_flange_preview(world: &mut BddWorld) {
    add_flat_patch(world, PANEL, [0.0, 10.0], [0.0, 10.0]);
    begin(world, FILLET_FLANGE);
    pick_edge_near(world, "Edges", SIDE);
    fill_field(world, "Radius", "3 mm");
}

#[given("the fillet flange panel")]
fn given_fillet_flange_panel(world: &mut BddWorld) {
    begin(world, FILLET_FLANGE);
}

#[when("I enable the flange with length 10 mm")]
fn when_enable_flange_10mm(world: &mut BddWorld) {
    click_ui_widget(world, "Create Flange");
    expect::widget_checked(world, &["Create Flange"], true);
    fill_field(world, "Length", "10 mm");
    accept(world);
}

#[then("a flange surface continues from the fillet's free edge")]
fn then_flange_continues(world: &mut BddWorld) {
    let flange = made(world);
    assert_eq!(face_count(world, &flange), 2, "one fillet and one flange");
    assert_smooth_seams(world, &flange, false);
}

#[when(regex = r"^I enter a Wall Angle of (-?\d+) degrees$")]
fn when_enter_wall_angle(world: &mut BddWorld, angle: String) {
    fill_field(world, "Wall Angle", &format!("{angle} deg"));
}

#[then("the value is refused because the range is -89 to 89 degrees")]
fn then_wall_angle_refused(world: &mut BddWorld) {
    assert_value_refused(world, &["-89", "89"]);
}

/// The flange starts at the side of a flat panel and goes down. The angle turns it away from the
/// panel, thus its length and its extent along the vector are not the same.
#[given("the drafted flange preview with a non-zero angle")]
fn given_drafted_flange_preview(world: &mut BddWorld) {
    add_flat_patch(world, PANEL, [0.0, 10.0], [0.0, 10.0]);
    begin(world, DRAFT_FLANGE);
    pick_edge_near(world, "Edges or Profile", SIDE);
    set_open_choice(world, "Type", "Sweep");
    let pressed = world.click_widget_with_role("Sweep Direction", "button");
    pressed.unwrap_or_else(|e| panic!("press \"Sweep Direction\": {e}"));
    click_ui_widget(world, "Z Axis");
    fill_field(world, "Distance", "15 mm");
    fill_field(world, "Angle", "20 deg");
}

#[when("I set Length Mode to Projected")]
fn when_set_length_mode_projected(world: &mut BddWorld) {
    set_open_choice(world, "Length Mode", "Projected");
    accept(world);
}

#[then("the flange extends until its offset from the input curve equals the length value")]
fn then_flange_offset_equals_length(world: &mut BddWorld) {
    let flange = made(world);
    let is_down = body_box(world, &flange)[1][2].abs() < 1e-3;
    let range = if is_down { [-1.5, 0.0] } else { [0.0, 1.5] };
    assert_extent(world, &flange, 2, range);
}
