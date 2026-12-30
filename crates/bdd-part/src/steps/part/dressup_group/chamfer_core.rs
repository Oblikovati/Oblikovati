// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Chamfer core dialog workflows (`solid-model/chamfer`, #4305).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{assert_body_count, body_volume_cm3, circular_end_face},
            preview_view,
            shared::{execute_part_command, open_part_fixture},
            solid_pick::{self, straight_length},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(in crate::steps::part) const COMMAND: &str = "Modify.Chamfer";
pub(in crate::steps::part) const TITLE: &str = "Chamfer";
pub(super) const DRIVEN: &str = "Set Driven Dimension";
const ANGLE_MODE: &str = "DistanceAndAngle";
pub(super) const TWO_DISTANCES: &str = "TwoDistances";
/// The camera of a new view looks from this side, with Y up.
const TO_CAMERA: [f64; 3] = [1.0, 1.0, 1.0];
const UPPER_FRONT: [f64; 3] = [0.0, 1.0, 1.0];
/// Sides of a block with an edge that the camera sees.
const EDGE_SIDES: [[f64; 3]; 5] = [
    UPPER_FRONT,
    [1.0, 1.0, 0.0],
    [1.0, 0.0, 1.0],
    [0.0, 1.0, -1.0],
    [-1.0, 1.0, 0.0],
];

fn start_on_edge(world: &mut BddWorld, side: [f64; 3]) {
    let edge = solid_pick::edge_toward(world, 0, side);
    start_on(world, edge);
}

/// Keep the volume before the bevel and the length of the edge, open the panel and pick the edge.
pub(super) fn start_on(world: &mut BddWorld, edge: String) {
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
    world.part.edge_length_cm = Some(straight_length(world, 0, &edge));
    panel::open(world, COMMAND, TITLE);
    panel::pick_edges(world, "Edges", &[edge]);
}

/// An edge between two of the six sides of the block: a bevel touches none of its two faces.
fn free_edge(world: &BddWorld, index: usize) -> String {
    let longest = EDGE_SIDES.map(|side| {
        let edge = solid_pick::edge_toward(world, 0, side);
        (straight_length(world, 0, &edge), edge)
    });
    let mut free = longest.to_vec();
    free.dedup_by(|a, b| a.1 == b.1);
    let count = free.len();
    let found = free.into_iter().nth(index);
    found
        .unwrap_or_else(|| panic!("free edge {index}: expected one of {count}"))
        .1
}

pub(super) fn start_on_free_edge(world: &mut BddWorld, index: usize) {
    let edge = free_edge(world, index);
    start_on(world, edge);
}

/// Accept the panel and keep the volume that a straight bevel with these sides removes.
fn accept_bevel(world: &mut BddWorld, first_cm: f64, second_cm: f64) {
    let length = world.part.edge_length_cm.expect("the length of the edge");
    world.part.removed_cm3 = Some(first_cm * second_cm / 2.0 * length);
    panel::accept(world, TITLE);
}

fn assert_bevel(world: &mut BddWorld) {
    let before = world
        .part
        .last_volume_cm3
        .expect("the volume before the bevel");
    let removed = world.part.removed_cm3.expect("the removed volume");
    let after = body_volume_cm3(world, 0);
    panel::same_volume(before - after, removed);
    world.part.last_volume_cm3 = Some(after);
}

#[given("the part has two solid bodies with Extrude1, Extrusion2 and Fillet1 in its history")]
fn verify_two_body_fillet_history(world: &mut BddWorld) {
    expect::browser_rows(world, &["Extrude1", "Extrusion2", "Fillet1"], true);
    assert_body_count(world, 2);
}

#[given(
    "the equal-distance Chamfer dialog has the rounded cylinder’s planar-end circular edge selected and a distance of 2 mm"
)]
fn select_rounded_cylinder_circular_edge_2mm(world: &mut BddWorld) {
    let (_, cylinders) = panel::block_and_cylinders(world);
    let rounded = *cylinders.first().expect("the rounded cylinder");
    let edge = solid_pick::edge_toward(world, rounded, [0.0, 0.0, 1.0]);
    solid_pick::look_at_edge(world, rounded, &edge);
    panel::open(world, COMMAND, TITLE);
    panel::press(world, "Edges", "button");
    solid_pick::click_edge(world, rounded, &edge);
    expect::field_value(world, "Edges", "1 (min 1)");
    expect::field_value(world, "Distance", "2 mm");
}

#[when("I click OK on the part")]
fn click_ok_on_part(world: &mut BddWorld) {
    panel::press(world, "OK", "button");
}

#[then("the MCAD Software reports that creating the chamfer feature failed")]
fn reports_chamfer_creation_failed(world: &mut BddWorld) {
    panel::refused(world, TITLE);
}

