// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Face scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};

const FACE_WINDOW: &str = "Face";

fn open_blank_metric_part_in_3d_model(world: &mut ApplicationWorld) {
    let source = super::super::scenario_root().join("fixtures/cad/blank-metric-part.opd");
    let path = world.scratch_folder().join("blank-metric-part.opd");
    std::fs::copy(&source, &path).unwrap_or_else(|e| panic!("copy {}: {e}", source.display()));
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

fn open_face_in_create_freeform(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Face") {
        let center = world.run("Face").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "CreateFreeform") {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("Face").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected Face or Create Freeform in ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(FACE_WINDOW).is_some(),
        "expected Face dialog to open, saw {}",
        world.text()
    );
}

fn click_face_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::world::squeezed(label);
    let center = world.run_in_window(FACE_WINDOW, &squeezed).center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd` in the 3D Model environment")]
fn given_opens_blank_metric_part_in_3d_model(world: &mut ApplicationWorld) {
    open_blank_metric_part_in_3d_model(world);
}

#[given("the user opens Face in Create Freeform")]
#[when("the user chooses Face in Create Freeform")]
fn open_face_command(world: &mut ApplicationWorld) {
    open_face_in_create_freeform(world);
}

#[given("the Face dialog is open without a visibly created face")]
fn given_face_dialog_open_without_result(world: &mut ApplicationWorld) {
    open_face_in_create_freeform(world);
    let browser = world.state().browser.expect("expected model browser");
    assert!(
        browser.bodies.is_empty(),
        "expected no visibly created face/body, saw {:?}",
        browser.bodies
    );
}

#[then("the Face dialog shows Simple mode and Four sides")]
fn then_face_dialog_initial_choices(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(FACE_WINDOW));
    assert!(
        text.contains("Mode:Simple"),
        "expected Simple mode in Face dialog, saw {text}"
    );
    assert!(
        text.contains("Sides:Four"),
        "expected Four sides in Face dialog, saw {text}"
    );
}

#[then("the status requests face corners on a plane or existing vertices")]
fn then_status_requests_face_corners(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.text());
    assert!(
        text.contains("Selectfacecornersonaplaneorexistingvertices"),
        "expected Simple mode corner prompt in status bar, saw {text}"
    );
}

#[when("the user selects Edge mode and Multiple sides")]
fn when_selects_edge_mode_and_multiple_sides(world: &mut ApplicationWorld) {
    click_face_control(world, "Edge");
    click_face_control(world, "Multiple");
}

#[then("the dialog displays Edge and Multiple")]
fn then_dialog_displays_edge_and_multiple(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(FACE_WINDOW));
    assert!(
        text.contains("Mode:Edge"),
        "expected Edge mode in Face dialog, saw {text}"
    );
    assert!(
        text.contains("Sides:Multiple"),
        "expected Multiple sides in Face dialog, saw {text}"
    );
}

#[then("the status requests an edge and the last face corners")]
fn then_status_requests_edge_and_last_corners(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.text());
    assert!(
        text.contains("Selectanedgeandthelastfacecorners"),
        "expected Edge mode prompt in status bar, saw {text}"
    );
}

#[then("the dialog closes and the MCAD Software displays Ready")]
fn then_dialog_closes_and_displays_ready(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(FACE_WINDOW).is_none(),
        "expected Face dialog to close after clicking Done"
    );
    world.expect_text("Ready");
}
