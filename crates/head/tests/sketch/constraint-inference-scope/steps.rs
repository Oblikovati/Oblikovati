// SPDX-License-Identifier: GPL-2.0-only
//! Native entry, selection, cancel, and accepted-scope behavior for the current sketch.
use super::super::{ApplicationWorld, diagnostics, ribbon_panel_expansion};
use cucumber::{given, then, when};
use oblikovati_api::types::{
    INFERENCE_SCOPE_ALL_GEOMETRY, INFERENCE_SCOPE_CURRENT_COMMAND,
    INFERENCE_SCOPE_SELECTED_GEOMETRY,
};
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_viewport::ViewportNavigation;

const DIALOG: &str = "Constraint Inference Scope";
const EXPANSION: &str = "##ribbon-additional-Constrain";

fn scenario_root() -> std::path::PathBuf {
    std::env::var_os("OBK_BDD_ROOT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios"))
}

fn ensure_wide_window(world: &mut ApplicationWorld) {
    if !world.text().contains("CONSTRAIN") {
        world.app().window.native.view.resize([2400, 900]).unwrap();
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

fn fit_view(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.25 })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn open_fixture_edit_sketch1(world: &mut ApplicationWorld, relative: &str) {
    let path = scenario_root().join(relative);
    world.open_fixture(&path);
    world.previous_document = Some(world.active_id());
    for _ in 0..4 {
        if world.state().active_sketch.is_some() {
            break;
        }
        let target = diagnostics::pointer_pixels(world.run("Sketch1").center());
        world.right_click(target);
        world.pump(Vec::new());
        if world.text().contains("EditSketch") {
            let edit = diagnostics::pointer_pixels(world.run("Edit Sketch").center());
            world.click(edit);
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    assert!(
        world.state().active_sketch.is_some(),
        "expected Sketch1 to be active for {relative}"
    );
    ensure_wide_window(world);
    fit_view(world);
    world.expect_ready();
}

fn designated_lower_rectangle_left_edge(
    world: &mut ApplicationWorld,
) -> (SketchEntityId, [i32; 2]) {
    let geometry = world.edited_geometry();
    let mut best: Option<(SketchEntityId, f64, f64, [f64; 2])> = None;
    for line in geometry.lines() {
        let p0 = geometry.point(line.endpoints[0]).unwrap().position;
        let p1 = geometry.point(line.endpoints[1]).unwrap().position;
        let dx = (p1[0] - p0[0]).abs();
        let dy = (p1[1] - p0[1]).abs();
        if dx < 1e-3 && dy > 0.1 {
            let mid = [0.5 * (p0[0] + p1[0]), 0.5 * (p0[1] + p1[1])];
            let better = best.is_none_or(|(_, bx, by, _)| {
                mid[1] < by - 1e-3 || ((mid[1] - by).abs() <= 1e-3 && mid[0] < bx - 1e-3)
            });
            if better {
                best = Some((line.id, mid[0], mid[1], mid));
            }
        }
    }
    let (id, _, _, mid) = best.expect("expected a vertical left edge on the lower rectangle");
    let pixel = world.sketch_pixel_of(mid);
    (id, pixel)
}

fn move_dialog_away_from(world: &mut ApplicationWorld, target: [i32; 2]) {
    let Some((pos, size)) = diagnostics::window_geometry(DIALOG) else {
        return;
    };
    let tx = target[0] as f32;
    let ty = target[1] as f32;
    let overlaps = tx >= pos[0] - 24.0
        && tx <= pos[0] + size[0] + 24.0
        && ty >= pos[1] - 24.0
        && ty <= pos[1] + size[1] + 24.0;
    if overlaps {
        let dest = if tx < 1200.0 { [1800, 220] } else { [360, 220] };
        world.drag([(pos[0] + 80.0) as i32, (pos[1] + 10.0) as i32], dest);
        world.pump(Vec::new());
    }
}

fn click_dialog(world: &mut ApplicationWorld, label: &str) {
    let point = world.run_in_window(DIALOG, label).center();
    world.click(diagnostics::pointer_pixels(point));
    world.pump(Vec::new());
}

fn assert_ok_enabled(world: &mut ApplicationWorld, enabled: bool) {
    let alpha = world.run_in_window(DIALOG, "OK").alpha;
    if enabled {
        assert_eq!(alpha, u8::MAX, "expected OK button to be enabled");
    } else {
        assert!(alpha < u8::MAX, "expected OK button to be disabled");
    }
}

fn assert_left_edge_highlighted(world: &mut ApplicationWorld) {
    let (edge, _) = designated_lower_rectangle_left_edge(world);
    assert!(
        world
            .state()
            .sketch_selection
            .entities
            .iter()
            .any(|(_, id)| *id == edge),
        "expected left edge {edge:?} to be highlighted in sketch_selection"
    );
    assert_eq!(
        world.run_in_window(DIALOG, "Geometry:1selected").alpha,
        u8::MAX,
        "expected geometry selector to show 1 selected and be enabled"
    );
}

#[given("`fixtures/cad/constraint-inference-scope/scope-35.opd` is open with Sketch1 active")]
fn open_scope_35(world: &mut ApplicationWorld) {
    open_fixture_edit_sketch1(
        world,
        "fixtures/cad/constraint-inference-scope/scope-35.opd",
    );
    world.expect_dimensions_needed(35);
}

#[when("the user open Constrain and choose Constraint Inference Scope")]
fn open_scope(world: &mut ApplicationWorld) {
    ensure_wide_window(world);
    ribbon_panel_expansion::click_expansion_arrow(world, "Constrain");
    let point = world
        .run_in_window(EXPANSION, "ConstraintInferenceScope")
        .center();
    world.click(diagnostics::pointer_pixels(point));
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry(DIALOG).is_some());
}

#[given("the user opens Constraint Inference Scope with Geometry in current command selected")]
fn open_scope_with_current_selected(world: &mut ApplicationWorld) {
    open_scope(world);
    current_and_disabled(world);
}

#[then("Geometry in current command, All Geometry and Select are available")]
fn scope_choices(world: &mut ApplicationWorld) {
    for label in ["Geometryincurrentcommand", "AllGeometry", "Select"] {
        assert_eq!(world.run_in_window(DIALOG, label).alpha, u8::MAX);
    }
}

#[then("Geometry in current command is selected and the geometry selector is disabled")]
fn current_and_disabled(world: &mut ApplicationWorld) {
    assert!(world.radio_selected("Geometry in current command"));
    selector_disabled(world);
}

#[then("OK is disabled until an edge is selected")]
fn ok_disabled_until_edge_selected(world: &mut ApplicationWorld) {
    assert!(world.radio_selected("Select"));
    assert_eq!(
        world.run_in_window(DIALOG, "Geometry:0selected").alpha,
        u8::MAX
    );
    assert_ok_enabled(world, false);
}

#[when("the user choose Select without selecting geometry")]
fn choose_select_without_geometry(world: &mut ApplicationWorld) {
    click_dialog(world, "Select");
}

#[then("the geometry selector is enabled and OK is disabled")]
fn selector_enabled_ok_disabled(world: &mut ApplicationWorld) {
    ok_disabled_until_edge_selected(world);
}

#[when("the user select the left edge of the designated lower rectangle")]
fn select_lower_rectangle_left_edge(world: &mut ApplicationWorld) {
    let (_, pixel) = designated_lower_rectangle_left_edge(world);
    move_dialog_away_from(world, pixel);
    world.click(pixel);
    world.pump(Vec::new());
}

#[then("that edge is blue and OK becomes enabled")]
fn edge_blue_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_left_edge_highlighted(world);
    assert_ok_enabled(world, true);
}

#[then("that edge is highlighted and OK is enabled")]
fn edge_highlighted_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_left_edge_highlighted(world);
    assert_ok_enabled(world, true);
}

