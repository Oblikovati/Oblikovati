// SPDX-License-Identifier: GPL-2.0-only
//! Native scenario steps for Sketch preferences fixture setup and auto-scale inspection.
use super::super::ApplicationWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open and Sketch1 is being edited")]
fn open_empty_xy_sketch(world: &mut ApplicationWorld) {
    let source = super::super::scenario_root().join("fixtures/cad/planar-sketch-empty-xy.opd");
    let copy = world.scratch_folder().join("planar-sketch-empty-xy.opd");
    std::fs::copy(&source, &copy)
        .unwrap_or_else(|e| panic!("copy {} -> {}: {e}", source.display(), copy.display()));
    world.open_fixture(&copy);
    world.pump(Vec::new());
    let row = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.starts_with("[DOF"))
        .expect("expected the saved Sketch1 row")
        .center()
        .map(|v| v as i32);
    world.double_click(row);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(world.state().sketch_at_ready);
}

#[given(
    "the current application settings profile has Auto scale sketch geometries on initial dimension enabled"
)]
fn enable_auto_scale_in_profile(world: &mut ApplicationWorld) {
    let mut options = world
        .state()
        .sketch_options
        .expect("expected sketch options in GUI state");
    options.auto_scale_on_initial_dimension = true;
    world
        .app()
        .owner
        .change_sketch_options(options)
        .expect("expected auto-scale preference update to persist");
    world.pump(Vec::new());
    assert!(
        world
            .state()
            .sketch_options
            .as_ref()
            .is_some_and(|o| o.auto_scale_on_initial_dimension)
    );
}

#[given("the user opens Application Options to Sketch")]
fn given_open_application_options_to_sketch(world: &mut ApplicationWorld) {
    open_sketch_options(world);
}

#[when("the user opens Application Options and selects Sketch")]
fn when_open_application_options_and_select_sketch(world: &mut ApplicationWorld) {
    open_sketch_options(world);
    scroll_options_to_label(world, "Auto scale sketch geometries on initial dimension");
}

fn open_sketch_options(world: &mut ApplicationWorld) {
    world.open_application_options();
    world.run_in_window("Application Options", "Sketch");
}

fn scroll_options_to_label(world: &mut ApplicationWorld, label: &str) {
    use oblikovati_viewport::{ViewportEvent, ViewportInput};
    let Some((position, size)) = super::super::diagnostics::window_geometry("Application Options")
    else {
        panic!("expected Application Options window to be open");
    };
    let at = super::super::diagnostics::pointer_pixels([
        position[0] + size[0] * 0.5,
        position[1] + size[1] * 0.5,
    ]);
    for _ in 0..8 {
        if world.shows(label) {
            return;
        }
        world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
            position: at,
            modifiers: Default::default(),
        })]);
        world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
            position: at,
            notches: -2,
        })]);
        world.pump(Vec::new());
    }
}

#[then("Auto scale sketch geometries on initial dimension is checked in the 2D Sketch section")]
fn auto_scale_checked_in_2d_sketch_section(world: &mut ApplicationWorld) {
    world.run_in_window("Application Options", "2DSketch");
    assert!(world.checked("Auto scale sketch geometries on initial dimension"));
}

#[when("the user closes Application Options without changes")]
fn close_application_options_without_changes(world: &mut ApplicationWorld) {
    world.run_in_window("Application Options", "Close");
    world.click_text("Close");
    world.pump(Vec::new());
    assert!(super::super::diagnostics::window_geometry("Application Options").is_none());
}

#[then("the sketch workspace remains available")]
fn sketch_workspace_remains_available(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    assert!(world.state().active_sketch_plane.is_some());
    assert!(super::super::diagnostics::window_geometry("Application Options").is_none());
}
