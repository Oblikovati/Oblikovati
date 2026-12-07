// SPDX-License-Identifier: GPL-2.0-only
//! Core `explode-block` BDD steps: acceptance, definition, undo/redo, and multi-instance scope.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_api::types::OVERRIDE_COLOR_SOURCE;
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_viewport::ViewportCapture;
use std::cell::RefCell;

thread_local! {
    static SELECTED_LEFT_EDGE: RefCell<Option<SketchEntityId>> = const { RefCell::new(None) };
    static PRE_SELECT_CAPTURE: RefCell<Option<ViewportCapture>> = const { RefCell::new(None) };
}

// Scenario 01: acceptance
#[given("Block1:1 contains the rectangle and inner circle")]
fn block1_1_contains_rect_and_circle(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    let inst = block_instance(world, "Block1:1");
    assert_eq!(inst.definition(), "Block1");
    let color = inst.color().expect("Block1:1 Cyan color");
    assert_eq!([color.r, color.g, color.b], [0, 255, 255]);
    let def = block_definition(world, "Block1");
    assert_eq!(def.geometry().lines().len(), 4);
    assert_eq!(def.geometry().circles().len(), 1);
}

#[when("the user choose Explode")]
fn choose_explode(world: &mut ApplicationWorld) {
    explode_browser_instance(world, "Block1:1");
}

#[then("the instance disappears immediately without another dialog")]
fn instance_disappears_without_dialog(world: &mut ApplicationWorld) {
    world.expect_no_text("Block1:1");
    assert!(
        world
            .state()
            .browser
            .as_ref()
            .expect("browser")
            .block_instances
            .is_empty(),
        "expected no remaining block instances"
    );
    world.expect_ready();
}

#[then("the rectangle is purple and the inner circle is Red in this fixture")]
fn rect_purple_and_circle_red(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4);
    assert_eq!(geometry.circles().len(), 1);
    for line in geometry.lines() {
        let fmt = geometry
            .entity_format(line.id)
            .expect("line format")
            .expect("purple override");
        assert_eq!(fmt.override_color.source, OVERRIDE_COLOR_SOURCE);
        assert_eq!(
            [
                fmt.override_color.r,
                fmt.override_color.g,
                fmt.override_color.b
            ],
            [128, 0, 128]
        );
    }
    let circle = geometry.circles()[0];
    let fmt = geometry
        .entity_format(circle.id)
        .expect("circle format")
        .expect("red override");
    assert_eq!(fmt.override_color.source, OVERRIDE_COLOR_SOURCE);
    assert_eq!(
        [
            fmt.override_color.r,
            fmt.override_color.g,
            fmt.override_color.b
        ],
        [255, 0, 0]
    );
    clear_canvas_selection(world);
    let [line_px, circle_px] = sample_rect_circle_pixels(world);
    expect_color(world, line_px, ColorKind::Purple);
    expect_color(world, circle_px, ColorKind::Red);
}

#[when("the user click the lower portion of the rectangle's left edge")]
fn click_lower_left_edge(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let left_edge = geometry
        .lines()
        .iter()
        .find(|line| {
            let [a, b] = line
                .endpoints
                .map(|id| geometry.point(id).expect("pt").position);
            (a[0] - b[0]).abs() < 1e-4 && a[0] < 1.0
        })
        .expect("left vertical rectangle edge");
    let [a, b] = left_edge
        .endpoints
        .map(|id| geometry.point(id).expect("pt").position);
    let y_min = a[1].min(b[1]);
    let y_max = a[1].max(b[1]);
    let target = [a[0], y_min + 0.25 * (y_max - y_min)];
    SELECTED_LEFT_EDGE.with(|slot| *slot.borrow_mut() = Some(left_edge.id));
    PRE_SELECT_CAPTURE.with(|slot| *slot.borrow_mut() = Some(capture_viewport(world)));
    let pixel = world.sketch_pixel_of(target);
    world.click(pixel);
    settle(world);
}

