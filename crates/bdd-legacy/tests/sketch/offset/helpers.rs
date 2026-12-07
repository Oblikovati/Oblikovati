// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, geometry lookup, and UI interaction helpers for `features/sketch/offset`.
use super::{ApplicationWorld, diagnostics};
use crate::work_sketch::HeadSketchWork;
use oblikovati_gui::GuiSketchOffsetStage;
use oblikovati_model::sketch::{Sketch2D, SketchCircle2D, SketchEntityId};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct OffsetTestMemory {
    pub initial_line_count: usize,
    pub outer_circle_center: Option<[f64; 2]>,
    pub source_ellipse_id: Option<SketchEntityId>,
    pub offset_ellipse_id: Option<SketchEntityId>,
    pub source_right_edge_id: Option<SketchEntityId>,
    pub inner_right_edge_id: Option<SketchEntityId>,
    pub horizontal_line_id: Option<SketchEntityId>,
    pub single_offset_line_id: Option<SketchEntityId>,
    pub typed_len: usize,
}

thread_local! {
    pub(super) static OFFSET_MEM: RefCell<OffsetTestMemory> =
        RefCell::new(OffsetTestMemory::default());
}

pub(super) fn reset_memory(world: &mut ApplicationWorld) {
    let g = current_sketch(world);
    OFFSET_MEM.with(|slot| {
        *slot.borrow_mut() = OffsetTestMemory {
            initial_line_count: g.lines().len(),
            ..OffsetTestMemory::default()
        };
    });
}

pub(super) fn open_offset_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&dest, true)
        .unwrap_or_else(|err| panic!("open fixture {dest:?}: {err}"));
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("opened fixture session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch1")
            .or_else(|| session.snapshot().sketches.sketches().first())
            .unwrap_or_else(|| panic!("expected Sketch1 in {relative}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit Sketch1 in {relative}: {err}"));
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    zoom_all(world);
    reset_memory(world);
}

pub(super) fn zoom_all(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Home, false);
    world.pump(Vec::new());
}

pub(super) fn current_sketch(world: &mut ApplicationWorld) -> Sketch2D {
    world.edited_geometry()
}

pub(super) fn start_offset(world: &mut ApplicationWorld) {
    if world.state().sketch_offset.is_some() {
        return;
    }
    let has_exact_offset = world.frame.runs.iter().any(|run| run.text == "Offset");
    if !has_exact_offset {
        world.click_text("Modify");
        world.pump(Vec::new());
    }
    let px = world.exact_run_center("Offset");
    world.sketch_click(px);
    world.pump(Vec::new());
    assert!(
        world.state().sketch_offset.is_some(),
        "expected Offset tool active after clicking Offset"
    );
}

pub(super) fn ensure_offset_options(
    world: &mut ApplicationWorld,
    want_loop: bool,
    want_constrain: bool,
) {
    start_offset(world);
    let menu_px = [1120, 620];
    if world
        .state()
        .sketch_offset
        .is_some_and(|s| s.loop_select != want_loop)
    {
        world.right_click(menu_px);
        world.pump(Vec::new());
        world.click_text("Loop Select");
        world.pump(Vec::new());
    }
    if world
        .state()
        .sketch_offset
        .is_some_and(|s| s.constrain_offset != want_constrain)
    {
        world.right_click(menu_px);
        world.pump(Vec::new());
        world.click_text("Constrain Offset");
        world.pump(Vec::new());
    }
    let st = world.state().sketch_offset.expect("Offset status");
    assert_eq!(st.loop_select, want_loop, "Loop Select state");
    assert_eq!(
        st.constrain_offset, want_constrain,
        "Constrain Offset state"
    );
}

pub(super) fn type_text(world: &mut ApplicationWorld, text: &str) {
    let events: Vec<_> = text
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    OFFSET_MEM.with(|slot| slot.borrow_mut().typed_len += text.chars().count());
}

pub(super) fn clear_typed_and_enter(world: &mut ApplicationWorld, text: &str) {
    let count = OFFSET_MEM.with(|slot| slot.borrow().typed_len).max(16);
    for _ in 0..count {
        world.key(ViewportPhysicalKey::Backspace, false);
    }
    OFFSET_MEM.with(|slot| slot.borrow_mut().typed_len = 0);
    type_text(world, text);
}

