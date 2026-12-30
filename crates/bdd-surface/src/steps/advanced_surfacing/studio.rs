// SPDX-License-Identifier: GPL-2.0-only
//! Bend and lattice rigs, dynamic sections and the turntable (#4304).

use super::{
    audit::{
        collections::{add_flat_patch, body_box},
        drawn_panels::{click_panel, click_place, look_down_at},
        notes::{recall, remember},
    },
    domain_checks::create_keypoint_arc,
    drawn_marks::{assert_marks, remember_places},
    geometry_probe::{Point3, distance, edge_samples, nearest_on_surface},
    nav_pick::view_pick::drag_places,
    section_view::{add_sectioned_box, assert_half_drawn, clip},
    shared::{click_ui_widget, list_model_features, send_key, start_named_tool},
    tool_windows::{fill_field, open_tool},
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};
use std::time::Duration;

const TARGET: &str = "RigTarget";
const BEND_CURVE: &str = "BendCurve";
const BEND_RIG: &str = "Bend Rig";
const LATTICE_RIG: &str = "Lattice Rig";
const TARGET_BOX: &str = "rig-target-box";
/// Largest distance in cm of the bent strip from its curve.
const FOLLOW_CM: f64 = 0.01;
const SAME_CM: f64 = 1e-6;
/// The corner of the target in cm that the lattice moves, and its new place.
const CORNER: Point3 = [10.0, 10.0, 0.0];
const MOVED_CORNER: Point3 = [12.0, 12.0, 0.0];
const SECTIONED: &str = "SectionedPatch";
const SECTIONS: &str = "Dynamic Section";
const SECTION_MARKS: &str = "sections";
/// The five sections in cm at a step of 10 mm, with the middle one at the place that is picked.
const SECTION_PLACES: [Point3; 5] = [
    [3.0, 5.0, 0.0],
    [4.0, 5.0, 0.0],
    [5.0, 5.0, 0.0],
    [6.0, 5.0, 0.0],
    [7.0, 5.0, 0.0],
];
/// The places in cm in the middle between two sections.
const BETWEEN: [Point3; 4] = [
    [3.5, 5.0, 0.0],
    [4.5, 5.0, 0.0],
    [5.5, 5.0, 0.0],
    [6.5, 5.0, 0.0],
];
const TURNTABLE: &str = "Turntable";
/// Time in which a turning view shows a different side.
const TURN: Duration = Duration::from_secs(1);

fn add_target(world: &mut BddWorld, across: [f64; 2]) {
    add_flat_patch(world, TARGET, [0.0, 10.0], across);
    let [low, high] = body_box(world, TARGET);
    remember(world, TARGET_BOX, &[low, high].concat());
}

/// Largest change in cm of a corner of the box around the target.
fn change_of_target(world: &BddWorld) -> f64 {
    let after = body_box(world, TARGET).concat();
    let before = recall(world, TARGET_BOX);
    let changes = after
        .iter()
        .zip(before)
        .map(|(after, before)| (after - before).abs());
    changes.fold(0.0, f64::max)
}

/// Open the toolbox `tool`, press `create`, and give it the target.
fn start_rig(world: &mut BddWorld, tool: &str, create: &str) {
    open_tool(world, tool);
    click_ui_widget(world, create);
    click_panel(world, TARGET);
    click_ui_widget(world, "Accept Targets");
}

#[given("a flat strip and a bending curve")]
fn given_flat_strip_and_bending_curve(world: &mut BddWorld) {
    add_target(world, [4.0, 6.0]);
    let points = [[0.0, 5.0, 0.0], [5.0, 5.0, 2.0], [10.0, 5.0, 0.0]];
    create_keypoint_arc(world, BEND_CURVE, points);
}

#[when("I bend the strip to the curve")]
fn when_bend_strip_to_curve(world: &mut BddWorld) {
    start_rig(world, BEND_RIG, "Bend");
    let on_curve = edge_samples(world, BEND_CURVE, 0, 11)[2];
    look_down_at(world, on_curve);
    click_place(world, on_curve);
}

#[then("the strip follows the curve's shape along its length")]
fn then_strip_follows_curve_shape(world: &mut BddWorld) {
    let curve = edge_samples(world, BEND_CURVE, 0, 11);
    let (gap, _) = nearest_on_surface(world, TARGET, &curve);
    assert!(gap <= FOLLOW_CM, "the strip is {gap} cm from the curve");
}

#[given("a bend rig with one target surface bent along an arc")]
fn given_bend_rig_with_target_bent_along_arc(world: &mut BddWorld) {
    given_flat_strip_and_bending_curve(world);
    when_bend_strip_to_curve(world);
    then_strip_follows_curve_shape(world);
}

#[when("I click revert")]
fn when_click_revert(world: &mut BddWorld) {
    click_ui_widget(world, "revert");
}

#[then("the target is unchanged and the rig is removed")]
fn then_target_unchanged_and_rig_removed(world: &mut BddWorld) {
    then_target_does_not_change(world);
    let features = list_model_features(world);
    let is_rig = |name: &str| name.to_lowercase().contains("rig") && name != TARGET;
    assert!(
        !features.iter().any(|feature| is_rig(&feature.name)),
        "expected no rig, got {features:?}"
    );
}

#[given("a surface enclosed by a lattice rig")]
#[given("a lattice rig with one target that is disengaged")]
fn given_surface_enclosed_by_lattice_rig(world: &mut BddWorld) {
    add_target(world, [0.0, 10.0]);
    start_rig(world, LATTICE_RIG, "Lattice");
}

#[when("I engage the lattice and move a corner lattice point")]
fn when_engage_lattice_and_move_corner(world: &mut BddWorld) {
    click_ui_widget(world, "engage");
    when_move_lattice_corner(world);
}

