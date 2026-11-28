// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Surface Repair Bodies (repair-bodies-01..06, #3918).
mod setup;
mod tools_steps;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiRepairToolKind;
use oblikovati_model::feature::repair_bodies::RepairBodyStatus;
use setup::{
    REPAIR_BODIES_WINDOW, aim_camera_at, click_model_point, click_repair_ribbon_button,
    click_window_button, create_torus_and_seven_surfaces, open_disposable_fixture,
    open_repair_bodies_from_surface_panel, open_staged_two_bodies_part, pan_clear_of_panel,
    select_converted_step_and_accept_repair, stage_two_bodies_plus_import, window_button_enabled,
};

fn assert_repair_status(world: &mut ApplicationWorld, expected: RepairBodyStatus) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair environment active");
    assert_eq!(env.status, expected, "unexpected repair body status");
}

fn assert_active_repair_tool(world: &mut ApplicationWorld, expected: GuiRepairToolKind) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair environment active");
    assert_eq!(env.active_tool, expected, "unexpected active Repair tool");
}

#[given(expr = "a disposable copy of the native fixture {string} is open in 3D Model")]
fn disposable_fixture_open_in_3d_model(world: &mut ApplicationWorld, relative: String) {
    open_disposable_fixture(world, &relative);
}

#[when("Repair Bodies is opened from the Surface panel")]
#[given("the user opens Repair Bodies from the Surface panel")]
#[given("the user opens Repair Bodies")]
fn open_repair_bodies(world: &mut ApplicationWorld) {
    open_repair_bodies_from_surface_panel(world);
}

#[then("a dialog displays a Bodies selector")]
fn dialog_displays_bodies_selector(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(REPAIR_BODIES_WINDOW).is_some(),
        "expected Repair Bodies dialog open"
    );
    let text = super::super::world::squeezed(&world.window_text(REPAIR_BODIES_WINDOW));
    assert!(
        text.contains("Bodies"),
        "expected Bodies selector in Repair Bodies dialog, saw {text}"
    );
}

#[then("OK is disabled before a body is selected.")]
fn ok_disabled_before_body_selected(world: &mut ApplicationWorld) {
    assert!(
        !window_button_enabled(world, REPAIR_BODIES_WINDOW, "OK"),
        "expected OK disabled before a qualifying body is selected"
    );
}

#[given(
    "the user revolves Sketch9 through 360 degrees about its centerline to create a separate toroidal solid"
)]
fn revolve_sketch9_torus(world: &mut ApplicationWorld) {
    create_torus_and_seven_surfaces(world);
}

#[given("the user creates a separate zero-offset surface from each of the six planar block faces")]
fn zero_offset_surfaces_created(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(browser.surface_bodies.len() >= 6);
}

#[given("the user creates a seventh surface by offsetting the block top face outward by 1 mm")]
fn seventh_offset_surface_created(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(browser.surface_bodies.len(), 7);
}

#[given("the toroidal solid and a surface body named Srf7 are visible")]
fn torus_and_srf7_visible(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.surface_bodies.iter().any(|b| b.name == "Srf7"),
        "expected Srf7 in surface bodies, saw {:?}",
        browser.surface_bodies
    );
    assert!(
        browser.features.iter().any(|f| f.name == "Revolution1"),
        "expected toroidal Revolution1 solid"
    );
}

#[when(
    "the user clicks the toroidal solid, selects Srf7 in the browser, and clicks a visible surface"
)]
fn click_non_qualifying_bodies(world: &mut ApplicationWorld) {
    // 1. Aim at the toroidal solid and click it at [90.0, 3.0, 1.0].
    aim_camera_at(
        world,
        [86.0, 2.0, 0.0],
        [86.0, 2.0, 20.0],
        [0.0, 1.0, 0.0],
        14.0,
    );
    let _ = click_model_point(world, [90.0, 3.0, 1.0]);
    // 2. Select Srf7 in the Model browser (expand Surface Bodies if needed).
    if world.frame.runs.iter().all(|run| run.text != "Srf7")
        && let Some(folder) = world
            .frame
            .runs
            .iter()
            .find(|run| run.text.starts_with("SurfaceBodies"))
            .map(|run| run.center())
    {
        world.click(super::super::diagnostics::pointer_pixels(folder));
        world.pump(Vec::new());
    }
    if let Some(srf7) = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == "Srf7")
        .map(|run| run.center())
    {
        world.click(super::super::diagnostics::pointer_pixels(srf7));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    // 3. Aim at Srf7 and click its visible top surface at [-2.0, -1.25, 2.1].
    aim_camera_at(
        world,
        [-4.5, -1.25, 2.1],
        [-4.5, -1.25, 20.0],
        [0.0, 1.0, 0.0],
        12.0,
    );
    let _ = click_model_point(world, [-2.0, -1.25, 2.1]);
}

#[then("no qualifying selection is identified and OK remains disabled")]
fn no_qualifying_selection_ok_disabled(world: &mut ApplicationWorld) {
    if let Some(pick) = world.state().repair_bodies_pick {
        assert!(
            pick.qualifying_body.is_none(),
            "expected no qualifying body selected, saw {:?}",
            pick.qualifying_body
        );
    }
    assert!(
        !window_button_enabled(world, REPAIR_BODIES_WINDOW, "OK"),
        "expected OK to remain disabled after non-qualifying picks"
    );
}

#[given(
    "`fixtures/cad/import/stage-two-bodies-plus-import.py` stages a disposable native part and its source in a new directory"
)]
fn stage_disposable_native_part(world: &mut ApplicationWorld) {
    stage_two_bodies_plus_import(world);
}

