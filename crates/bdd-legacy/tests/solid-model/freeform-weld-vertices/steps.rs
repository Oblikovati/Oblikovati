// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Weld Vertices scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformWeldMode};

const WELD_WINDOW: &str = "Weld Vertices";

/// Visible control-cage vertices on the default 75x50x25 mm (7.5x5.0x2.5 cm) 2x2x2 Box.
const CANDIDATE_VERTICES_WORLD_CM: [[f64; 3]; 6] = [
    [0.0, -2.5, 2.5],
    [0.0, 0.0, 2.5],
    [0.0, -2.5, 1.25],
    [0.0, -2.5, 0.0],
    [3.75, 0.0, 2.5],
    [-3.75, 0.0, 2.5],
];

fn ensure_weld_button_visible(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "WeldVertices") {
        return;
    }
    if world.frame.runs.iter().any(|r| r.text == "Modify") {
        let panel = world.run("Modify").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

fn open_weld_vertices_dialog(world: &mut ApplicationWorld) {
    ensure_weld_button_visible(world);
    let center = world.run("WeldVertices").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(WELD_WINDOW).is_some(),
        "expected Weld Vertices dialog to open, saw {}",
        world.text()
    );
}

fn click_weld_button(world: &mut ApplicationWorld, label: &str) {
    let center = world.run_in_window(WELD_WINDOW, label).center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn vertex_pixel(world: &mut ApplicationWorld, world_cm: [f64; 3]) -> [i32; 2] {
    crate::HeadWindow::model_pixel(&world.app().window.native, world_cm)
        .unwrap_or_else(|e| panic!("model_pixel(freeform vertex {world_cm:?}): {e}"))
}

#[when("the user chooses Weld Vertices")]
fn when_chooses_weld_vertices(world: &mut ApplicationWorld) {
    open_weld_vertices_dialog(world);
}

#[then("Vertex to Vertex mode is selected")]
fn then_vertex_to_vertex_selected(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(WELD_WINDOW).is_some(),
        "expected Weld Vertices dialog open"
    );
    let state = world
        .state()
        .freeform_weld
        .expect("expected freeform_weld state");
    assert_eq!(
        state.mode,
        Some(GuiFreeformWeldMode::VertexToVertex),
        "expected Vertex to Vertex mode selected"
    );
}

#[then("Tolerance shows 0,010 mm and is disabled")]
fn then_tolerance_shows_default_and_disabled(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(WELD_WINDOW));
    assert!(
        text.contains("Tolerance") && text.contains("0,010mm"),
        "expected Tolerance 0,010 mm in Weld Vertices dialog, saw {text}"
    );
    assert!(
        !world.run_is_enabled("0,010mm"),
        "expected Tolerance field disabled in Vertex to Vertex mode"
    );
}

#[given("Weld Vertices is open")]
fn given_weld_vertices_is_open(world: &mut ApplicationWorld) {
    if super::super::diagnostics::window_geometry(WELD_WINDOW).is_none() {
        open_weld_vertices_dialog(world);
    }
}

#[when("the user chooses Vertex to Midpoint")]
fn when_chooses_vertex_to_midpoint(world: &mut ApplicationWorld) {
    click_weld_button(world, "VertextoMidpoint");
}

#[then("Tolerance remains disabled")]
fn then_tolerance_remains_disabled(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .freeform_weld
        .expect("expected freeform_weld state");
    assert_eq!(
        state.mode,
        Some(GuiFreeformWeldMode::VertexToMidpoint),
        "expected Vertex to Midpoint mode selected"
    );
    assert!(
        !world.run_is_enabled("0,010mm"),
        "expected Tolerance field disabled in Vertex to Midpoint mode"
    );
}

#[when("the user chooses Weld to Tolerance")]
fn when_chooses_weld_to_tolerance(world: &mut ApplicationWorld) {
    click_weld_button(world, "WeldtoTolerance");
}

#[then("Tolerance becomes editable")]
fn then_tolerance_becomes_editable(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .freeform_weld
        .expect("expected freeform_weld state");
    assert_eq!(
        state.mode,
        Some(GuiFreeformWeldMode::WeldToTolerance),
        "expected Weld to Tolerance mode selected"
    );
    assert!(
        world.run_is_enabled("0,010mm"),
        "expected Tolerance field editable in Weld to Tolerance mode"
    );
}

#[given("Vertex to Midpoint mode is selected")]
fn given_vertex_to_midpoint_selected(world: &mut ApplicationWorld) {
    if super::super::diagnostics::window_geometry(WELD_WINDOW).is_none() {
        open_weld_vertices_dialog(world);
    }
    click_weld_button(world, "VertextoMidpoint");
    let state = world
        .state()
        .freeform_weld
        .expect("expected freeform_weld state");
    assert_eq!(state.mode, Some(GuiFreeformWeldMode::VertexToMidpoint));
}

#[when("the user selects two freeform vertices")]
fn when_selects_two_freeform_vertices(world: &mut ApplicationWorld) {
    world.last_capture = Some(capture_framebuffer(&mut world.app().window.native));
    for pt in CANDIDATE_VERTICES_WORLD_CM {
        let px = vertex_pixel(world, pt);
        world.click(px);
        world.pump(Vec::new());
        world.pump(Vec::new());
        if world
            .state()
            .freeform_weld
            .is_some_and(|w| w.selected_vertex_count >= 2)
        {
            break;
        }
    }

    let state = world
        .state()
        .freeform_weld
        .expect("expected freeform_weld state after selecting two vertices");
    assert!(
        state.selected_vertex_count >= 2,
        "expected at least 2 selected freeform vertices, saw {}",
        state.selected_vertex_count
    );
}

#[then("the displayed form grid changes")]
fn then_displayed_form_grid_changes(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected form to remain in Freeform editing"
    );
    let state = world
        .state()
        .freeform_weld
        .expect("expected freeform_weld state after accepting weld");
    assert!(
        state.welded_pair_count >= 1,
        "expected at least one accepted vertex weld"
    );
    assert!(
        !world.app().window.scene_triangles.is_empty(),
        "expected deformed freeform mesh triangles in viewport"
    );
}

#[given("Weld Vertices is reopened without selected vertices")]
fn given_weld_vertices_reopened_without_selection(world: &mut ApplicationWorld) {
    if super::super::diagnostics::window_geometry(WELD_WINDOW).is_some() {
        click_weld_button(world, "Cancel");
    }
    open_weld_vertices_dialog(world);
    let state = world
        .state()
        .freeform_weld
        .expect("expected freeform_weld state after reopening");
    assert_eq!(state.mode, Some(GuiFreeformWeldMode::VertexToVertex));
    assert_eq!(state.selected_vertex_count, 0);
}