#[then("only that edge is highlighted among the rectangle edges and inner circle")]
fn only_left_edge_highlighted(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch");
    let expected = SELECTED_LEFT_EDGE
        .with(|slot| *slot.borrow())
        .expect("selected left edge");
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, expected)],
        "expected only the clicked left edge to be selected"
    );
    let before = PRE_SELECT_CAPTURE
        .with(|slot| slot.borrow_mut().take())
        .expect("pre-select capture");
    let after = capture_viewport(world);
    let geometry = world.edited_geometry();
    for line in geometry.lines() {
        if line.id == expected {
            continue;
        }
        let [a, b] = line
            .endpoints
            .map(|id| geometry.point(id).expect("pt").position);
        let mid = world.sketch_pixel_of([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
        assert!(
            !pixel_area_changed(&before, &after, mid),
            "expected non-clicked rectangle edge to stay unhighlighted"
        );
    }
    let circle = geometry.circles()[0];
    let center = geometry.point(circle.center).expect("center").position;
    let circle_px = world.sketch_pixel_of([center[0] + circle.radius, center[1]]);
    assert!(
        !pixel_area_changed(&before, &after, circle_px),
        "expected inner circle to stay unhighlighted"
    );
}

// Scenario 02: definition
#[given("Block1:1 references definition Block1")]
fn block1_1_references_block1(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    let inst = block_instance(world, "Block1:1");
    assert_eq!(inst.definition(), "Block1");
    let _ = block_definition(world, "Block1");
}

#[when("the user explode the instance")]
fn explode_instance(world: &mut ApplicationWorld) {
    explode_browser_instance(world, "Block1:1");
}

#[then("Block1:1 is absent from Sketch3")]
fn instance_absent(world: &mut ApplicationWorld) {
    world.expect_text("Sketch3");
    world.expect_no_text("Block1:1");
    assert_eq!(world.edited_geometry().lines().len(), 4);
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[then("definition Block1 remains in the document Blocks folder")]
fn definition_remains(world: &mut ApplicationWorld) {
    world.expect_text("Blocks");
    world.expect_text("Block1");
    assert_eq!(world.state().sketch_block_names, ["Block1"]);
}

// Scenario 03: undo redo
#[given("the user explodes Block1:1 and commits the result")]
fn explodes_and_commits(world: &mut ApplicationWorld) {
    explode_browser_instance(world, "Block1:1");
    world.record_initial_sketch();
}

#[when("the user undo and clear selection")]
fn undo_and_clear(world: &mut ApplicationWorld) {
    world.undo();
    clear_canvas_selection(world);
}

#[then("Block1:1 and the grouped Cyan appearance return")]
fn instance_returns(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    assert_eq!(
        world
            .state()
            .browser
            .as_ref()
            .expect("browser")
            .block_instances
            .len(),
        1
    );
    assert!(world.edited_geometry().lines().is_empty());
    let [line, circle] = sample_rect_circle_pixels(world);
    expect_color(world, line, ColorKind::Cyan);
    expect_color(world, circle, ColorKind::Cyan);
}

#[then("the instance disappears and the purple rectangle and Red inner circle return")]
fn members_return(world: &mut ApplicationWorld) {
    world.expect_no_text("Block1:1");
    assert_eq!(world.edited_geometry().lines().len(), 4);
    assert_eq!(world.edited_geometry().circles().len(), 1);
    clear_canvas_selection(world);
    let [line, circle] = sample_rect_circle_pixels(world);
    expect_color(world, line, ColorKind::Purple);
    expect_color(world, circle, ColorKind::Red);
}

// Scenario 04: scope
#[given(
    "Block1:1 and Block1:2 reference the same definition containing a rectangle and two circles"
)]
fn two_instances_same_def(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    world.expect_text("Block1:2");
    assert_eq!(block_instance(world, "Block1:1").definition(), "Block1");
    assert_eq!(block_instance(world, "Block1:2").definition(), "Block1");
    let def = block_definition(world, "Block1");
    assert_eq!(def.geometry().lines().len(), 4);
    assert_eq!(def.geometry().circles().len(), 2);
}

#[when("the user explode one instance")]
fn explode_one_instance(world: &mut ApplicationWorld) {
    explode_browser_instance(world, "Block1:1");
}

#[then("the other instance remains in the browser")]
fn other_instance_remains(world: &mut ApplicationWorld) {
    world.expect_no_text("Block1:1");
    world.expect_text("Block1:2");
    let state = world.state();
    let instances = &state.browser.as_ref().expect("browser").block_instances;
    assert_eq!(instances.len(), 1);
    assert_eq!(
        format!("{}:{}", instances[0].definition, instances[0].ordinal),
        "Block1:2"
    );
}

#[when("the user select the other instance")]
fn select_other_instance(world: &mut ApplicationWorld) {
    clear_canvas_selection(world);
    PRE_SELECT_CAPTURE.with(|slot| *slot.borrow_mut() = Some(capture_viewport(world)));
    world.click_text("Block1:2");
    settle(world);
}

#[then("its rectangle and circles highlight together")]
fn other_instance_highlights_together(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch");
    let second = block_instance(world, "Block1:2");
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, second.id())]
    );
    let def = block_definition(world, second.definition());
    let before = PRE_SELECT_CAPTURE
        .with(|slot| slot.borrow().clone())
        .expect("pre-select capture");
    let after = capture_viewport(world);
    let [a, b] = def.geometry().lines()[0]
        .endpoints
        .map(|id| def.geometry().point(id).expect("pt").position);
    let edge_mid = second
        .to_sketch([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])
        .expect("transform");
    assert!(
        pixel_area_changed(&before, &after, world.sketch_pixel_of(edge_mid)),
        "expected Block1:2 rectangle edge to highlight"
    );
    for circle in def.geometry().circles() {
        let center = def
            .geometry()
            .point(circle.center)
            .expect("center")
            .position;
        let on_circle = second
            .to_sketch([center[0] + circle.radius, center[1]])
            .expect("transform");
        assert!(
            pixel_area_changed(&before, &after, world.sketch_pixel_of(on_circle)),
            "expected Block1:2 circle to highlight"
        );
    }
}

#[then("the exploded first instance is excluded from that highlight")]
fn exploded_first_excluded(world: &mut ApplicationWorld) {
    let before = PRE_SELECT_CAPTURE
        .with(|slot| slot.borrow_mut().take())
        .expect("pre-select capture");
    let after = capture_viewport(world);
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4);
    assert_eq!(geometry.circles().len(), 2);
    let selected = &world.state().sketch_selection.entities;
    for line in geometry.lines() {
        assert!(!selected.iter().any(|(_, id)| *id == line.id));
    }
    let [a, b] = geometry.lines()[0]
        .endpoints
        .map(|id| geometry.point(id).expect("pt").position);
    let mid = world.sketch_pixel_of([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
    assert!(
        !pixel_area_changed(&before, &after, mid),
        "expected exploded first instance to remain unhighlighted"
    );
}
