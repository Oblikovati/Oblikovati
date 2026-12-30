// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `boundary-patch` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        drawn_part, panel,
        patterns_work_group::ops::{copy_planar_faces, sketch_index_named, work_surface_count},
        preview_view,
        shared::{add_feature_wire, assert_panel_closed, open_part_fixture},
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const COMMAND: &str = "Surface.BoundaryPatch";
const TITLE: &str = "Boundary Patch";
const EDGES: &str = "Edges or Profile";
const CHAIN: &str = "Automatic Edge Chain";
const RAILS: &str = "Guide Rails";
const LOWER: [f64; 2] = [0.0, -1.0];
const UPPER: [f64; 2] = [0.0, 1.0];
const RIGHT: [f64; 2] = [1.0, 0.0];

/// Click the sketch line that is farthest in a direction, for the active field of the panel.
fn click_side(world: &mut BddWorld, sketch: i64, toward: [f64; 2]) {
    let reach = |[x, y]: &[f64; 2]| x * toward[0] + y * toward[1];
    let sides = drawn_part::middles_of_lines(world, sketch).into_iter();
    let side = sides.max_by(|a, b| reach(a).total_cmp(&reach(b)));
    let [x, y] = side.expect("a line in the sketch");
    solid_pick::click_space(world, [x, y, 0.0]);
}

fn pick_side(world: &mut BddWorld, field: &str, toward: [f64; 2]) {
    panel::press(world, field, "button");
    click_side(world, 0, toward);
}

fn can_accept(world: &BddWorld, enabled: bool) {
    expect::widget_enabled(world, &["OK", "Apply"], enabled);
}

fn holds_condition(world: &BddWorld) {
    expect::field_value(world, "Continuity", "G1");
    expect::field_value(world, "Tangent Weight", "0.7");
}

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/revolve/revolve-profile.opd\" is open with its rectangular sketch visible"
)]
fn open_revolve_profile_rectangular(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
}

#[given("Boundary Patch is open with Automatic Edge Chain enabled")]
fn boundary_patch_open_auto_chain(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    expect::widget_checked(world, &[CHAIN], true);
}

#[when("I select an edge of the rectangular boundary")]
fn select_edge_of_rectangular_boundary(world: &mut BddWorld) {
    pick_side(world, EDGES, LOWER);
}

#[then("Edges1 reports four selected edges and OK and Apply become available")]
fn edges1_four_edges_ok_apply_available(world: &mut BddWorld) {
    panel::field_holds(world, EDGES, "4");
    can_accept(world, true);
}

#[given("the four-edge boundary is selected in Boundary Patch")]
fn four_edge_boundary_selected(world: &mut BddWorld) {
    boundary_patch_open_auto_chain(world);
    select_edge_of_rectangular_boundary(world);
    panel::field_holds(world, EDGES, "4");
}

#[when("I choose the second condition icon and enter a weight of 0.7")]
fn choose_second_condition_and_weight(world: &mut BddWorld) {
    panel::choose(world, "Continuity", "G1");
    panel::enter(world, "Tangent Weight", "0.7");
}

#[then("the condition icon and weight field reflect those choices")]
fn condition_and_weight_reflected(world: &mut BddWorld) {
    holds_condition(world);
}

#[given(
    "a disposable copy of `fixtures/cad/boundary-patch/six-solids-five-loops-candidate.opd` is open with Sketch9 visible"
)]
#[given(
    "a disposable copy of the native fixture \"fixtures/cad/boundary-patch/six-solids-five-loops-candidate.opd\" is open with Sketch9 visible"
)]
fn open_six_solids_five_loops(world: &mut BddWorld) {
    open_part_fixture(
        world,
        "fixtures/cad/boundary-patch/six-solids-five-loops-candidate.opd",
    );
}

#[given(
    "the user creates four separate surface patches from the three upper rectangular loops and the lower-left loop of Sketch9"
)]
fn create_four_patches_on_sketch9(world: &mut BddWorld) {
    let sketch = sketch_index_named(world, "Sketch9");
    for i in 0..4 {
        add_feature_wire(
            world,
            "boundaryPatch",
            json!({ "sketchIndex": sketch, "profileIndex": i }),
        );
    }
}

#[given("Sketch9 is made visible again, leaving the lower-right rectangular loop available")]
fn make_sketch9_visible_again(world: &mut BddWorld) {
    let sketch = sketch_index_named(world, "Sketch9");
    let info = drawn_part::sketch_info(world, sketch);
    assert!(info.visible, "Sketch9 must be visible: {info:?}");
}

#[given("Boundary Patch has automatically chained all four edges of that lower-right loop")]
fn chain_lower_right_loop(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    expect::widget_checked(world, &[CHAIN], true);
    panel::press(world, EDGES, "button");
    let sketch = sketch_index_named(world, "Sketch9");
    // The lines of this loop are the only ones that are far to the right and low.
    click_side(world, sketch, [1.0, -1.0]);
    panel::field_holds(world, EDGES, "4");
}

#[given("the second boundary condition is selected with weight 0.7")]
fn second_condition_selected_with_weight_0_7(world: &mut BddWorld) {
    choose_second_condition_and_weight(world);
}

