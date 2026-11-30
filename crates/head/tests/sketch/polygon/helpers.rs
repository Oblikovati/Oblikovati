// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, UI, and geometry helpers for `features/sketch/polygon` BDD scenarios.
use super::super::{ApplicationWorld, diagnostics};
use cucumber::given;
use oblikovati_gui::{GuiSketchPolygonMode, GuiSketchPolygonStatus};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;

pub(super) const POLYGON_WIN: &str = "Polygon";
pub(super) const RANGE_WIN: &str = "Expression Out of Range";
pub(super) const FAILURE_WIN: &str = "Create Polygon";
pub(super) const CLEAR_CENTER: [i32; 2] = [840, 520];
pub(super) const CLEAR_SIZE: [i32; 2] = [940, 520];
pub(super) const SECOND_CENTER: [i32; 2] = [1080, 520];
pub(super) const SECOND_SIZE: [i32; 2] = [1160, 520];
pub(super) const MEASURE_CENTER_MM: [f64; 2] = [-79.636, 9.477];
pub(super) const MEASURE_SIZE_MM: [f64; 2] = [-68.330, 9.477];

#[derive(Default)]
pub(super) struct PolygonTestContext {
    pub use_second_slot: bool,
    pub initial_line_count: usize,
    pub last_side_length: Option<f64>,
    pub last_center_global: Option<String>,
    pub use_measurement_coords: bool,
}

thread_local! {
    pub(super) static CTX: RefCell<PolygonTestContext> = RefCell::new(PolygonTestContext::default());
}

pub(super) fn reset_ctx() {
    CTX.with(|slot| *slot.borrow_mut() = PolygonTestContext::default());
}

pub(super) fn active_pair() -> ([i32; 2], [i32; 2]) {
    CTX.with(|slot| {
        if slot.borrow().use_second_slot {
            (SECOND_CENTER, SECOND_SIZE)
        } else {
            (CLEAR_CENTER, CLEAR_SIZE)
        }
    })
}

pub(super) fn open_polygon_fixture(world: &mut ApplicationWorld, relative: &str) {
    reset_ctx();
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
            .unwrap_or_else(|| panic!("expected Sketch1 in {relative}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit Sketch1 in {relative}: {err}"));
    world.pump(vec![ViewportEvent::Focus(true)]);
    world.pump(Vec::new());
    let count = world.edited_geometry().lines().len();
    CTX.with(|slot| slot.borrow_mut().initial_line_count = count);
    world.remember_edited_sketch(Vec::new());
}

#[given(
    regex = r"^a copy of `(fixtures/cad/(?:sketch-line|polygon)/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn given_polygon_fixture(world: &mut ApplicationWorld, relative: String) {
    open_polygon_fixture(world, &relative);
}

pub(super) fn polygon_status(world: &mut ApplicationWorld) -> GuiSketchPolygonStatus {
    world
        .state()
        .sketch_polygon
        .clone()
        .expect("expected active Polygon tool")
}

pub(super) fn open_polygon_from_ribbon(world: &mut ApplicationWorld) {
    let at = diagnostics::pointer_pixels(world.run("Polygon").center());
    world.click(at);
    world.pump(Vec::new());
}

pub(super) fn click_polygon_button(world: &mut ApplicationWorld, label: &str) {
    let at = diagnostics::pointer_pixels(world.run_in_window(POLYGON_WIN, label).center());
    world.click(at);
    world.pump(Vec::new());
}

pub(super) fn select_polygon_mode(world: &mut ApplicationWorld, mode: GuiSketchPolygonMode) {
    let label = match mode {
        GuiSketchPolygonMode::Inscribed => "Inscribed",
        GuiSketchPolygonMode::Circumscribed => "Circumscribed",
    };
    click_polygon_button(world, label);
    assert_eq!(polygon_status(world).mode, mode);
}

pub(super) fn sides_field_pixel(world: &ApplicationWorld) -> [i32; 2] {
    let arrow = sides_arrow_pixel(world);
    [arrow[0] - 48, arrow[1]]
}

pub(super) fn sides_arrow_pixel(world: &ApplicationWorld) -> [i32; 2] {
    let at = world.run_in_window(POLYGON_WIN, "v").center();
    diagnostics::pointer_pixels(at)
}

pub(super) fn focus_sides_and_replace(world: &mut ApplicationWorld, value: &str) {
    let field = sides_field_pixel(world);
    world.click(field);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    type_text_individually(world, value);
}

pub(super) fn type_text_individually(world: &mut ApplicationWorld, text: &str) {
    for ch in text.chars() {
        world.type_text(&ch.to_string());
        world.pump(Vec::new());
    }
    world.pump(Vec::new());
}

pub(super) fn ctrl_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    world.pump(vec![ViewportEvent::Focus(true)]);
    world.key(key, true);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn left_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn right_click_at(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn place_polygon_in_session(
    world: &mut ApplicationWorld,
    sides: &str,
    mode: GuiSketchPolygonMode,
    center: [i32; 2],
    size: [i32; 2],
) {
    open_polygon_from_ribbon(world);
    select_polygon_mode(world, mode);
    focus_sides_and_replace(world, sides);
    world.sketch_click(center);
    world.sketch_click(size);
    world.pump(Vec::new());
}

pub(super) fn new_line_count(world: &mut ApplicationWorld) -> usize {
    let initial = CTX.with(|slot| slot.borrow().initial_line_count);
    world
        .edited_geometry()
        .lines()
        .len()
        .saturating_sub(initial)
}

pub(super) fn record_current_lines_as_baseline(world: &mut ApplicationWorld) {
    let count = world.edited_geometry().lines().len();
    CTX.with(|slot| slot.borrow_mut().initial_line_count = count);
}

pub(super) fn open_measure_tool(world: &mut ApplicationWorld) {
    world.pump(vec![ViewportEvent::Focus(true)]);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure panel to open"
    );
}
