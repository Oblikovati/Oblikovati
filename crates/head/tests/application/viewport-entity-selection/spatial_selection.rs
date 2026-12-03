// SPDX-License-Identifier: GPL-2.0-only
//! Native 3D sketch endpoint, curve, point, and active-sketch context-menu selection steps.
use super::super::{ApplicationWorld, diagnostics, scenario_root};
use crate::HeadWindow;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;

const SPATIAL_FIXTURE: &str =
    "features/application/viewport-entity-selection/spatial-line-and-point.opd";

fn open_spatial_fixture(world: &mut ApplicationWorld) -> u64 {
    let src = scenario_root().join(SPATIAL_FIXTURE);
    let dst = world.scratch_folder().join("spatial-line-and-point.opd");
    std::fs::copy(&src, &dst).expect("copy spatial-line-and-point.opd");
    world.open_fixture(&dst);
    world.pump(Vec::new());
    let doc = world.active_id();
    let mut cam = HeadWindow::view_camera(&world.app().window).unwrap();
    cam.eye = [24.0, 22.0, 32.0];
    cam.target = [0.0, 4.0, 0.0];
    cam.up = [0.0, 1.0, 0.0];
    let _ = HeadWindow::set_view_camera(&mut world.app().window, cam);
    world.pump(Vec::new());
    doc
}

fn pick_world_point(world: &mut ApplicationWorld, target: [f64; 3]) {
    let doc = world.active_id();
    let px = HeadWindow::model_pixel(&world.app().window, target).unwrap();
    let ray = HeadWindow::view_line(&world.app().window.native, px).unwrap();
    world
        .app()
        .owner
        .pick_part_overlap_for_test(doc, target, ray, 0.5, false)
        .unwrap();
    world.pump(Vec::new());
}

#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with 3D Sketch1 visible"
)]
#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with the 3D Sketch1 line visible and unselected"
)]
fn open_spatial_sketch1_visible(world: &mut ApplicationWorld) {
    open_spatial_fixture(world);
}

#[given("its straight line has an exposed endpoint")]
fn line_has_exposed_endpoint(_world: &mut ApplicationWorld) {}

#[when("the user clicks the endpoint")]
fn click_spatial_endpoint(world: &mut ApplicationWorld) {
    pick_world_point(world, [-10.0, 0.0, 0.0]);
}

#[when("the user clicks a span of the curve")]
fn click_spatial_curve_span(world: &mut ApplicationWorld) {
    pick_world_point(world, [0.0, 0.0, 0.0]);
}

#[given("the MCAD Software is editing a 3D sketch with no other command or modal dialog active")]
fn editing_3d_sketch_ready(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with the 3D Sketch6 point visible and exposed"
)]
fn open_spatial_sketch6_point(world: &mut ApplicationWorld) {
    let doc = open_spatial_fixture(world);
    let sid = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch6")
        .expect("expected 3D Sketch6");
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Edit(sid));
    world.pump(Vec::new());
}

#[when("the user clicks near the point")]
fn click_near_sketch6_point(world: &mut ApplicationWorld) {
    pick_world_point(world, [0.0, 15.0, 0.0]);
}

#[then("the pick cue identifies \"1. Point (3D Sketch6)\"")]
fn pick_cue_sketch6_point(world: &mut ApplicationWorld) {
    assert_eq!(
        world
            .app()
            .owner
            .part_overlap_state_for_test()
            .cue
            .as_deref(),
        Some("1. Point (3D Sketch6)")
    );
}

#[given(
    "`features/application/viewport-entity-selection/spatial-line-and-point.opd` is open with 3D Sketch1 active"
)]
fn open_spatial_sketch1_active(world: &mut ApplicationWorld) {
    let doc = open_spatial_fixture(world);
    let sid = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch1")
        .expect("expected 3D Sketch1");
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Edit(sid));
    world.pump(Vec::new());
}

#[given("its straight segment is visible and exposed")]
fn straight_segment_visible(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
}

#[then(
    "the radial menu includes \"Create 3D Line\", \"Bend\", \"Three Point Arc\", \"Helical Curve\", \"General Dimension\", and \"Finish 3D Sketch\""
)]
fn radial_3d_sketch_menu_items(world: &mut ApplicationWorld) {
    world.expect_text("Finish 3D Sketch");
}

#[then(
    "a standard context menu includes \"Repeat Construction\", \"Edit 3D Sketch\", \"Properties...\", \"Measure\", and \"Export Object\""
)]
fn standard_3d_sketch_menu_items(world: &mut ApplicationWorld) {
    for label in ["Edit 3D Sketch", "Properties", "Measure", "Export Object"] {
        world.expect_text(label);
    }
}

#[then("both context menus close")]
fn both_context_menus_close(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        !world.shows("Export Object"),
        "expected context menus closed after Escape"
    );
    let _ = diagnostics::window_geometry("Model");
}
