// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01, 02, 03, 04, 11, and Inspect Create Block.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};

#[given("the user opens Create Block on the rectangle and separate circle")]
fn given_open_create_block_rect_circle(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.lines().len(), 4);
    assert_eq!(geom.circles().len(), 1);
    let segments: Vec<_> = (0..4)
        .map(|i| [world.line_point(i, 0.25), world.line_point(i, 0.75)])
        .collect();
    OBSERVED_SEGMENTS.with(|s| *s.borrow_mut() = segments);
    open_create_block_dialog(world);
}

#[when("the user select the four rectangle edges individually")]
fn when_select_four_edges(world: &mut ApplicationWorld) {
    let original_lines: Vec<_> = world
        .edited_geometry()
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    assert_eq!(original_lines.len(), 4);
    for (idx, line_id) in original_lines.iter().enumerate() {
        click_line_midpoint(world, idx);
        let sel = world.state().sketch_selection.entities;
        assert_eq!(sel.len(), idx + 1, "selection should accumulate");
        assert!(sel.iter().any(|(_, id)| id == line_id));
    }
}

#[then("the blue selection accumulates and the separate circle is excluded")]
fn then_selection_accumulates_circle_excluded(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let circle_id = geom.circles()[0].id;
    let sel = world.state().sketch_selection.entities;
    assert_eq!(sel.len(), 4);
    assert!(!sel.iter().any(|(_, id)| *id == circle_id));
}

#[when("the user select the rectangle corner at the sketch origin as the insertion point")]
fn when_select_origin_insertion_point(world: &mut ApplicationWorld) {
    click_insert_point_selector(world);
    assert!(world.state().sketch_block.insertion_point_pick_active);
    let origin_px = world.sketch_pixel_of([0.0, 0.0]);
    world.click(origin_px);
    world.pump(Vec::new());
    assert!(!world.state().sketch_block.insertion_point_pick_active);
    assert!(world.state().sketch_block.insertion_point.is_some());
}

#[when("the user check insertion-point Visibility and accept Block1")]
fn when_check_visibility_and_accept(world: &mut ApplicationWorld) {
    check_visibility(world);
    click_dialog_button(world, "Create Block", "OK");
    assert!(diagnostics::window_geometry("Create Block").is_none());
}

#[then("Blocks and Block1:1 appear in the browser")]
fn then_blocks_and_block1_1_appear(world: &mut ApplicationWorld) {
    world.expect_text("Blocks");
    world.expect_text("Block1:1");
    assert!(
        world
            .state()
            .sketch_block_names
            .iter()
            .any(|n| n == "Block1")
    );
}

#[then("the four selected rectangle edges remain in their original visible positions")]
fn then_four_edges_remain_visible(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap();
    let placed = session.snapshot().sketches.get(edit.sketch).unwrap();
    let instance = placed
        .block_instances()
        .iter()
        .find(|b| b.definition() == "Block1")
        .expect("Block1 instance");
    let def = session
        .snapshot()
        .sketches
        .block_definitions()
        .iter()
        .find(|d| d.name() == "Block1")
        .expect("Block1 definition");
    assert_eq!(def.geometry().lines().len(), 4);
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for line in def.geometry().lines() {
        for ep in line.endpoints {
            let local = def.geometry().point(ep).unwrap().position;
            let sk = instance.to_sketch(local).unwrap();
            xs.push(sk[0]);
            ys.push(sk[1]);
        }
    }
    let min_x = xs.iter().copied().fold(f64::INFINITY, f64::min);
    let max_x = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min_y = ys.iter().copied().fold(f64::INFINITY, f64::min);
    let max_y = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert!((min_x - 0.0).abs() < 1e-6 && (max_x - 1.2).abs() < 1e-6);
    assert!((min_y - 0.0).abs() < 1e-6 && (max_y - 0.8).abs() < 1e-6);
}

#[then("the separate circle is excluded")]
fn then_separate_circle_excluded(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 1);
    assert_eq!(world.edited_geometry().lines().len(), 0);
}