#[when("the user accept and reopen Constraint Inference Scope")]
fn accept_and_reopen(world: &mut ApplicationWorld) {
    click_dialog(world, "OK");
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry(DIALOG).is_none());
    open_scope(world);
}

#[then("Select and the highlighted left edge are retained with OK enabled")]
fn select_and_edge_retained(world: &mut ApplicationWorld) {
    assert!(world.radio_selected("Select"));
    let (edge, _) = designated_lower_rectangle_left_edge(world);
    assert_eq!(
        world.state().sketch_inference_scope.unwrap().scope,
        INFERENCE_SCOPE_SELECTED_GEOMETRY
    );
    assert_eq!(
        world.state().sketch_inference_scope.unwrap().entities,
        Some(vec![edge.0])
    );
    assert_left_edge_highlighted(world);
    assert_ok_enabled(world, true);
}

#[when("the user click the same edge again normally")]
fn click_same_edge_again(world: &mut ApplicationWorld) {
    let (_, pixel) = designated_lower_rectangle_left_edge(world);
    move_dialog_away_from(world, pixel);
    world.click(pixel);
    world.pump(Vec::new());
}

#[then("the edge remains blue and OK remains enabled")]
fn edge_remains_blue_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_left_edge_highlighted(world);
    assert_ok_enabled(world, true);
}

