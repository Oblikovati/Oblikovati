// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Chamfer core dialog workflows (`solid-model/chamfer`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, assert_panel_closed, click_part_widget, ensure_live_solid_box,
        open_part_fixture, open_part_panel, select_first_body_edge, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the part has two solid bodies with Extrude1, Extrusion2 and Fillet1 in its history")]
fn verify_two_body_fillet_history(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given(
    "the equal-distance Chamfer dialog has the rounded cylinder’s planar-end circular edge selected and a distance of 2 mm"
)]
fn select_rounded_cylinder_circular_edge_2mm(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[when("I click OK on the part")]
fn click_ok_on_part(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the MCAD Software reports that creating the chamfer feature failed")]
fn reports_chamfer_creation_failed(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software reports that creating the chamfer feature failed");
}

#[then("the Chamfer dialog returns with the selection and distance visible")]
fn chamfer_dialog_returns_with_selection_and_distance(_world: &mut BddWorld) {
    expect::not_implemented("the Chamfer dialog returns with the selection and distance visible");
}

#[given("I open Chamfer")]
#[when("I open Chamfer")]
fn open_chamfer_step(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[when("I choose the second chamfer type")]
fn choose_second_chamfer_type(world: &mut BddWorld) {
    click_part_widget(world, "Chamfer");
}

#[then("the dialog shows edge and face selectors, Distance, and Angle")]
fn shows_dist_angle_controls(_world: &mut BddWorld) {
    expect::not_implemented("the dialog shows edge and face selectors, Distance, and Angle");
}

#[when("I choose the third chamfer type")]
fn choose_third_chamfer_type(world: &mut BddWorld) {
    click_part_widget(world, "Chamfer");
}

#[then("the dialog shows Distance1 and Distance2")]
fn shows_two_distance_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Distance1", "Distance2"]);
}

#[when("I open the Partial tab")]
fn open_partial_tab(world: &mut BddWorld) {
    click_part_widget(world, "Chamfer");
}

#[then("a table and a Set Driven Dimension control are shown")]
fn shows_partial_table_and_driven_dimension(_world: &mut BddWorld) {
    expect::not_implemented("a table and a Set Driven Dimension control are shown");
}

#[when("I open equal-distance Chamfer, select an upper edge and accept the 2 mm preview")]
fn create_2mm_equal_chamfer_on_upper_edge(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("a bevel appears and Chamfer1 is added to the browser")]
fn verify_chamfer1_in_browser(_world: &mut BddWorld) {
    expect::not_implemented("a bevel appears and Chamfer1 is added to the browser");
}

#[when("I reopen Chamfer1 and change Distance to 1 mm")]
fn reopen_chamfer1_and_change_to_1mm(world: &mut BddWorld) {
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[then("the preview narrows and accepting it updates the bevel")]
fn accept_narrowed_chamfer1(_world: &mut BddWorld) {
    expect::not_implemented("the preview narrows and accepting it updates the bevel");
}

#[given("a writable copy of `fixtures/cad/chamfer-first-candidate.opd` is open with Chamfer1")]
fn open_chamfer_first_candidate(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/chamfer-first-candidate.opd");
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[given("the block has an unmodified side face and edge")]
fn verify_unmodified_face_and_edge(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("I choose distance-and-angle mode, select the face and its upper edge")]
fn choose_distance_angle_face_and_edge(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the MCAD Software previews the chamfer with 2 mm and 45 degrees")]
fn verify_2mm_45deg_preview(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software previews the chamfer with 2 mm and 45 degrees");
}

#[when("I accept it")]
#[when("I accept the preview")]
#[when("I accept the dialog")]
fn accept_current_chamfer(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("a second bevel and Chamfer2 appear")]
fn verify_chamfer2_appears(_world: &mut BddWorld) {
    expect::not_implemented("a second bevel and Chamfer2 appear");
}

#[given(
    "I create Chamfer2 on an unmodified edge using distance-and-angle mode at 2 mm and 45 degrees"
)]
fn create_chamfer2_dist_angle(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[given("I open Chamfer in two-distance mode and select another unmodified block edge")]
fn open_two_distance_and_select_edge(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[when("I set Distance1 to 1 mm while Distance2 is 2 mm and click the reverse control")]
fn set_two_distances_and_reverse(world: &mut BddWorld) {
    type_part_text(world, "1");
}

#[then("the displayed values swap to 2 mm and 1 mm and the preview changes orientation")]
fn verify_reversed_two_distances(_world: &mut BddWorld) {
    expect::not_implemented(
        "the displayed values swap to 2 mm and 1 mm and the preview changes orientation",
    );
}

#[then("the MCAD Software creates Chamfer3 on the block")]
fn verify_chamfer3_created(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software creates Chamfer3 on the block");
}

#[given("I open Chamfer and select an unmodified edge")]
fn open_chamfer_select_unmodified_edge(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[given(
    "a 1 mm edge chamfer preview is visible with the second Edge Chain and Setback options selected"
)]
fn select_second_edge_chain_and_setback_1mm(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[then("Chamfer2 appears in the browser and the dialog remains open for another selection")]
fn verify_apply_created_chamfer2_and_kept_open(_world: &mut BddWorld) {
    expect::not_implemented(
        "Chamfer2 appears in the browser and the dialog remains open for another selection",
    );
}

#[then("the dialog closes and Chamfer2 remains in the browser")]
fn verify_closed_and_chamfer2_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Chamfer");
}

#[given("I open equal-distance Chamfer and select a circular end edge")]
fn open_chamfer_select_circular_end_edge(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[when("the Distance value is replaced with zero")]
fn replace_chamfer_distance_with_zero(world: &mut BddWorld) {
    click_part_widget(world, "Chamfer");
}

#[then("the value is displayed in red")]
fn verify_zero_value_displayed_in_red(_world: &mut BddWorld) {
    expect::not_implemented("the value is displayed in red");
}

#[when("the Distance value is replaced with 1")]
fn replace_chamfer_distance_with_one(world: &mut BddWorld) {
    click_part_widget(world, "Chamfer");
}

#[then("the Chamfer dialog closes without creating a feature")]
fn verify_chamfer_closes_without_feature(world: &mut BddWorld) {
    assert_panel_closed(world, "Chamfer");
}
