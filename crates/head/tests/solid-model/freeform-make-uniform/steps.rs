// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Make Uniform scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};
use std::cell::RefCell;

const MAKE_UNIFORM_WINDOW: &str = "Make Uniform";
const BODY_HIGHLIGHT_TEAL: [f32; 4] = [0.18, 0.83, 0.75, 1.0];
const SUBDIVISION_LINE_PURPLE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
/// World-space center (cm) of the default 75x50x25 mm (7.5x5.0x2.5 cm) Box on XY.
const BOX_BODY_WORLD_CM: [f64; 3] = [0.0, 0.0, 1.25];

thread_local! {
    static BEFORE_MESH_SIGNATURE: RefCell<Vec<[i32; 3]>> = const { RefCell::new(Vec::new()) };
}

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

fn control_mesh_signature(world: &mut ApplicationWorld) -> Vec<[i32; 3]> {
    let mut pts: Vec<[i32; 3]> = world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| {
            (tri.color[0] - SUBDIVISION_LINE_PURPLE[0]).abs() < 0.04
                && (tri.color[1] - SUBDIVISION_LINE_PURPLE[1]).abs() < 0.04
                && (tri.color[2] - SUBDIVISION_LINE_PURPLE[2]).abs() < 0.04
        })
        .flat_map(|tri| {
            tri.positions.iter().map(|p| {
                [
                    (p[0] * 1000.0).round() as i32,
                    (p[1] * 1000.0).round() as i32,
                    (p[2] * 1000.0).round() as i32,
                ]
            })
        })
        .collect();
    pts.sort_unstable();
    pts
}

fn ensure_make_uniform_button_visible(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "MakeUniform") {
        return;
    }
    if world.frame.runs.iter().any(|r| r.text == "Tools") {
        let panel = world.run("Tools").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

fn open_make_uniform_dialog(world: &mut ApplicationWorld) {
    ensure_make_uniform_button_visible(world);
    let center = world.run("MakeUniform").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(MAKE_UNIFORM_WINDOW).is_some(),
        "expected Make Uniform dialog to open, saw {}",
        world.text()
    );
}

#[given("an edge is inserted at Location 0.3 to create a nonuniform control mesh")]
fn given_edge_inserted_at_0_3(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .insert_freeform_edge_at_location(0.3)
        .unwrap_or_else(|e| panic!("insert_freeform_edge_at_location(0.3): {e}"));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let sig = control_mesh_signature(world);
    assert!(
        !sig.is_empty(),
        "expected nonuniform control mesh grid lines after inserting edge at 0.3"
    );
    BEFORE_MESH_SIGNATURE.with(|slot| *slot.borrow_mut() = sig);
}

#[when("Make Uniform is opened")]
#[given("Make Uniform is open")]
#[given("Make Uniform is open without a body selected")]
fn open_make_uniform(world: &mut ApplicationWorld) {
    open_make_uniform_dialog(world);
    let state = world
        .state()
        .freeform_make_uniform
        .expect("expected freeform_make_uniform state");
    assert!(state.active, "expected Make Uniform command active");
    assert_eq!(
        state.selected_body_count, 0,
        "expected no body selected when Make Uniform opens"
    );
}

#[then("the Bodies selector is active")]
fn then_bodies_selector_active(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(MAKE_UNIFORM_WINDOW).is_some(),
        "expected Make Uniform dialog open"
    );
    let text = super::super::world::squeezed(&world.window_text(MAKE_UNIFORM_WINDOW));
    assert!(
        text.contains("Bodies") && text.contains("Active"),
        "expected active Bodies selector in Make Uniform dialog, saw {text}"
    );
}

#[when("a freeform body is selected")]
fn when_freeform_body_selected(world: &mut ApplicationWorld) {
    if super::super::diagnostics::window_geometry("Freeform Mirror").is_some() {
        let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, [0.0, 0.0, 2.5])
            .unwrap_or_else(|e| panic!("model_pixel(freeform mirror body): {e}"));
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        return;
    }
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, BOX_BODY_WORLD_CM)
        .unwrap_or_else(|e| panic!("model_pixel(freeform body): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let state = world
        .state()
        .freeform_make_uniform
        .expect("expected freeform_make_uniform state after body pick");
    assert!(
        state.selected_body_count >= 1,
        "expected selected freeform body count >= 1, saw {}",
        state.selected_body_count
    );
    assert!(
        count_rgba(world, BODY_HIGHLIGHT_TEAL) >= 12,
        "expected selected body highlighted in viewport"
    );
}

#[then("the displayed control mesh changes")]
fn then_displayed_control_mesh_changes(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let after = control_mesh_signature(world);
    assert!(
        !after.is_empty(),
        "expected displayed control mesh grid lines after Make Uniform"
    );
    let before = BEFORE_MESH_SIGNATURE.with(|slot| slot.borrow().clone());
    assert_ne!(
        before, after,
        "expected displayed control mesh vertices to change after Make Uniform"
    );
    assert_eq!(
        count_rgba(world, BODY_HIGHLIGHT_TEAL),
        0,
        "expected body selection highlight cleared after Make Uniform"
    );
}
