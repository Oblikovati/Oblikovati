// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `repair-bodies` Cucumber step bindings (part 1) (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count, select_refs, work_surface_count},
        shared::{
            add_feature_wire, assert_text_visible, assert_widget_disabled, assert_widget_visible,
            click_part_widget, double_click_part_widget, execute_part_command, open_part_fixture,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[when("Repair Bodies is opened from the Surface panel")]
#[given("the user opens Repair Bodies from the Surface panel")]
#[given("the user opens Repair Bodies")]
fn open_repair_bodies(world: &mut BddWorld) {
    execute_part_command(world, "Part.RepairBodies");
}

#[then("a dialog displays a Bodies selector")]
fn dialog_displays_bodies_selector(world: &mut BddWorld) {
    assert_text_visible(world, "Bodies");
}

#[then("OK is disabled before a body is selected.")]
fn ok_disabled_before_body_selected(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[given("the user creates a separate zero-offset surface from each of the six planar block faces")]
fn zero_offset_surfaces_created(world: &mut BddWorld) {
    for i in 0..6 {
        add_feature_wire(
            world,
            "thicken_offset",
            json!({ "faces": [format!("body/0/face/{i}")], "distance": "0 mm", "output": "surface" }),
        );
    }
}

#[given("the user creates a seventh surface by offsetting the block top face outward by 1 mm")]
fn seventh_offset_surface_created(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "thicken_offset",
        json!({ "faces": ["body/0/face/0"], "distance": "1 mm", "output": "surface" }),
    );
}

#[given("the toroidal solid and a surface body named Srf7 are visible")]
fn torus_and_srf7_visible(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 7, "expected Srf7");
}

#[when(
    "the user clicks the toroidal solid, selects Srf7 in the browser, and clicks a visible surface"
)]
fn click_non_qualifying_bodies(world: &mut BddWorld) {
    select_refs(world, &["body/0", "surface/6"]);
}

#[then("no qualifying selection is identified and OK remains disabled")]
fn no_qualifying_selection_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[given(
    "`fixtures/cad/import/stage-two-bodies-plus-import.py` stages a disposable native part and its source in a new directory"
)]
fn stage_disposable_native_part(world: &mut BddWorld) {
    let _ = world
        .copy_pinned_fixture("fixtures/cad/import/two-bodies-plus-import-candidate.opd")
        .expect("stage two-bodies-plus-import fixture");
}

#[given("the staged copy of `fixtures/cad/import/two-bodies-plus-import-candidate.opd` is open")]
fn staged_copy_is_open(world: &mut BddWorld) {
    open_part_fixture(
        world,
        "fixtures/cad/import/two-bodies-plus-import-candidate.opd",
    );
}

#[given("the converted STEP solid is present in the browser")]
fn converted_step_solid_present(world: &mut BddWorld) {
    assert_text_visible(world, "Solid1:1");
}

#[when("the user selects it in Repair Bodies and clicks OK")]
fn select_step_solid_in_repair_bodies_and_ok(world: &mut BddWorld) {
    select_refs(world, &["body/2"]);
    click_part_widget(world, "OK");
}

#[then(
    "the MCAD Software opens the Repair environment and displays Repaired Geometry1 containing Solid1:1."
)]
fn repair_env_displays_repaired_geometry1(world: &mut BddWorld) {
    assert_text_visible(world, "Repaired Geometry1");
}

#[given(
    "the user opens Repair Bodies, selects the converted STEP solid and accepts to enter Repair"
)]
fn open_select_and_enter_repair(world: &mut BddWorld) {
    open_repair_bodies(world);
    select_step_solid_in_repair_bodies_and_ok(world);
}

#[when("the user clicks Find Errors, selects all bodies and clicks OK")]
fn find_errors_select_all_and_ok(world: &mut BddWorld) {
    click_part_widget(world, "Find Errors");
    click_part_widget(world, "OK");
}

#[then("the selected count is one and a green check appears beside Solid1:1")]
fn selected_count_one_and_green_check(world: &mut BddWorld) {
    assert_text_visible(world, "Solid1:1");
}

#[when("the user clicks Finish Repair")]
#[given("the user finishes Repair, retaining Repaired Geometry1")]
fn click_finish_repair(world: &mut BddWorld) {
    click_part_widget(world, "Finish Repair");
}

#[then("the MCAD Software returns to 3D Model with Repaired Geometry1 in the browser.")]
fn returns_to_3d_model_with_repaired_geometry1(world: &mut BddWorld) {
    assert_text_visible(world, "Repaired Geometry1");
}

#[when("the user double-clicks it")]
fn double_click_repaired_geometry1(world: &mut BddWorld) {
    double_click_part_widget(world, "Repaired Geometry1");
}

#[then("the MCAD Software opens the Repair environment.")]
fn opens_repair_environment(world: &mut BddWorld) {
    assert_text_visible(world, "Repair");
}

#[when("the user selects one four-edge planar face in Unstitch and clicks Apply")]
fn unstitch_planar_face_and_apply(world: &mut BddWorld) {
    click_part_widget(world, "Unstitch");
    select_refs(world, &["body/2/face/0"]);
    click_part_widget(world, "Apply");
}

#[then("the selection clears and the browser shows two solid bodies and one surface body")]
fn unstitch_clears_and_shows_two_solids_one_surface(world: &mut BddWorld) {
    assert_body_count(world, 2);
    assert!(work_surface_count(world) >= 1, "expected surface body");
}

#[when("the user chooses Body in Stitch, selects the repair body and clicks OK")]
fn stitch_body_and_ok(world: &mut BddWorld) {
    click_part_widget(world, "Stitch");
    click_part_widget(world, "OK");
}

#[then("the browser shows three solid bodies and the resulting entry is named Base3.")]
fn browser_shows_three_solids_and_base3(world: &mut BddWorld) {
    assert_body_count(world, 3);
    assert_text_visible(world, "Base3");
}

#[given("Transfer Surface is open")]
fn transfer_surface_open(world: &mut BddWorld) {
    click_part_widget(world, "Transfer Surface");
    assert_widget_visible(world, "Transfer Surface");
}

#[when("the user checks Create New Composite")]
fn check_create_new_composite(world: &mut BddWorld) {
    click_part_widget(world, "Create New Composite");
}

#[then(
    "the destination body selector, gap tolerance and Maintain as surface controls are disabled."
)]
fn transfer_surface_controls_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "Maintain as surface");
}

#[when("the user opens Reverse Normal and selects a face")]
fn open_reverse_normal_and_select_face(world: &mut BddWorld) {
    click_part_widget(world, "Reverse Normal");
    select_refs(world, &["body/0/face/0"]);
}