#[given("the staged copy of `fixtures/cad/import/two-bodies-plus-import-candidate.opd` is open")]
fn staged_copy_is_open(world: &mut ApplicationWorld) {
    open_staged_two_bodies_part(world);
}

#[given("the converted STEP solid is present in the browser")]
fn converted_step_solid_present(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Solid1:1"),
        "expected converted STEP solid Solid1:1 in browser, saw {:?}",
        browser.features
    );
}

#[when("the user selects it in Repair Bodies and clicks OK")]
fn select_step_solid_in_repair_bodies_and_ok(world: &mut ApplicationWorld) {
    select_converted_step_and_accept_repair(world);
}

#[then(
    "the MCAD Software opens the Repair environment and displays Repaired Geometry1 containing Solid1:1."
)]
fn repair_env_displays_repaired_geometry1(world: &mut ApplicationWorld) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair environment active");
    assert_eq!(env.feature_name, "Repaired Geometry1");
    assert_eq!(env.body_name, "Solid1:1");
    let model = super::super::world::squeezed(&world.window_text("Model"));
    assert!(
        model.contains("RepairedGeometry1") && model.contains("Solid1:1"),
        "expected Repaired Geometry1 containing Solid1:1 in browser, saw {model}"
    );
    world.expect_text("Finish Repair");
}

#[given(
    "the user opens Repair Bodies, selects the converted STEP solid and accepts to enter Repair"
)]
fn open_select_and_enter_repair(world: &mut ApplicationWorld) {
    select_converted_step_and_accept_repair(world);
}

#[when("the user clicks Find Errors, selects all bodies and clicks OK")]
fn find_errors_select_all_and_ok(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Find Errors");
    assert!(
        super::super::diagnostics::window_geometry("Find Errors").is_some(),
        "expected Find Errors dialog open"
    );
    click_window_button(world, "Find Errors", "Select All");
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair environment");
    assert_eq!(env.find_errors_selected_bodies, 1);
    click_window_button(world, "Find Errors", "OK");
    world.pump(Vec::new());
}

#[then("the selected count is one and a green check appears beside Solid1:1")]
fn selected_count_one_and_green_check(world: &mut ApplicationWorld) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair environment");
    assert_eq!(env.find_errors_selected_bodies, 1);
    assert_eq!(env.last_find_errors_issues, Some(0));
    assert_repair_status(world, RepairBodyStatus::Valid);
    let model = super::super::world::squeezed(&world.window_text("Model"));
    assert!(
        model.contains("Solid1:1[OK]"),
        "expected green check beside Solid1:1 in browser, saw {model}"
    );
}

#[when("the user clicks Finish Repair")]
#[given("the user finishes Repair, retaining Repaired Geometry1")]
fn click_finish_repair(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Finish Repair");
    world.pump(Vec::new());
}

#[then("the MCAD Software returns to 3D Model with Repaired Geometry1 in the browser.")]
fn returns_to_3d_model_with_repaired_geometry1(world: &mut ApplicationWorld) {
    assert!(
        world.state().repair_environment.is_none(),
        "expected Repair environment closed after Finish Repair"
    );
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser
            .features
            .iter()
            .any(|f| f.name == "Repaired Geometry1"),
        "expected Repaired Geometry1 retained in browser"
    );
}

#[when("the user double-clicks it")]
fn double_click_repaired_geometry1(world: &mut ApplicationWorld) {
    let row = world.run_in_window("Model", "RepairedGeometry1").center();
    let pixel = super::super::diagnostics::pointer_pixels(row);
    world.double_click(pixel);
    world.pump(Vec::new());
}

#[then("the MCAD Software opens the Repair environment.")]
fn opens_repair_environment(world: &mut ApplicationWorld) {
    assert!(
        world.state().repair_environment.is_some(),
        "expected Repair environment active after double-clicking Repaired Geometry1"
    );
    world.expect_text("Finish Repair");
}

#[when("the user selects one four-edge planar face in Unstitch and clicks Apply")]
fn unstitch_planar_face_and_apply(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Unstitch");
    pan_clear_of_panel(world);
    assert!(click_model_point(world, [-1.0, -1.0, 0.0]));
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    assert!(
        env.selected_face_index.is_some(),
        "expected planar face selected in Unstitch"
    );
    click_window_button(world, "Unstitch", "Apply");
    world.pump(Vec::new());
}

#[then("the selection clears and the browser shows two solid bodies and one surface body")]
fn unstitch_clears_and_shows_two_solids_one_surface(world: &mut ApplicationWorld) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    assert!(
        env.selected_face_index.is_none(),
        "expected Unstitch face selection to clear after Apply"
    );
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(browser.bodies.len(), 2, "expected 2 solid bodies");
    assert_eq!(browser.surface_bodies.len(), 1, "expected 1 surface body");
    click_window_button(world, "Unstitch", "Cancel");
}

#[when("the user chooses Body in Stitch, selects the repair body and clicks OK")]
fn stitch_body_and_ok(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Stitch");
    click_window_button(world, "Stitch", "Body");
    pan_clear_of_panel(world);
    assert!(click_model_point(world, [-1.0, -1.0, 0.0]));
    click_window_button(world, "Stitch", "OK");
    world.pump(Vec::new());
}

#[then("the browser shows three solid bodies and the resulting entry is named Base3.")]
fn browser_shows_three_solids_and_base3(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(
        browser.bodies.len(),
        3,
        "expected 3 solid bodies after Stitch"
    );
    assert_eq!(
        browser.surface_bodies.len(),
        0,
        "expected 0 surface bodies after Stitch"
    );
    assert!(
        browser.bodies.iter().any(|b| b.name == "Base3"),
        "expected resulting entry named Base3, saw {:?}",
        browser.bodies
    );
}