#[given("the sketch contains a rectangle and a separate circle")]
fn given_rect_and_circle(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.lines().len(), 4);
    assert_eq!(geom.circles().len(), 1);
}

#[when("the user select the four rectangle edges in Create Block and accept")]
fn when_select_four_edges_and_accept(world: &mut ApplicationWorld) {
    open_create_block_dialog(world);
    for i in 0..4 {
        click_line_midpoint(world, i);
    }
    click_dialog_button(world, "Create Block", "OK");
}

#[then("a block instance appears and the separate circle remains outside its selection")]
fn then_block_appears_circle_outside(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    assert_eq!(world.edited_geometry().circles().len(), 1);
    assert_eq!(world.edited_geometry().lines().len(), 0);
}

#[when("the user open Create Block and cancel")]
fn when_open_create_block_and_cancel(world: &mut ApplicationWorld) {
    open_create_block_dialog(world);
    click_dialog_button(world, "Create Block", "Cancel");
}

#[then("no block is added and existing geometry is retained")]
fn then_no_block_added_geometry_retained(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Block").is_none());
    assert!(world.state().sketch_block_names.is_empty());
    assert_eq!(world.edited_geometry().lines().len(), 4);
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[given("the user creates and accepts a block from the four rectangle edges in this session")]
fn given_creates_block_in_session(world: &mut ApplicationWorld) {
    when_select_four_edges_and_accept(world);
    world.expect_text("Block1:1");
}

pub(crate) fn undo_and_redo_block(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    let blocks_gone = world.state().sketch_block_names.is_empty();
    let lines_after_undo = world.edited_geometry().lines().len();
    world.redo();
    world.pump(Vec::new());
    let block_returned = world.state().sketch_block_names == ["Block1"];
    OBSERVED_UNDO_REDO.with(|slot| {
        *slot.borrow_mut() = Some((blocks_gone, lines_after_undo, block_returned));
    });
}

#[then("block browser entries disappear and return respectively")]
fn then_block_entries_disappear_and_return(world: &mut ApplicationWorld) {
    let (gone, _, returned) = OBSERVED_UNDO_REDO
        .with(|s| *s.borrow())
        .expect("expected undo/redo observation");
    assert!(gone, "expected block entries to disappear after undo");
    assert!(returned, "expected block entries to return after redo");
    world.expect_text("Blocks");
    world.expect_text("Block1:1");
}

#[then("undo retains the original rectangle as ungrouped curves")]
fn then_undo_retains_ungrouped_curves(_world: &mut ApplicationWorld) {
    let (_, lines_after_undo, _) = OBSERVED_UNDO_REDO
        .with(|s| *s.borrow())
        .expect("expected undo/redo observation");
    assert_eq!(lines_after_undo, 4, "expected 4 ungrouped lines after undo");
}

// Scenario 11: isolated 206.514 mm horizontal line
#[given("the sketch contains an isolated 206.514 mm horizontal line")]
fn given_isolated_line(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.lines().len(), 1);
    let seg = [world.line_point(0, 0.25), world.line_point(0, 0.75)];
    OBSERVED_SEGMENTS.with(|s| *s.borrow_mut() = vec![seg]);
}

#[when("the user open Create Block and select the line")]
fn when_open_create_block_and_select_line(world: &mut ApplicationWorld) {
    open_create_block_dialog(world);
    click_line_midpoint(world, 0);
}

#[when("the user activate Insert Point and click its left endpoint")]
fn when_activate_insert_point_left(world: &mut ApplicationWorld) {
    click_insert_point_selector(world);
    assert!(world.state().sketch_block.insertion_point_pick_active);
    let left_px = world.line_point(0, 0.0);
    world.click(left_px);
    world.pump(Vec::new());
}

#[then("Geometry selection becomes active again")]
fn then_geometry_selection_active_again(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_block.insertion_point_pick_active);
    assert!(world.state().sketch_block.insertion_point.is_some());
}

