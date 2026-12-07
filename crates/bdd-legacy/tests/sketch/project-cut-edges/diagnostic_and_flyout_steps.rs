// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 02, 03, and 09: no-output diagnostic, expandable details, cancel, and flyout Escape.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchProjectGeometryAction;

#[given(
    "a copy of `fixtures/cad/project-cut-edges/outside-plane.opd` is open with Sketch4 being edited"
)]
fn open_outside_plane_sketch4(world: &mut ApplicationWorld) {
    h::open_fixture_and_edit_sketch(
        world,
        "fixtures/cad/project-cut-edges/outside-plane.opd",
        "Sketch4",
    );
}

#[given("Work Plane1 is offset 50 mm from XZ Plane")]
fn work_plane1_offset_50mm(world: &mut ApplicationWorld) {
    let plane = h::sketch_plane(world, "Sketch4");
    let origin = plane.recipe().origin;
    let dist_from_xz_cm = origin[1].abs();
    assert!(
        (dist_from_xz_cm - 5.0).abs() < 1e-2,
        "expected Sketch4 plane 50 mm (5.0 cm) from XZ, got origin {origin:?}"
    );
}

#[given("active Sketch4 uses that plane with Solid1 visible")]
fn active_sketch4_with_solid1_visible(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_some());
    assert!(h::solid1_visible(world), "expected Solid1 visible");
}

#[given("Sketch4 is Ready")]
fn sketch4_is_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[when("the user open the projection flyout")]
fn open_projection_flyout(world: &mut ApplicationWorld) {
    h::send_project_action(world, GuiSketchProjectGeometryAction::OpenProjectionFlyout);
    assert!(
        world.state().sketch_projection_flyout_open,
        "expected projection flyout to open"
    );
}

#[when("the user press Escape before selecting Project Cut Edges")]
fn press_escape_on_flyout(world: &mut ApplicationWorld) {
    h::press_escape(world);
    world.pump(Vec::new());
}

#[then("the flyout closes without committing a projection")]
fn flyout_closed_without_projection(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        !state.sketch_projection_flyout_open,
        "expected projection flyout to close on Escape"
    );
    assert!(
        state.sketch_cut_edges_diagnostic.is_none(),
        "expected no diagnostic when cancelling before invocation"
    );
    let geo = h::sketch_geometry(world, "Sketch4");
    assert!(
        geo.lines().is_empty() && geo.circles().is_empty() && geo.arcs().is_empty(),
        "expected no projected curves committed"
    );
}

#[then("a Failed to project cut edges diagnostic opens")]
fn failed_diagnostic_opens(world: &mut ApplicationWorld) {
    let diag = world
        .state()
        .sketch_cut_edges_diagnostic
        .clone()
        .expect("expected Failed to project cut edges diagnostic to open");
    assert!(
        diag.title.contains("Failed to project cut edges"),
        "unexpected diagnostic title: {:?}",
        diag.title
    );
}

#[when("the user expand its details")]
fn expand_diagnostic_details(world: &mut ApplicationWorld) {
    h::send_project_action(
        world,
        GuiSketchProjectGeometryAction::ToggleCutEdgesDiagnosticDetails,
    );
}

#[then("it says Project Cut Edges did not produce any output geometry")]
fn diagnostic_says_no_output(world: &mut ApplicationWorld) {
    let diag = world
        .state()
        .sketch_cut_edges_diagnostic
        .clone()
        .expect("expected diagnostic open");
    assert!(diag.expanded, "expected diagnostic details to be expanded");
    assert!(
        diag.detail
            .contains("Project Cut Edges did not produce any output geometry"),
        "unexpected detail: {:?}",
        diag.detail
    );
}

#[then("it identifies problems while building Sketch4")]
fn diagnostic_identifies_sketch4(world: &mut ApplicationWorld) {
    let diag = world
        .state()
        .sketch_cut_edges_diagnostic
        .clone()
        .expect("expected diagnostic open");
    let combined = format!("{} {}", diag.summary, diag.detail);
    assert!(
        combined
            .to_lowercase()
            .contains("problems while building sketch4"),
        "expected diagnostic to identify problems while building Sketch4, got: {combined:?}"
    );
}

#[given("the user invokes Project Cut Edges and expands its no-output diagnostic")]
fn invoke_and_expand_diagnostic(world: &mut ApplicationWorld) {
    h::invoke_project_cut_edges(world);
    h::send_project_action(
        world,
        GuiSketchProjectGeometryAction::ToggleCutEdgesDiagnosticDetails,
    );
}

#[given("the expanded no-output diagnostic is open")]
fn expanded_diagnostic_is_open(world: &mut ApplicationWorld) {
    let diag = world
        .state()
        .sketch_cut_edges_diagnostic
        .clone()
        .expect("expected expanded diagnostic open");
    assert!(diag.expanded, "expected diagnostic expanded");
}

#[then("the diagnostic closes and Sketch4 returns Ready")]
fn diagnostic_closes_and_ready(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_cut_edges_diagnostic.is_none(),
        "expected diagnostic to close after Cancel"
    );
    world.expect_ready();
}