#[then("the Chamfer dialog returns with the selection and distance visible")]
fn chamfer_dialog_returns_with_selection_and_distance(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::field_value(world, "Edges", "1 (min 1)");
    expect::field_value(world, "Distance", "2 mm");
}

#[given("I open Chamfer")]
fn open_chamfer_step(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
}

#[when("I open Chamfer")]
fn open_chamfer_default_placement(world: &mut BddWorld) {
    execute_part_command(world, COMMAND);
    expect::panel_open(world, &[TITLE], true);
}

#[when("I choose the second chamfer type")]
fn choose_second_chamfer_type(world: &mut BddWorld) {
    panel::choose(world, "Mode", ANGLE_MODE);
}

#[then("the dialog shows edge and face selectors, Distance, and Angle")]
fn shows_dist_angle_controls(world: &mut BddWorld) {
    expect::field_value(world, "Edges", "0 (min 1)");
    expect::field_value(world, "Reference Face", "0/1");
    expect::field_value(world, "Distance", "2 mm");
    expect::field_value(world, "Angle", "45 deg");
}

#[when("I choose the third chamfer type")]
fn choose_third_chamfer_type(world: &mut BddWorld) {
    panel::choose(world, "Mode", TWO_DISTANCES);
}

#[then("the dialog shows Distance1 and Distance2")]
fn shows_two_distance_controls(world: &mut BddWorld) {
    expect::field_value(world, "Distance", "2 mm");
    expect::field_value(world, "Second Distance", "2 mm");
}

#[when("I open the Partial tab")]
fn open_partial_tab(world: &mut BddWorld) {
    panel::press(world, "Partial", "check box");
}

#[then("a table and a Set Driven Dimension control are shown")]
fn shows_partial_table_and_driven_dimension(world: &mut BddWorld) {
    panel::reveal(world, "Distance to Start");
    expect::field_value(world, "Distance to Start", "0 mm");
    panel::reveal(world, "Partial Length");
    expect::field_value(world, "Partial Length", "10 mm");
    panel::reveal(world, DRIVEN);
    expect::field_value(world, DRIVEN, "To End");
}

#[when("I open equal-distance Chamfer, select an upper edge and accept the 2 mm preview")]
fn create_2mm_equal_chamfer_on_upper_edge(world: &mut BddWorld) {
    start_on_edge(world, UPPER_FRONT);
    preview_view::shown(world);
    accept_bevel(world, 0.2, 0.2);
}

#[then("a bevel appears and Chamfer1 is added to the browser")]
fn verify_chamfer1_in_browser(world: &mut BddWorld) {
    panel::healthy(world, "Chamfer1");
    assert_bevel(world);
}

#[when("I reopen Chamfer1 and change Distance to 1 mm")]
fn reopen_chamfer1_and_change_to_1mm(world: &mut BddWorld) {
    panel::reopen(world, "Chamfer1", TITLE);
    expect::field_value(world, "Distance", "2 mm");
    panel::enter(world, "Distance", "1 mm");
}

#[then("the preview narrows and accepting it updates the bevel")]
fn accept_narrowed_chamfer1(world: &mut BddWorld) {
    preview_view::shown(world);
    panel::accept(world, TITLE);
    let wide = world
        .part
        .last_volume_cm3
        .expect("the volume with the 2 mm bevel");
    let before = wide + world.part.removed_cm3.expect("the removed volume");
    let removed = before - body_volume_cm3(world, 0);
    // A bevel of 1 mm removes a quarter of the volume of a bevel of 2 mm.
    panel::same_volume(removed, (before - wide) / 4.0);
}

#[given("a writable copy of `fixtures/cad/chamfer-first-candidate.opd` is open with Chamfer1")]
fn open_chamfer_first_candidate(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/chamfer-first-candidate.opd");
    expect::browser_rows(world, &["Chamfer1"], true);
}

#[given("the block has an unmodified side face and edge")]
fn verify_unmodified_face_and_edge(world: &mut BddWorld) {
    let edge = free_edge(world, 0);
    assert!(
        straight_length(world, 0, &edge) > 0.0,
        "expected a straight free edge"
    );
}

#[when("I choose distance-and-angle mode, select the face and its upper edge")]
fn choose_distance_angle_face_and_edge(world: &mut BddWorld) {
    start_on_free_edge(world, 0);
    panel::choose(world, "Mode", ANGLE_MODE);
}

#[then("the MCAD Software previews the chamfer with 2 mm and 45 degrees")]
fn verify_2mm_45deg_preview(world: &mut BddWorld) {
    expect::field_value(world, "Distance", "2 mm");
    expect::field_value(world, "Angle", "45 deg");
    preview_view::shown(world);
}

