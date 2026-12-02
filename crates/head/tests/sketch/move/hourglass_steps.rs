// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for hourglass two-source and invalid-input Move scenarios (move-30..move-32).
use super::{ApplicationWorld, diagnostics, move_helpers as h};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchMoveStage;
use oblikovati_model::sketch::{Sketch2D, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;

fn find_upper_and_lower_lines(sketch: &Sketch2D) -> (SketchEntityId, SketchEntityId) {
    let mut horizontal: Vec<(SketchEntityId, f64)> = sketch
        .lines()
        .iter()
        .filter_map(|line| {
            let [a, b] = h::line_endpoints(sketch, line.id);
            ((a[1] - b[1]).abs() < 1e-4).then_some((line.id, a[1]))
        })
        .collect();
    horizontal.sort_by(|a, b| a.1.total_cmp(&b.1));
    let lower = horizontal.first().expect("lower hourglass edge").0;
    let upper = horizontal.last().expect("upper independent line").0;
    (upper, lower)
}

fn line_mid_pixel(world: &mut ApplicationWorld, sketch: &Sketch2D, id: SketchEntityId) -> [i32; 2] {
    let [a, b] = h::line_endpoints(sketch, id);
    world.sketch_pixel_of([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
}

#[given("the user opens Move and disables Copy, Precise Input and Optimize for Single Selection")]
fn open_move_multi(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::ensure_move_options(world, false, false, false);
}

#[given("Copy and Precise Input are off and optimization is off")]
fn verify_multi_off(world: &mut ApplicationWorld) {
    let st = world.state().sketch_move.expect("Move");
    assert!(!st.copy && !st.optimize_single);
    assert!(diagnostics::window_geometry("Precise Input").is_none());
}

#[when("the upper line and lower hourglass edge are selected by separate ordinary clicks")]
fn select_two_hourglass_sources(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (upper, lower) = find_upper_and_lower_lines(&sketch);
    let upper_px = line_mid_pixel(world, &sketch, upper);
    let lower_px = line_mid_pixel(world, &sketch, lower);
    world.sketch_click(upper_px);
    world.sketch_click(lower_px);
    world.pump(Vec::new());
}

#[then("both are highlighted and selects remains active")]
fn both_selected_and_active(world: &mut ApplicationWorld) {
    let st = world.state().sketch_move.expect("Move");
    assert_eq!(st.stage, GuiSketchMoveStage::Geometry);
    assert_eq!(st.selection_count, 2);
}

#[when("Base Point and the canvas base and endpoint are supplied")]
fn supply_multi_base_and_end(world: &mut ApplicationWorld) {
    h::click_move_base_button(world);
    let base_px = world.sketch_pixel_of([0.0, 0.0]);
    let end_px = world.sketch_pixel_of([0.0, 1.0]);
    world.sketch_click(base_px);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Target
    );
    world.hover(end_px);
    world.sketch_click(end_px);
    world.pump(Vec::new());
}

#[then("both selected lines move up while connected hourglass diagonals deform")]
#[then("the displaced pair and deformed hourglass return")]
fn assert_hourglass_moved(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (upper, lower) = find_upper_and_lower_lines(&sketch);
    h::MOVE_MEM.with(|m| {
        let mem = m.borrow();
        for id in [upper, lower] {
            let before = mem
                .lines_before
                .iter()
                .find(|(lid, _)| *lid == id)
                .expect("baseline line")
                .1;
            let after = h::line_endpoints(&sketch, id);
            assert!(
                after[0][1] - before[0][1] > 0.5,
                "expected line {id:?} moved upward: before={before:?} after={after:?}"
            );
        }
    });
}

#[given(
    "the user opens Move with Copy, Precise Input and optimization off, selects the upper line and lower hourglass edge, moves them together upward, and clicks Done in this session"
)]
fn given_move_31_done(world: &mut ApplicationWorld) {
    open_move_multi(world);
    select_two_hourglass_sources(world);
    supply_multi_base_and_end(world);
    assert_hourglass_moved(world);
    h::click_move_done(world);
}

#[given("the two-source Move has been accepted and Done clicked")]
fn verify_move_31_closed(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_move.is_none());
}

#[when("Undo is pressed once")]
fn press_undo(world: &mut ApplicationWorld) {
    world.undo();
}

#[then("both selected lines and the hourglass return to their original positions")]
#[then("the original fixture is restored")]
fn assert_hourglass_restored(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    h::MOVE_MEM.with(|m| {
        let mem = m.borrow();
        for (id, before) in &mem.lines_before {
            let after = h::line_endpoints(&sketch, *id);
            for i in 0..2 {
                assert!(
                    (after[i][0] - before[i][0]).abs() < 1e-6
                        && (after[i][1] - before[i][1]).abs() < 1e-6,
                    "expected line {id:?} restored: before={before:?} after={after:?}"
                );
            }
        }
    });
}

// ── move-32: invalid text rejection and signed numeric recovery ─────────────

#[given(
    "the user opens Move, enables Precise Input, selects the upper line, chooses its base point and selects X and Y endpoint entry"
)]
fn setup_move_32(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::ensure_move_options(world, false, true, true);
    let sketch = h::current_sketch(world);
    let (upper, _) = find_upper_and_lower_lines(&sketch);
    let upper_px = line_mid_pixel(world, &sketch, upper);
    world.sketch_click(upper_px);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Base
    );
    if world.window_text("Precise Input").contains("Abs") {
        let btn = world.run_in_window("Precise Input", "Abs").center();
        world.click(diagnostics::pointer_pixels(btn));
        world.click_text("Relative");
    }
    let mode = world.run_in_window("Precise Input", "Mode").center();
    world.click(diagnostics::pointer_pixels(mode));
    world.click_text("X and Y coordinate");
    world.sketch_click(upper_px);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Target
    );
}

#[given("the upper line is selected with precise X and Y endpoint entry active")]
fn verify_move_32_active(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Target
    );
    assert!(diagnostics::window_geometry("Precise Input").is_some());
}

#[when("q is typed into X and Return is pressed")]
fn type_invalid_q(world: &mut ApplicationWorld) {
    world.click_precise_field("X");
    world.key(ViewportPhysicalKey::A, true);
    world.type_text("q");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

#[then("the red invalid input remains at endpoint selection without an accepted placement")]
fn assert_invalid_rejected(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Target
    );
    assert!(world.window_text("Precise Input").contains('q'));
    assert_hourglass_restored(world);
}

#[when("separate keys replace X with -5 and Y with 0")]
fn replace_with_signed_numeric(world: &mut ApplicationWorld) {
    world.click_precise_field("X");
    world.key(ViewportPhysicalKey::A, true);
    world.type_text("-5");
    world.key(ViewportPhysicalKey::Tab, false);
    world.type_text("0");
}

#[then("Move returns to geometry selection with the displaced line")]
fn assert_upper_line_displaced(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Geometry
    );
    let sketch = h::current_sketch(world);
    let (upper, _) = find_upper_and_lower_lines(&sketch);
    h::MOVE_MEM.with(|m| {
        let mem = m.borrow();
        let before = mem
            .lines_before
            .iter()
            .find(|(lid, _)| *lid == upper)
            .expect("baseline upper")
            .1;
        let after = h::line_endpoints(&sketch, upper);
        assert!(
            (after[0][0] - before[0][0] - (-0.5)).abs() < 1e-4,
            "expected -5 mm X displacement: before={before:?} after={after:?}"
        );
    });
}

#[then("the upper line returns to its original position")]
fn assert_upper_line_restored(world: &mut ApplicationWorld) {
    assert_hourglass_restored(world);
}