#[when("the user cancel and reopen")]
#[when("the user click Cancel and reopen Constraint Inference Scope")]
fn cancel_and_reopen(world: &mut ApplicationWorld) {
    click_dialog(world, "Cancel");
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry(DIALOG).is_none());
    open_scope(world);
}

#[then("Select and the highlighted left edge are still shown")]
fn select_and_edge_still_shown(world: &mut ApplicationWorld) {
    select_and_edge_retained(world);
}

#[when("the user choose Geometry in current command")]
fn choose_current_command(world: &mut ApplicationWorld) {
    click_dialog(world, "Geometryincurrentcommand");
}

#[then("the blue edge highlight clears and the geometry selector is disabled")]
fn highlight_clears_and_selector_disabled(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_selection.entities.is_empty(),
        "expected blue edge highlight to clear"
    );
    selector_disabled(world);
}

#[then("the dialog closes and Ready reports 35 dimensions needed")]
fn dialog_closes_and_ready_35(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(DIALOG).is_none());
    assert_eq!(
        world.state().sketch_inference_scope.unwrap().scope,
        INFERENCE_SCOPE_CURRENT_COMMAND
    );
    world.expect_ready();
    world.expect_dimensions_needed(35);
}

#[then("Geometry in current command is selected")]
fn current_command_selected(world: &mut ApplicationWorld) {
    assert!(world.radio_selected("Geometry in current command"));
    assert_eq!(
        world.state().sketch_inference_scope.unwrap().scope,
        INFERENCE_SCOPE_CURRENT_COMMAND
    );
}

#[when("the user choose All Geometry")]
fn choose_all(world: &mut ApplicationWorld) {
    click_dialog(world, "AllGeometry");
}

#[then("the geometry selector is disabled")]
fn selector_disabled(world: &mut ApplicationWorld) {
    assert_ne!(
        world.run_in_window(DIALOG, "Geometry:0selected").alpha,
        u8::MAX
    );
}

#[then("All Geometry remains selected")]
fn all_remains(world: &mut ApplicationWorld) {
    assert!(world.radio_selected("All Geometry"));
    assert_eq!(
        world.state().sketch_inference_scope.unwrap().scope,
        INFERENCE_SCOPE_ALL_GEOMETRY
    );
}

#[when("the user choose Geometry in current command and accept")]
fn restore_current(world: &mut ApplicationWorld) {
    click_dialog(world, "Geometryincurrentcommand");
    click_dialog(world, "OK");
    world.pump(Vec::new());
}

#[then("the original scope is restored in this session")]
fn scope_restored(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_inference_scope.unwrap().scope,
        INFERENCE_SCOPE_CURRENT_COMMAND
    );
    assert!(diagnostics::window_geometry(DIALOG).is_none());
}
