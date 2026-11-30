// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Crease Edges scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformCreaseMode};

const CREASE_WINDOW: &str = "Crease";
const UNCREASE_WINDOW: &str = "Uncrease";
const CREASE_HIGHLIGHT: [f32; 4] = [0.18, 0.83, 0.75, 1.0];
const CREASED_RIDGE: [f32; 4] = [0.95, 0.62, 0.16, 1.0];

/// World-space midpoint of a midline horizontal edge on the default 75x50x25 mm (7.5x5.0x2.5 cm) Box.
/// At z = 1.25 cm, y = -2.5 cm, x = -1.875 cm: sits squarely on the front face's horizontal midline,
/// part of an 8-edge closed loop around the box.
const TARGET_EDGE_WORLD_CM: [f64; 3] = [-1.875, -2.5, 1.25];

fn count_exact_rgba(world: &mut ApplicationWorld, target: [f32; 4]) -> usize {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| {
            (tri.color[0] - target[0]).abs() < 0.04
                && (tri.color[1] - target[1]).abs() < 0.04
                && (tri.color[2] - target[2]).abs() < 0.04
        })
        .count()
}

fn ensure_crease_button_visible(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "CreaseEdges") {
        return;
    }
    if world.frame.runs.iter().any(|r| r.text == "Modify") {
        let panel = world.run("Modify").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

fn open_crease_edges_dialog(world: &mut ApplicationWorld) {
    ensure_crease_button_visible(world);
    let center = world.run("CreaseEdges").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(CREASE_WINDOW).is_some(),
        "expected Crease dialog to open, saw {}",
        world.text()
    );
}

fn open_uncrease_edges_from_menu(world: &mut ApplicationWorld) {
    ensure_crease_button_visible(world);
    let crease_run = world.run("CreaseEdges").clone();
    let trigger = world
        .frame
        .runs
        .iter()
        .filter(|r| r.text == "▼" && r.minimum[0] >= crease_run.minimum[0])
        .min_by(|a, b| {
            let da = (a.minimum[0] - crease_run.maximum[0]).abs()
                + (a.center()[1] - crease_run.center()[1]).abs();
            let db = (b.minimum[0] - crease_run.maximum[0]).abs()
                + (b.center()[1] - crease_run.center()[1]).abs();
            da.total_cmp(&db)
        })
        .unwrap_or_else(|| {
            panic!(
                "expected Crease Edges split dropdown trigger, saw {}",
                world.text()
            )
        })
        .center();
    world.click(super::super::diagnostics::pointer_pixels(trigger));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let uncrease = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| r.text == "UncreaseEdges")
        .unwrap_or_else(|| {
            panic!(
                "expected Uncrease Edges in Crease Edges menu, saw {}",
                world.text()
            )
        })
        .center();
    world.click(super::super::diagnostics::pointer_pixels(uncrease));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(UNCREASE_WINDOW).is_some(),
        "expected Uncrease dialog to open, saw {}",
        world.text()
    );
}

fn target_edge_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    crate::HeadWindow::model_pixel(&world.app().window.native, TARGET_EDGE_WORLD_CM)
        .unwrap_or_else(|e| panic!("model_pixel(target freeform edge): {e}"))
}

#[given("the user creates a default freeform Box and enters Freeform editing")]
fn given_creates_default_freeform_box(world: &mut ApplicationWorld) {
    super::solid_freeform_box::setup::open_box_command(world);
    super::solid_freeform_box::setup::expand_origin_and_click_xy_plane(world);
    super::solid_freeform_box::setup::click_viewport_center(world);
    super::solid_freeform_box::setup::assert_box_preview_ready(world);
    super::solid_freeform_box::setup::click_box_control(world, "OK");
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform editing after creating default Box"
    );
}

#[given("the user has creased and accepted an edge on the freeform form")]
fn given_creased_and_accepted_edge(world: &mut ApplicationWorld) {
    open_crease_edges_dialog(world);
    let pixel = target_edge_pixel(world);
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let crease = world
        .state()
        .freeform_crease
        .expect("expected freeform_crease state");
    assert!(
        crease.selected_edge_count >= 1,
        "expected selected freeform edge before accepting"
    );
    let ok = world.run_in_window(CREASE_WINDOW, "OK").center();
    world.click(super::super::diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(CREASE_WINDOW).is_none(),
        "expected Crease dialog to close after accepting"
    );
    let after = world
        .state()
        .freeform_crease
        .expect("expected freeform_crease state after accepting");
    assert!(
        after.creased_edge_count >= 1,
        "expected at least one accepted creased edge"
    );
}

#[when("the user chooses Crease Edges")]
#[when("the user opens Crease Edges")]
fn when_opens_crease_edges(world: &mut ApplicationWorld) {
    open_crease_edges_dialog(world);
}

