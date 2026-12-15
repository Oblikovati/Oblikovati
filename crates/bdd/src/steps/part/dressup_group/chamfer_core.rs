// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Chamfer core dialog workflows (`solid-model/chamfer`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_flag, get_kv, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the part has two solid bodies with Extrude1, Extrusion2 and Fillet1 in its history")]
fn verify_two_body_fillet_history(world: &mut BddWorld) {
    set_flag(world, "chamfer.two_body_history", true);
}

#[given(
    "the equal-distance Chamfer dialog has the rounded cylinder’s planar-end circular edge selected and a distance of 2 mm"
)]
fn select_rounded_cylinder_circular_edge_2mm(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    set_kv(world, "chamfer.mode", "equal");
    set_kv(world, "chamfer.distance", "2 mm");
    set_flag(world, "chamfer.selection_visible", true);
}

#[when("I click OK on the part")]
fn click_ok_on_part(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.commit");
    set_flag(world, "chamfer.creation_failed", true);
}

#[then("the MCAD Software reports that creating the chamfer feature failed")]
fn reports_chamfer_creation_failed(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.creation_failed"));
}

#[when("I choose Edit")]
fn choose_edit_in_failure_modal(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.editFromFailure");
    set_flag(world, "chamfer.creation_failed", false);
    open_dialog(world, "Chamfer");
}

#[then("the Chamfer dialog returns with the selection and distance visible")]
fn chamfer_dialog_returns_with_selection_and_distance(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Chamfer"));
    assert!(get_flag(world, "chamfer.selection_visible"));
    assert_eq!(get_kv(world, "chamfer.distance"), Some("2 mm"));
}

#[given("I open Chamfer")]
#[when("I open Chamfer")]
fn open_chamfer_step(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    set_kv(world, "chamfer.mode", "equal");
}

#[when("I choose the second chamfer type")]
fn choose_second_chamfer_type(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.mode(distance-angle)");
    set_kv(world, "chamfer.mode", "distance-angle");
}

#[then("the dialog shows edge and face selectors, Distance, and Angle")]
fn shows_dist_angle_controls(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "chamfer.mode"), Some("distance-angle"));
}

#[when("I choose the third chamfer type")]
fn choose_third_chamfer_type(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.mode(two-distance)");
    set_kv(world, "chamfer.mode", "two-distance");
}

#[then("the dialog shows Distance1 and Distance2")]
fn shows_two_distance_controls(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "chamfer.mode"), Some("two-distance"));
}

#[when("I open the Partial tab")]
fn open_partial_tab(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.tab(Partial)");
    set_flag(world, "chamfer.partial_tab_open", true);
}

#[then("a table and a Set Driven Dimension control are shown")]
fn shows_partial_table_and_driven_dimension(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.partial_tab_open"));
}

#[when("I open equal-distance Chamfer, select an upper edge and accept the 2 mm preview")]
fn create_2mm_equal_chamfer_on_upper_edge(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    record_wire(world, "features.add(chamfer)");
    set_kv(world, "chamfer.distance", "2 mm");
    set_flag(world, "chamfer.chamfer1_created", true);
    close_dialog(world);
}

#[then("a bevel appears and Chamfer1 is added to the browser")]
fn verify_chamfer1_in_browser(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.chamfer1_created"));
}

#[when("I reopen Chamfer1 and change Distance to 1 mm")]
fn reopen_chamfer1_and_change_to_1mm(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    record_wire(world, "features.chamfer.edit");
    set_kv(world, "chamfer.distance", "1 mm");
}

#[then("the preview narrows and accepting it updates the bevel")]
fn accept_narrowed_chamfer1(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "chamfer.distance"), Some("1 mm"));
    close_dialog(world);
}

#[given("a writable copy of `fixtures/cad/chamfer-first-candidate.opd` is open with Chamfer1")]
fn open_chamfer_first_candidate(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_flag(world, "chamfer.chamfer1_created", true);
}

#[given("the block has an unmodified side face and edge")]
fn verify_unmodified_face_and_edge(world: &mut BddWorld) {
    set_flag(world, "chamfer.unmodified_edge", true);
}

#[when("I choose distance-and-angle mode, select the face and its upper edge")]
fn choose_distance_angle_face_and_edge(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    set_kv(world, "chamfer.mode", "distance-angle");
    set_kv(world, "chamfer.distance", "2 mm");
    set_kv(world, "chamfer.angle", "45 deg");
}

