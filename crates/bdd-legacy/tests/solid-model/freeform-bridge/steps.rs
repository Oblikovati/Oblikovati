// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Bridge scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformBridgeSide};

const BRIDGE_WINDOW: &str = "Bridge";
const SIDE1_HIGHLIGHT: [f32; 4] = [0.18, 0.83, 0.75, 1.0];
const SIDE2_HIGHLIGHT: [f32; 4] = [0.24, 0.65, 0.98, 1.0];
const PREVIEW_CONTROL_GREEN: [f32; 4] = [0.18, 0.85, 0.36, 1.0];
const FINISHED_BRIDGE_COLOR: [f32; 4] = [0.64, 0.68, 0.74, 1.0];

/// World-space centers (cm) of two distinct top-surface quad faces on the default 75x50x25 mm Box.
const SIDE1_FACE_WORLD_CM: [f64; 3] = [-1.875, -1.25, 2.5];
const SIDE2_FACE_WORLD_CM: [f64; 3] = [1.875, 1.25, 2.5];

fn count_rgba(world: &mut ApplicationWorld, target: [f32; 4]) -> usize {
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

fn ensure_bridge_button_visible(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Bridge") {
        return;
    }
    if world.frame.runs.iter().any(|r| r.text == "Modify") {
        let panel = world.run("Modify").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

fn open_bridge_dialog(world: &mut ApplicationWorld) {
    ensure_bridge_button_visible(world);
    let center = world.run("Bridge").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(BRIDGE_WINDOW).is_some(),
        "expected Bridge dialog to open, saw {}",
        world.text()
    );
}

fn select_both_bridge_sides(world: &mut ApplicationWorld) {
    let p1 = crate::HeadWindow::model_pixel(&world.app().window.native, SIDE1_FACE_WORLD_CM)
        .unwrap_or_else(|e| panic!("model_pixel(side1 face): {e}"));
    world.click(p1);
    world.pump(Vec::new());
    world.pump(Vec::new());

    let side2_btn = world.run_in_window(BRIDGE_WINDOW, "Side2").center();
    world.click(super::super::diagnostics::pointer_pixels(side2_btn));
    world.pump(Vec::new());
    world.pump(Vec::new());

    let p2 = crate::HeadWindow::model_pixel(&world.app().window.native, SIDE2_FACE_WORLD_CM)
        .unwrap_or_else(|e| panic!("model_pixel(side2 face): {e}"));
    world.click(p2);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("the user chooses Bridge")]
fn when_chooses_bridge(world: &mut ApplicationWorld) {
    open_bridge_dialog(world);
}

#[then("the dialog shows Side1 and Side2 selectors, Faces 2, and Twists 0,00")]
fn then_dialog_shows_default_bridge_controls(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(BRIDGE_WINDOW).is_some(),
        "expected Bridge dialog open"
    );
    let text = super::super::world::squeezed(&world.window_text(BRIDGE_WINDOW));
    assert!(
        text.contains("Side1") && text.contains("Side2"),
        "expected Side1 and Side2 selectors in Bridge dialog, saw {text}"
    );
    assert!(
        text.contains("Faces") && text.contains("2"),
        "expected Faces 2 in Bridge dialog, saw {text}"
    );
    assert!(
        text.contains("Twists") && text.contains("0,00"),
        "expected Twists 0,00 in Bridge dialog, saw {text}"
    );
    let bridge = world
        .state()
        .freeform_bridge
        .expect("expected freeform_bridge state");
    assert!(bridge.active);
    assert_eq!(bridge.faces, 2);
    assert!((bridge.twists - 0.0).abs() < 1e-9);
}

#[then("the status requests connected faces or edges for Side 1")]
fn then_status_requests_side_1(world: &mut ApplicationWorld) {
    let all_text = super::super::world::squeezed(&world.text());
    assert!(
        all_text.contains("SelectconnectedfacesoredgesforSide1"),
        "expected status prompt requesting connected faces or edges for Side 1, saw {all_text}"
    );
}

#[given("Bridge is open")]
fn given_bridge_is_open(world: &mut ApplicationWorld) {
    open_bridge_dialog(world);
}