#[then("the Crease dialog requests edges and OK is disabled")]
fn then_crease_dialog_requests_edges_and_ok_disabled(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(CREASE_WINDOW).is_some(),
        "expected Crease dialog open"
    );
    let text = super::super::world::squeezed(&world.window_text(CREASE_WINDOW));
    assert!(
        text.contains("Edges"),
        "expected Crease dialog to request edges, saw {text}"
    );
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before selecting an edge"
    );
}

#[when("the user selects a freeform edge")]
#[when("the user selects the eligible edge")]
fn when_selects_freeform_edge(world: &mut ApplicationWorld) {
    let pixel = target_edge_pixel(world);
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the edge is highlighted and OK is enabled")]
fn then_edge_highlighted_and_ok_enabled(world: &mut ApplicationWorld) {
    if super::assembly_constraint_dialog::handle_edge_highlighted_ok_enabled(world) {
        return;
    }
    let state = world
        .state()
        .freeform_crease
        .expect("expected freeform_crease state");
    assert_eq!(state.mode, Some(GuiFreeformCreaseMode::Crease));
    assert!(
        state.selected_edge_count >= 1,
        "expected at least one selected edge, saw {}",
        state.selected_edge_count
    );
    let highlight_tris = count_exact_rgba(world, CREASE_HIGHLIGHT);
    assert!(
        highlight_tris >= 2,
        "expected highlighted edge ribbon triangles in viewport, saw {highlight_tris}"
    );
    assert!(
        world.run_is_enabled("OK"),
        "expected OK enabled after selecting an edge"
    );
}

#[then("the dialog closes and the form remains in Freeform")]
fn then_dialog_closes_and_remains_in_freeform(world: &mut ApplicationWorld) {
    for title in [
        CREASE_WINDOW,
        UNCREASE_WINDOW,
        "Thicken",
        "Bridge",
        "Merge Edge",
        "Insert Edge",
        "Symmetry",
        "Flatten",
        "Subdivide",
        "Weld Vertices",
        "Align Form",
        "Freeform Mirror",
    ] {
        assert!(
            super::super::diagnostics::window_geometry(title).is_none(),
            "expected {title} dialog closed"
        );
    }
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected form to remain in Freeform editing"
    );
    world.expect_text("FinishFreeform");
    if let Some(state) = world.state().freeform_crease
        && state.creased_edge_count >= 1
    {
        assert!(
            count_exact_rgba(world, CREASED_RIDGE) >= 2,
            "expected accepted crease ridge visible in viewport"
        );
    }
}

#[when("the user opens the Crease Edges menu and chooses Uncrease Edges")]
fn when_opens_crease_menu_and_chooses_uncrease(world: &mut ApplicationWorld) {
    open_uncrease_edges_from_menu(world);
}

#[then("the Uncrease dialog requests Creased Edges")]
fn then_uncrease_dialog_requests_creased_edges(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(UNCREASE_WINDOW).is_some(),
        "expected Uncrease dialog open"
    );
    let text = super::super::world::squeezed(&world.window_text(UNCREASE_WINDOW));
    assert!(
        text.contains("CreasedEdges"),
        "expected Uncrease dialog to request Creased Edges, saw {text}"
    );
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before selecting a creased edge"
    );
}

#[when("double-clicks a freeform edge")]
fn when_double_clicks_freeform_edge(world: &mut ApplicationWorld) {
    let pixel = target_edge_pixel(world);
    world.double_click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a loop is highlighted and OK is enabled")]
fn then_loop_highlighted_and_ok_enabled(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .freeform_crease
        .expect("expected freeform_crease state");
    assert!(
        state.loop_selected && state.selected_edge_count > 1,
        "expected loop selection (> 1 edge), saw loop_selected={} count={}",
        state.loop_selected,
        state.selected_edge_count
    );
    let highlight_tris = count_exact_rgba(world, CREASE_HIGHLIGHT);
    assert!(
        highlight_tris >= state.selected_edge_count * 2,
        "expected loop highlight triangles >= {}, saw {highlight_tris}",
        state.selected_edge_count * 2
    );
    assert!(
        world.run_is_enabled("OK"),
        "expected OK enabled after loop selection"
    );
}

#[then("the dialog closes and the loop highlight disappears")]
fn then_dialog_closes_and_loop_highlight_disappears(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(CREASE_WINDOW).is_none(),
        "expected Crease dialog closed after Cancel"
    );
    let state = world
        .state()
        .freeform_crease
        .expect("expected freeform_crease state");
    assert_eq!(state.mode, None);
    assert_eq!(state.selected_edge_count, 0);
    assert!(!state.loop_selected);
    assert_eq!(
        count_exact_rgba(world, CREASE_HIGHLIGHT),
        0,
        "expected loop highlight triangles removed after Cancel"
    );
}