pub(super) fn press_enter(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

pub(super) fn circle_info(world: &mut ApplicationWorld, id: SketchEntityId) -> ([f64; 2], f64) {
    let g = current_sketch(world);
    let c = g.circle(id).expect("circle");
    let center = g.point(c.center).expect("circle center").position;
    (center, c.radius)
}

pub(super) fn source_circle(world: &mut ApplicationWorld) -> SketchCircle2D {
    let g = current_sketch(world);
    *g.circles()
        .first()
        .expect("expected at least one circle in sketch")
}

pub(super) fn circle_top_edge_px(world: &mut ApplicationWorld, circle: SketchCircle2D) -> [i32; 2] {
    let (center, radius) = circle_info(world, circle.id);
    world.sketch_pixel_of([center[0], center[1] + radius])
}

pub(super) fn line_body_px(world: &mut ApplicationWorld, id: SketchEntityId) -> [i32; 2] {
    let g = current_sketch(world);
    let line = g.line(id).expect("line");
    let a = g.point(line.endpoints[0]).expect("a").position;
    let b = g.point(line.endpoints[1]).expect("b").position;
    world.sketch_pixel_of([a[0] + 0.35 * (b[0] - a[0]), a[1] + 0.35 * (b[1] - a[1])])
}

pub(super) fn circle_right_edge_px(
    world: &mut ApplicationWorld,
    circle: SketchCircle2D,
) -> [i32; 2] {
    let (center, radius) = circle_info(world, circle.id);
    world.sketch_pixel_of([center[0] + radius, center[1]])
}

pub(super) fn right_vertical_edge(
    world: &mut ApplicationWorld,
) -> (SketchEntityId, [f64; 2], [f64; 2]) {
    let g = current_sketch(world);
    let mut best: Option<(f64, SketchEntityId, [f64; 2], [f64; 2])> = None;
    for line in g.lines() {
        let a = g.point(line.endpoints[0]).expect("a").position;
        let b = g.point(line.endpoints[1]).expect("b").position;
        let dx = (b[0] - a[0]).abs();
        let dy = (b[1] - a[1]).abs();
        if dx < 1e-4 && (dy - 1.1).abs() < 0.05 {
            let x = a[0];
            if best.is_none_or(|(bx, ..)| x > bx) {
                best = Some((x, line.id, a, b));
            }
        }
    }
    let (_, id, a, b) = best.expect("expected 11 mm right vertical edge");
    (id, a, b)
}

pub(super) fn line_midpoint_px(world: &mut ApplicationWorld, id: SketchEntityId) -> [i32; 2] {
    let g = current_sketch(world);
    let line = g.line(id).expect("line");
    let a = g.point(line.endpoints[0]).expect("a").position;
    let b = g.point(line.endpoints[1]).expect("b").position;
    world.sketch_pixel_of([0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])])
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    if world.state().measure.is_some() {
        return;
    }
    world.right_click([1140, 680]);
    world.pump(Vec::new());
    world.click_text("Measure");
    world.pump(Vec::new());
    assert!(world.state().measure.is_some(), "expected Measure open");
}

pub(super) fn measure_rows(world: &mut ApplicationWorld) -> Vec<String> {
    world
        .state()
        .measure
        .as_ref()
        .map(|panel| panel.rows.clone())
        .unwrap_or_default()
}

pub(super) fn expect_measure_contains(world: &mut ApplicationWorld, needle: &str) {
    let rows = measure_rows(world);
    assert!(
        rows.iter().any(|row| row.contains(needle)),
        "expected Measure row containing {needle:?}; got {rows:?}"
    );
}

pub(super) fn expect_offset_requests_position(world: &mut ApplicationWorld) {
    let st = world.state().sketch_offset.expect("expected Offset active");
    assert_eq!(st.stage, GuiSketchOffsetStage::SelectPosition);
    world.expect_status("Select offset position");
}

pub(super) fn expect_offset_requests_curve(world: &mut ApplicationWorld) {
    let st = world.state().sketch_offset.expect("expected Offset active");
    assert_eq!(st.stage, GuiSketchOffsetStage::SelectCurve);
    world.expect_status("Select curve to offset");
}

pub(super) fn has_annotation_containing(world: &mut ApplicationWorld, needle: &str) -> bool {
    world
        .app()
        .owner
        .sketch_dimension_annotations()
        .unwrap_or_default()
        .labels
        .iter()
        .any(|label| label.text.contains(needle))
}

pub(super) fn has_red_hud_text(world: &mut ApplicationWorld, expected: &str) -> bool {
    world.state().sketch_hud.as_ref().is_some_and(|hud| {
        hud.fields
            .iter()
            .any(|f| f.invalid && f.text.trim() == expected)
    })
}

pub(super) fn open_select_other_at(world: &mut ApplicationWorld, px: [i32; 2]) {
    world.right_click(px);
    world.pump(Vec::new());
    let center = world.run("Select Other").center();
    world.sketch_click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}