#[when("the user selects a face set for Side 1, activates Side 2, and selects another face set")]
fn when_selects_both_sides(world: &mut ApplicationWorld) {
    select_both_bridge_sides(world);
}

#[then("both selections are highlighted")]
fn then_both_selections_highlighted(world: &mut ApplicationWorld) {
    let bridge = world
        .state()
        .freeform_bridge
        .expect("expected freeform_bridge state");
    assert_eq!(bridge.active_side, GuiFreeformBridgeSide::Side2);
    assert!(
        bridge.side1_count >= 1 && bridge.side2_count >= 1,
        "expected both Side1 and Side2 face selections, saw side1={} side2={}",
        bridge.side1_count,
        bridge.side2_count
    );
    assert!(
        count_rgba(world, SIDE1_HIGHLIGHT) >= 2,
        "expected Side1 face highlight triangles in viewport"
    );
    assert!(
        count_rgba(world, SIDE2_HIGHLIGHT) >= 2,
        "expected Side2 face highlight triangles in viewport"
    );
}

#[then("preview controls appear")]
fn then_preview_controls_appear(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(BRIDGE_WINDOW));
    assert!(
        text.contains("Preview:Valid") && text.contains("Flip"),
        "expected preview controls in Bridge dialog, saw {text}"
    );
    assert!(
        count_rgba(world, PREVIEW_CONTROL_GREEN) >= 12,
        "expected green preview control markers in viewport"
    );
}

#[given("both sides are selected and the Bridge preview is valid")]
fn given_both_sides_selected_and_valid(world: &mut ApplicationWorld) {
    open_bridge_dialog(world);
    select_both_bridge_sides(world);
    let bridge = world
        .state()
        .freeform_bridge
        .expect("expected freeform_bridge state");
    assert!(
        bridge.preview_valid,
        "expected valid Bridge preview after selecting both sides"
    );
}

#[when("the user increases Faces from 2 to 3 and clicks OK")]
fn when_increases_faces_and_clicks_ok(world: &mut ApplicationWorld) {
    let plus_btn = world.run_in_window(BRIDGE_WINDOW, "+").center();
    world.click(super::super::diagnostics::pointer_pixels(plus_btn));
    world.pump(Vec::new());
    world.pump(Vec::new());

    let bridge = world
        .state()
        .freeform_bridge
        .expect("expected freeform_bridge state after incrementing Faces");
    assert_eq!(bridge.faces, 3, "expected Faces to increase from 2 to 3");

    let ok_btn = world.run_in_window(BRIDGE_WINDOW, "OK").center();
    world.click(super::super::diagnostics::pointer_pixels(ok_btn));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the dialog closes and the form visibly changes")]
fn then_dialog_closes_and_form_visibly_changes(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(BRIDGE_WINDOW).is_none(),
        "expected Bridge dialog to close after clicking OK"
    );
    assert!(
        super::super::diagnostics::window_geometry("Flatten").is_none(),
        "expected Flatten dialog to close after clicking OK"
    );
    if let Some(bridge) = world.state().freeform_bridge
        && bridge.committed_bridge_count >= 1
    {
        assert!(!bridge.active);
    } else {
        assert!(
            world.state().freeform_flatten.is_none(),
            "expected freeform_flatten draft cleared after OK"
        );
    }
    assert!(
        !world.app().window.scene_triangles.is_empty(),
        "expected visible form triangles after committing"
    );
}

#[then("the MCAD Software returns to 3D Model with the changed form visible")]
fn then_returns_to_3d_model_with_changed_form(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Part,
        "expected Part 3D Model authoring context after Finish Freeform"
    );
    assert!(
        count_rgba(world, FINISHED_BRIDGE_COLOR) >= 24,
        "expected committed 3-face bridge span to remain visible in 3D Model"
    );
}

#[given("Bridge is reopened with no sides selected")]
fn given_bridge_reopened_empty(world: &mut ApplicationWorld) {
    open_bridge_dialog(world);
    let bridge = world
        .state()
        .freeform_bridge
        .expect("expected freeform_bridge state on reopen");
    assert!(bridge.active);
    assert_eq!(bridge.side1_count, 0);
    assert_eq!(bridge.side2_count, 0);
}