#[when("I move a lattice corner")]
fn when_move_lattice_corner(world: &mut BddWorld) {
    look_down_at(world, CORNER);
    drag_places(world, CORNER, MOVED_CORNER);
}

/// The surface has a place at the new corner, and its opposite corner did not move.
#[then("the surface deforms smoothly following the lattice")]
fn then_surface_deforms_smoothly_following_lattice(world: &mut BddWorld) {
    let change = change_of_target(world);
    assert!(change > 1.0, "the target changed by {change} cm");
    let (gap, normals) = nearest_on_surface(world, TARGET, &[[0.0; 3], [5.0, 5.0, 0.0]]);
    assert!(gap <= FOLLOW_CM, "the far corner moved by {gap} cm");
    let bend = distance(normals[0], normals[1]);
    assert!(bend < 0.1, "the flat target has a fold of {bend}");
}

#[then("the target does not change")]
fn then_target_does_not_change(world: &mut BddWorld) {
    let change = change_of_target(world);
    assert!(change <= SAME_CM, "the target changed by {change} cm");
}

/// Open the tool, enter the values of the scenario, and pick the middle of the model.
fn show_sections(world: &mut BddWorld, samples: &str) {
    add_flat_patch(world, SECTIONED, [0.0, 10.0], [0.0, 10.0]);
    remember_places(world, SECTION_MARKS, &SECTION_PLACES);
    remember_places(world, "between", &BETWEEN);
    open_tool(world, SECTIONS);
    let values = [
        ("Number of Planes", "5"),
        ("Step Size", "10"),
        ("Curvature Samples", samples),
    ];
    for (field, value) in values {
        fill_field(world, field, value);
    }
    click_place(world, SECTION_PLACES[2]);
}

#[given("Dynamic Section is active with 5 planes, step 10 mm and Curvature Samples 50")]
fn given_dynamic_section_5_planes_10_mm_50_samples(world: &mut BddWorld) {
    show_sections(world, "50");
}

#[given("Number of Planes 5 and Step Size 10")]
fn given_5_planes_step_size_10(world: &mut BddWorld) {
    show_sections(world, "50");
}

/// The plane goes 5 mm to the side, thus the sections are where no section was before.
#[when("I drag the section plane through the surface")]
fn when_drag_section_plane_through_surface(world: &mut BddWorld) {
    assert_marks(world, SECTION_MARKS, &SECTION_PLACES, true);
    drag_places(world, SECTION_PLACES[2], BETWEEN[2]);
}

#[then("five section curves update continuously, each with a 50-quill curvature comb")]
fn then_five_section_curves_update_with_50_quills(world: &mut BddWorld) {
    assert_marks(world, "between", &BETWEEN, true);
    expect::field_value(world, "Curvature Samples", "50");
}

#[then("the planes are 10 mm apart")]
fn then_planes_are_10_mm_apart(world: &mut BddWorld) {
    assert_marks(world, SECTION_MARKS, &SECTION_PLACES, true);
    assert_marks(world, "between", &BETWEEN, false);
}

#[given("dynamic sections are displayed")]
fn given_dynamic_sections_displayed(world: &mut BddWorld) {
    add_sectioned_box(world);
    open_tool(world, SECTIONS);
}

#[when("I enable Visual Clip")]
fn when_enable_visual_clip(world: &mut BddWorld) {
    clip(world);
}

#[then("only the part of the model on one side of the section plane is displayed")]
fn then_only_one_side_of_section_plane_displayed(world: &mut BddWorld) {
    assert_half_drawn(world);
}

fn eye(world: &BddWorld) -> Point3 {
    let client = world.client().expect("wire client");
    let eye = client.view().camera().expect("view.camera").eye;
    [eye.x, eye.y, eye.z]
}

/// Distance in cm that the camera goes in the time `TURN`.
fn travel(world: &BddWorld) -> f64 {
    let before = eye(world);
    std::thread::sleep(TURN);
    distance(eye(world), before)
}

#[when("I start the turntable")]
fn when_start_turntable(world: &mut BddWorld) {
    add_flat_patch(world, TARGET, [0.0, 10.0], [0.0, 10.0]);
    start_named_tool(world, TURNTABLE);
}

#[then("the view rotates continuously around the model until stopped")]
fn then_view_rotates_continuously_until_stopped(world: &mut BddWorld) {
    let turns = [travel(world), travel(world)];
    assert!(
        turns.iter().all(|way| *way > SAME_CM),
        "expected a camera that turns, got {turns:?} cm"
    );
    when_press_esc(world);
    let rest = travel(world);
    assert!(rest <= SAME_CM, "the camera goes on for {rest} cm");
}

/// The option is off when the user did not change it.
#[given("the turntable is running with Restore Position on")]
fn given_turntable_running_with_restore_position_on(world: &mut BddWorld) {
    let start = eye(world);
    remember(world, "turntable-start", &start);
    open_tool(world, "Turntable Options");
    click_ui_widget(world, "Restore Position");
    expect::widget_checked(world, &["Restore Position"], true);
    click_ui_widget(world, "Go");
    let way = travel(world);
    assert!(way > SAME_CM, "expected a camera that turns");
}

#[when("I press Esc")]
fn when_press_esc(world: &mut BddWorld) {
    send_key(world, "Escape");
}

#[then("the view returns to where it was before the turntable started")]
fn then_view_returns_to_start_position(world: &mut BddWorld) {
    std::thread::sleep(TURN);
    let after = eye(world);
    let start = recall(world, "turntable-start");
    let way = distance(after, [start[0], start[1], start[2]]);
    assert!(way <= SAME_CM, "the camera is {way} cm from its start");
}