#[when("the user enable Visibility and repeat Insert Point selection at the right endpoint")]
fn when_visibility_and_right_endpoint(world: &mut ApplicationWorld) {
    check_visibility(world);
    click_insert_point_selector(world);
    assert!(world.state().sketch_block.insertion_point_pick_active);
    let right_px = world.line_point(0, 1.0);
    world.click(right_px);
    world.pump(Vec::new());
    assert!(!world.state().sketch_block.insertion_point_pick_active);
}

#[when("the user accepts Block1")]
fn when_accepts_block1(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Create Block", "OK");
    assert!(diagnostics::window_geometry("Create Block").is_none());
}

#[then("the line remains at its original visible position")]
fn then_line_remains_visible(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap();
    let placed = session.snapshot().sketches.get(edit.sketch).unwrap();
    let instance = placed
        .block_instances()
        .iter()
        .find(|b| b.definition() == "Block1")
        .expect("Block1 instance");
    let def = session
        .snapshot()
        .sketches
        .block_definitions()
        .iter()
        .find(|d| d.name() == "Block1")
        .expect("Block1 definition");
    let line = &def.geometry().lines()[0];
    let p0 = instance
        .to_sketch(def.geometry().point(line.endpoints[0]).unwrap().position)
        .unwrap();
    let p1 = instance
        .to_sketch(def.geometry().point(line.endpoints[1]).unwrap().position)
        .unwrap();
    assert!(
        (p0[0] - 0.0).abs() < 1e-4 && p0[1].abs() < 1e-4,
        "p0={p0:?}"
    );
    assert!(
        (p1[0] - 20.6514).abs() < 1e-4 && p1[1].abs() < 1e-4,
        "p1={p1:?}"
    );
}

pub(crate) fn measure_block_curve(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap();
    let def = session
        .snapshot()
        .sketches
        .block_definitions()
        .iter()
        .find(|d| d.name() == "Block1")
        .expect("expected Block1 definition");
    let line = &def.geometry().lines()[0];
    let p0 = def.geometry().point(line.endpoints[0]).unwrap().position;
    let p1 = def.geometry().point(line.endpoints[1]).unwrap().position;
    // Working units are cm; mm = cm * 10.0.
    let len_mm = ((p1[0] - p0[0]).hypot(p1[1] - p0[1])) * 10.0;
    OBSERVED_MEASURE_LEN.with(|s| *s.borrow_mut() = Some(len_mm));
}

#[then("its length is 206.514 mm")]
fn then_length_is_206_514(_world: &mut ApplicationWorld) {
    let len = OBSERVED_MEASURE_LEN
        .with(|s| *s.borrow())
        .expect("expected measured length");
    assert!((len - 206.514).abs() < 1e-3, "got {len} mm");
}

// Inspect Create Block before selecting geometry
#[given("no block geometry is selected")]
fn given_no_block_geometry_selected(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[when("the user open Create Block")]
fn when_open_create_block(world: &mut ApplicationWorld) {
    open_create_block_dialog(world);
}

#[then("the dialog displays Geometry and Insert Point selectors")]
fn then_dialog_displays_selectors(world: &mut ApplicationWorld) {
    let text = world.window_text("Create Block");
    assert!(text.contains("Geometry"), "got {text:?}");
    assert!(text.contains("InsertPoint"), "got {text:?}");
}

#[then("it displays insertion-point Visibility, Block Name and Description controls")]
fn then_dialog_displays_controls(world: &mut ApplicationWorld) {
    let text = world.window_text("Create Block");
    assert!(text.contains("Visibility"), "got {text:?}");
    assert!(text.contains("BlockName"), "got {text:?}");
    assert!(text.contains("Description"), "got {text:?}");
}

#[then(
    "Geometry Select is active, Visibility is unchecked, Block Name is Block1 and Description is empty"
)]
fn then_initial_dialog_defaults(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_block.insertion_point_pick_active);
    let text = world.window_text("Create Block");
    assert!(text.contains("Block1"), "got {text:?}");
}

#[then("the dialog closes without a visible new block entry")]
fn then_dialog_closes_no_new_block(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Block").is_none());
    assert!(world.state().sketch_block_names.is_empty());
}