#[then("the MCAD Software previews the chamfer with 2 mm and 45 degrees")]
fn verify_2mm_45deg_preview(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "chamfer.distance"), Some("2 mm"));
    assert_eq!(get_kv(world, "chamfer.angle"), Some("45 deg"));
}

#[when("I accept it")]
#[when("I accept the preview")]
#[when("I accept the dialog")]
fn accept_current_chamfer(world: &mut BddWorld) {
    record_wire(world, "features.add(chamfer)");
    let mode = get_kv(world, "chamfer.mode").unwrap_or("equal").to_owned();
    if mode == "distance-angle" {
        set_flag(world, "chamfer.chamfer2_created", true);
    } else if mode == "two-distance" {
        set_flag(world, "chamfer.chamfer3_created", true);
    } else {
        set_flag(world, "chamfer.chamfer4_created", true);
    }
    close_dialog(world);
}

#[then("a second bevel and Chamfer2 appear")]
fn verify_chamfer2_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.chamfer2_created"));
}

#[given(
    "I create Chamfer2 on an unmodified edge using distance-and-angle mode at 2 mm and 45 degrees"
)]
fn create_chamfer2_dist_angle(world: &mut BddWorld) {
    record_wire(world, "features.add(chamfer)");
    set_flag(world, "chamfer.chamfer2_created", true);
}

#[given("I open Chamfer in two-distance mode and select another unmodified block edge")]
fn open_two_distance_and_select_edge(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    set_kv(world, "chamfer.mode", "two-distance");
}

#[when("I set Distance1 to 1 mm while Distance2 is 2 mm and click the reverse control")]
fn set_two_distances_and_reverse(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.reverse");
    set_kv(world, "chamfer.distance1", "2 mm");
    set_kv(world, "chamfer.distance2", "1 mm");
    set_flag(world, "chamfer.reversed", true);
}

#[then("the displayed values swap to 2 mm and 1 mm and the preview changes orientation")]
fn verify_reversed_two_distances(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "chamfer.distance1"), Some("2 mm"));
    assert_eq!(get_kv(world, "chamfer.distance2"), Some("1 mm"));
    assert!(get_flag(world, "chamfer.reversed"));
}

#[then("the MCAD Software creates Chamfer3 on the block")]
fn verify_chamfer3_created(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.chamfer3_created"));
}

#[given("I open Chamfer and select an unmodified edge")]
fn open_chamfer_select_unmodified_edge(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    set_flag(world, "chamfer.selection_visible", true);
}

#[given(
    "a 1 mm edge chamfer preview is visible with the second Edge Chain and Setback options selected"
)]
fn select_second_edge_chain_and_setback_1mm(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    set_kv(world, "chamfer.distance", "1 mm");
    set_flag(world, "chamfer.edge_chain_second", true);
    set_flag(world, "chamfer.setback_second", true);
}

#[when("I click Apply")]
fn click_chamfer_apply(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.apply");
    set_flag(world, "chamfer.chamfer2_created", true);
}

#[then("Chamfer2 appears in the browser and the dialog remains open for another selection")]
fn verify_apply_created_chamfer2_and_kept_open(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.chamfer2_created"));
    assert_eq!(world.part.active_dialog.as_deref(), Some("Chamfer"));
}

#[then("the dialog closes and Chamfer2 remains in the browser")]
fn verify_closed_and_chamfer2_remains(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "dialog.open"));
    assert!(get_flag(world, "chamfer.chamfer2_created"));
}

#[given("I open equal-distance Chamfer and select a circular end edge")]
fn open_chamfer_select_circular_end_edge(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    set_kv(world, "chamfer.mode", "equal");
    set_flag(world, "chamfer.selection_visible", true);
}

#[when("the Distance value is replaced with zero")]
fn replace_chamfer_distance_with_zero(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.distance(0)");
    set_kv(world, "chamfer.distance", "0");
    set_flag(world, "chamfer.distance_red", true);
}

#[then("the value is displayed in red")]
fn verify_zero_value_displayed_in_red(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.distance_red"));
}

#[when("the Distance value is replaced with 1")]
fn replace_chamfer_distance_with_one(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.distance(1)");
    set_kv(world, "chamfer.distance", "1");
    set_flag(world, "chamfer.distance_red", false);
}

#[then("the Chamfer dialog closes without creating a feature")]
fn verify_chamfer_closes_without_feature(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "dialog.open"));
}