#[when("I accept it")]
#[when("I accept the preview")]
#[when("I accept the dialog")]
fn accept_current_chamfer(world: &mut BddWorld) {
    panel::accept(world, TITLE);
}

#[then("a second bevel and Chamfer2 appear")]
fn verify_chamfer2_appears(world: &mut BddWorld) {
    panel::healthy(world, "Chamfer2");
    let before = world
        .part
        .last_volume_cm3
        .expect("the volume before Chamfer2");
    assert!(
        body_volume_cm3(world, 0) < before,
        "Chamfer2 removed no material"
    );
}

#[given(
    "I create Chamfer2 on an unmodified edge using distance-and-angle mode at 2 mm and 45 degrees"
)]
fn create_chamfer2_dist_angle(world: &mut BddWorld) {
    start_on_free_edge(world, 0);
    panel::choose(world, "Mode", ANGLE_MODE);
    panel::accept(world, TITLE);
    panel::healthy(world, "Chamfer2");
}

#[given("I open Chamfer in two-distance mode and select another unmodified block edge")]
fn open_two_distance_and_select_edge(world: &mut BddWorld) {
    start_on_free_edge(world, 1);
    panel::choose(world, "Mode", TWO_DISTANCES);
}

#[when("I set Distance1 to 1 mm while Distance2 is 2 mm and click the reverse control")]
fn set_two_distances_and_reverse(world: &mut BddWorld) {
    panel::enter(world, "Distance", "1 mm");
    expect::field_value(world, "Second Distance", "2 mm");
    world.part.last_preview = Some(preview_view::shown(world).numbers());
    panel::press(world, "Swap Distances", "button");
}

#[then("the displayed values swap to 2 mm and 1 mm and the preview changes orientation")]
fn verify_reversed_two_distances(world: &mut BddWorld) {
    expect::field_value(world, "Distance", "2 mm");
    expect::field_value(world, "Second Distance", "1 mm");
    let before = world
        .part
        .last_preview
        .expect("the preview before the change");
    preview_view::wait_until(world, "another preview", |now| {
        now.pixels > 0 && now.numbers() != before
    });
}

#[then("the MCAD Software creates Chamfer3 on the block")]
fn verify_chamfer3_created(world: &mut BddWorld) {
    panel::healthy(world, "Chamfer3");
}

#[given("I open Chamfer and select an unmodified edge")]
fn open_chamfer_select_unmodified_edge(world: &mut BddWorld) {
    start_on_free_edge(world, 0);
}

#[given(
    "a 1 mm edge chamfer preview is visible with the second Edge Chain and Setback options selected"
)]
fn select_second_edge_chain_and_setback_1mm(world: &mut BddWorld) {
    panel::enter(world, "Distance", "1 mm");
    panel::reveal(world, "Edge Chain");
    panel::choose(world, "Edge Chain", "Single");
    panel::reveal(world, "Setback");
    panel::choose(world, "Setback", "No Setback");
    preview_view::shown_on_a_side(world);
}

#[then("Chamfer2 appears in the browser and the dialog remains open for another selection")]
fn verify_apply_created_chamfer2_and_kept_open(world: &mut BddWorld) {
    expect::browser_rows(world, &["Chamfer2"], true);
    panel::healthy(world, "Chamfer2");
    expect::panel_open(world, &[TITLE], true);
    panel::field_holds(world, "Edges", "0 (min 1)");
}

#[then("the dialog closes and Chamfer2 remains in the browser")]
fn verify_closed_and_chamfer2_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], false);
    expect::browser_rows(world, &["Chamfer2"], true);
}

#[given("I open equal-distance Chamfer and select a circular end edge")]
fn open_chamfer_select_circular_end_edge(world: &mut BddWorld) {
    circular_end_face(world);
    start_on_edge(world, TO_CAMERA);
}

#[when("the Distance value is replaced with zero")]
fn replace_chamfer_distance_with_zero(world: &mut BddWorld) {
    panel::enter(world, "Distance", "0");
}

#[then("the value is displayed in red")]
fn verify_zero_value_displayed_in_red(world: &mut BddWorld) {
    // The message at the field is the red mark: the tree of accessible items has no colors.
    expect::text_shown(world, &["distance"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the Distance value is replaced with 1")]
fn replace_chamfer_distance_with_one(world: &mut BddWorld) {
    panel::enter(world, "Distance", "1");
}

#[then("the Chamfer dialog closes without creating a feature")]
fn verify_chamfer_closes_without_feature(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], false);
    preview_view::absent(world);
    expect::browser_rows(world, &["Chamfer1"], false);
}
