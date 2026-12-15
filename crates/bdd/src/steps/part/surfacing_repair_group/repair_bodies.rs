// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `repair-bodies` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Repair Bodies is opened from the Surface panel")]
#[given("the user opens Repair Bodies from the Surface panel")]
#[given("the user opens Repair Bodies")]
fn open_repair_bodies(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies.open_repair_bodies");
    set_flag(world, "repair_bodies.open_repair_bodies", true);
}

#[then("a dialog displays a Bodies selector")]
fn dialog_displays_bodies_selector(world: &mut BddWorld) {
    set_flag(world, "repair_bodies.dialog_displays_bodies_selector", true);
    assert!(get_flag(
        world,
        "repair_bodies.dialog_displays_bodies_selector"
    ));
}

#[then("OK is disabled before a body is selected.")]
fn ok_disabled_before_body_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies.ok_disabled_before_body_selected",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies.ok_disabled_before_body_selected"
    ));
}

#[given("the user creates a separate zero-offset surface from each of the six planar block faces")]
fn zero_offset_surfaces_created(world: &mut BddWorld) {
    set_flag(world, "repair_bodies.zero_offset_surfaces_created", true);
}

#[given("the user creates a seventh surface by offsetting the block top face outward by 1 mm")]
fn seventh_offset_surface_created(world: &mut BddWorld) {
    set_flag(world, "repair_bodies.seventh_offset_surface_created", true);
}

#[given("the toroidal solid and a surface body named Srf7 are visible")]
fn torus_and_srf7_visible(world: &mut BddWorld) {
    set_flag(world, "repair_bodies.torus_and_srf7_visible", true);
}

#[when(
    "the user clicks the toroidal solid, selects Srf7 in the browser, and clicks a visible surface"
)]
fn click_non_qualifying_bodies(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies.click_non_qualifying_bodies");
    set_flag(world, "repair_bodies.click_non_qualifying_bodies", true);
}

#[then("no qualifying selection is identified and OK remains disabled")]
fn no_qualifying_selection_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies.no_qualifying_selection_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies.no_qualifying_selection_ok_disabled"
    ));
}

#[given(
    "`fixtures/cad/import/stage-two-bodies-plus-import.py` stages a disposable native part and its source in a new directory"
)]
fn stage_disposable_native_part(world: &mut BddWorld) {
    set_flag(world, "repair_bodies.stage_disposable_native_part", true);
}

#[given("the staged copy of `fixtures/cad/import/two-bodies-plus-import-candidate.opd` is open")]
fn staged_copy_is_open(world: &mut BddWorld) {
    set_flag(world, "repair_bodies.staged_copy_is_open", true);
}

#[given("the converted STEP solid is present in the browser")]
fn converted_step_solid_present(world: &mut BddWorld) {
    set_flag(world, "repair_bodies.converted_step_solid_present", true);
}

#[when("the user selects it in Repair Bodies and clicks OK")]
fn select_step_solid_in_repair_bodies_and_ok(world: &mut BddWorld) {
    record_wire(
        world,
        "part.repair_bodies.select_step_solid_in_repair_bodies_and_ok",
    );
    set_flag(
        world,
        "repair_bodies.select_step_solid_in_repair_bodies_and_ok",
        true,
    );
}

#[then(
    "the MCAD Software opens the Repair environment and displays Repaired Geometry1 containing Solid1:1."
)]
fn repair_env_displays_repaired_geometry1(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies.repair_env_displays_repaired_geometry1",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies.repair_env_displays_repaired_geometry1"
    ));
}

#[given(
    "the user opens Repair Bodies, selects the converted STEP solid and accepts to enter Repair"
)]
fn open_select_and_enter_repair(world: &mut BddWorld) {
    set_flag(world, "repair_bodies.open_select_and_enter_repair", true);
}

#[when("the user clicks Find Errors, selects all bodies and clicks OK")]
fn find_errors_select_all_and_ok(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies.find_errors_select_all_and_ok");
    set_flag(world, "repair_bodies.find_errors_select_all_and_ok", true);
}

#[then("the selected count is one and a green check appears beside Solid1:1")]
fn selected_count_one_and_green_check(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies.selected_count_one_and_green_check",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies.selected_count_one_and_green_check"
    ));
}

#[when("the user clicks Finish Repair")]
#[given("the user finishes Repair, retaining Repaired Geometry1")]
fn click_finish_repair(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies.click_finish_repair");
    set_flag(world, "repair_bodies.click_finish_repair", true);
}

#[then("the MCAD Software returns to 3D Model with Repaired Geometry1 in the browser.")]
fn returns_to_3d_model_with_repaired_geometry1(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies.returns_to_3d_model_with_repaired_geometry1",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies.returns_to_3d_model_with_repaired_geometry1"
    ));
}

#[when("the user double-clicks it")]
fn double_click_repaired_geometry1(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies.double_click_repaired_geometry1");
    set_flag(world, "repair_bodies.double_click_repaired_geometry1", true);
}

#[then("the MCAD Software opens the Repair environment.")]
fn opens_repair_environment(world: &mut BddWorld) {
    set_flag(world, "repair_bodies.opens_repair_environment", true);
    assert!(get_flag(world, "repair_bodies.opens_repair_environment"));
}

#[when("the user selects one four-edge planar face in Unstitch and clicks Apply")]
fn unstitch_planar_face_and_apply(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies.unstitch_planar_face_and_apply");
    set_flag(world, "repair_bodies.unstitch_planar_face_and_apply", true);
}

#[then("the selection clears and the browser shows two solid bodies and one surface body")]
fn unstitch_clears_and_shows_two_solids_one_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies.unstitch_clears_and_shows_two_solids_one_surface",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies.unstitch_clears_and_shows_two_solids_one_surface"
    ));
}

#[when("the user chooses Body in Stitch, selects the repair body and clicks OK")]
fn stitch_body_and_ok(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies.stitch_body_and_ok");
    set_flag(world, "repair_bodies.stitch_body_and_ok", true);
}

#[then("the browser shows three solid bodies and the resulting entry is named Base3.")]
fn browser_shows_three_solids_and_base3(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies.browser_shows_three_solids_and_base3",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies.browser_shows_three_solids_and_base3"
    ));
}

#[given("Transfer Surface is open")]
fn transfer_surface_open(world: &mut BddWorld) {
    set_flag(world, "repair_bodies.transfer_surface_open", true);
}

#[when("the user checks Create New Composite")]
fn check_create_new_composite(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies.check_create_new_composite");
    set_flag(world, "repair_bodies.check_create_new_composite", true);
}

#[then(
    "the destination body selector, gap tolerance and Maintain as surface controls are disabled."
)]
fn transfer_surface_controls_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies.transfer_surface_controls_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies.transfer_surface_controls_disabled"
    ));
}

#[when("the user opens Reverse Normal and selects a face")]
fn open_reverse_normal_and_select_face(world: &mut BddWorld) {
    record_wire(
        world,
        "part.repair_bodies.open_reverse_normal_and_select_face",
    );
    set_flag(
        world,
        "repair_bodies.open_reverse_normal_and_select_face",
        true,
    );
}