#[then(
    "the dialog closes and Srf5 appears under Surface Bodies, increasing the count from four to five"
)]
fn dialog_closes_and_srf5_appears(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
    assert_eq!(work_surface_count(world), 5, "surface bodies");
    expect::browser_rows(world, &["Surface Bodies(5)", "Srf5"], true);
}

#[given(
    "the user creates four separate zero-offset surfaces from four distinct planar block faces"
)]
fn create_four_zero_offset_surfaces(world: &mut BddWorld) {
    copy_planar_faces(world, 4);
}

#[given(
    "the user creates Boundary Patch1 from the lower-right four-edge loop of Sketch9 using the second condition and weight 0.7"
)]
fn create_boundary_patch1_lower_right(world: &mut BddWorld) {
    let sketch = sketch_index_named(world, "Sketch9");
    add_feature_wire(
        world,
        "boundaryPatch",
        json!({
            "sketchIndex": sketch, "profileIndex": 4,
            "condition": "tangent", "tangentWeight": 0.7,
        }),
    );
}

#[given("Boundary Patch1 retains that condition and weight")]
fn boundary_patch1_retains_condition_and_weight(world: &mut BddWorld) {
    panel::reopen(world, "BoundaryPatch1", TITLE);
    holds_condition(world);
    panel::cancel(world, TITLE);
}

#[when("I edit it, choose the first condition icon, and cancel")]
fn edit_patch1_choose_first_and_cancel(world: &mut BddWorld) {
    panel::reopen(world, "BoundaryPatch1", TITLE);
    panel::choose(world, "Continuity", "G0");
    panel::cancel(world, TITLE);
}

#[then("reopening it shows the second condition icon and weight 0.7")]
fn reopening_shows_second_condition_and_weight(world: &mut BddWorld) {
    panel::reopen(world, "BoundaryPatch1", TITLE);
    holds_condition(world);
}

#[given("a visible diagonal crosses the area inside the boundary")]
fn visible_diagonal_crosses_boundary(world: &mut BddWorld) {
    let sides = drawn_part::middles_of_lines(world, 0);
    let far = |axis: usize| sides.iter().map(|side| side[axis]).fold(f64::MIN, f64::max);
    let low = |axis: usize| sides.iter().map(|side| side[axis]).fold(f64::MAX, f64::min);
    let corner = |at: [f64; 2]| at.map(|cm| cm * 10.0);
    let ends = [corner([low(0), low(1)]), corner([far(0), far(1)])];
    drawn_part::line(world, 0, ends);
    let count = drawn_part::middles_of_lines(world, 0).len();
    assert_eq!(count, sides.len() + 1, "lines with the diagonal");
}

#[given("a new Boundary Patch is open with Automatic Edge Chain cleared")]
fn open_boundary_patch_auto_chain_cleared(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::press(world, CHAIN, "check box");
    expect::widget_checked(world, &[CHAIN], false);
}

#[when("I select the lower edge")]
fn select_lower_edge(world: &mut BddWorld) {
    pick_side(world, EDGES, LOWER);
}

#[then("Edges1 shows one selected edge and OK and Apply remain disabled")]
#[then("Edges1 still shows one selected edge and OK and Apply remain disabled")]
fn edges1_one_edge_ok_apply_disabled(world: &mut BddWorld) {
    panel::field_holds(world, EDGES, "1");
    can_accept(world, false);
}

#[when("I click the visible diagonal")]
fn click_visible_diagonal(world: &mut BddWorld) {
    let sides = drawn_part::middles_of_lines(world, 0);
    let [x, y] = *sides.last().expect("the diagonal");
    solid_pick::click_space(world, [x, y, 0.0]);
}

#[when("I select the right edge")]
fn select_right_edge(world: &mut BddWorld) {
    pick_side(world, EDGES, RIGHT);
}

#[then("Edges2 shows one selected edge, a preview appears, and OK and Apply become available")]
fn edges2_one_edge_preview_and_ok_apply(world: &mut BddWorld) {
    panel::field_holds(world, EDGES, "2");
    preview_view::shown_on_a_side(world);
    can_accept(world, true);
}

#[given("the user selects the lower and right edges and a Boundary Patch preview is visible")]
fn select_lower_and_right_edges_with_preview(world: &mut BddWorld) {
    open_boundary_patch_auto_chain_cleared(world);
    select_lower_edge(world);
    select_right_edge(world);
    preview_view::shown_on_a_side(world);
}

#[when("I activate Guide Rails and select the upper edge")]
fn activate_guide_rails_and_select_upper(world: &mut BddWorld) {
    pick_side(world, RAILS, UPPER);
}

#[then("a 1. Edge selection indicator appears")]
fn guide_rail_indicator_appears(world: &mut BddWorld) {
    panel::field_holds(world, RAILS, "1");
}

#[when("I cancel the trial")]
fn cancel_the_trial(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
}

#[then("the trial is canceled")]
fn trial_is_canceled(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
    assert_eq!(work_surface_count(world), 0, "surfaces after the cancel");
}
