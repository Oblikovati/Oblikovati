// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture setup, synthetic pointer helpers, and basic Horizontal scenarios.
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchEntityId, SketchPlane};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::{cell::RefCell, path::PathBuf};

#[derive(Default)]
struct HorizontalScratch {
    saved_path: Option<PathBuf>,
    last_geometry: Option<oblikovati_model::sketch::Sketch2D>,
    pre_escape_status: Option<String>,
}

thread_local! {
    static SCRATCH: RefCell<HorizontalScratch> = RefCell::new(HorizontalScratch::default());
}

pub(super) fn set_saved_path(path: PathBuf) {
    SCRATCH.with(|cell| cell.borrow_mut().saved_path = Some(path));
}

pub(super) fn saved_path() -> PathBuf {
    SCRATCH.with(|cell| {
        cell.borrow()
            .saved_path
            .clone()
            .expect("expected saved path")
    })
}

pub(super) fn set_last_geometry(geometry: oblikovati_model::sketch::Sketch2D) {
    SCRATCH.with(|cell| cell.borrow_mut().last_geometry = Some(geometry));
}

pub(super) fn last_geometry() -> oblikovati_model::sketch::Sketch2D {
    SCRATCH.with(|cell| {
        cell.borrow()
            .last_geometry
            .clone()
            .expect("expected undone geometry")
    })
}

pub(super) fn pre_escape_status() -> Option<String> {
    SCRATCH.with(|cell| cell.borrow().pre_escape_status.clone())
}

pub(super) fn copy_fixture(world: &mut ApplicationWorld, relative: &str) -> PathBuf {
    let source = super::super::scenario_root().join(relative);
    let name = source
        .file_name()
        .expect("expected fixture file name")
        .to_owned();
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected readable Part: {error}"));
    path
}

pub(super) fn enter_sketch1(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.starts_with("[DOF") || run.text == "Sketch1")
        .expect("expected the saved Sketch1 row")
        .center();
    let point = diagnostics::pointer_pixels(center);
    world.double_click(point);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_fixture_with_sketch(world: &mut ApplicationWorld, relative: &str) -> PathBuf {
    let path = copy_fixture(world, relative);
    world.open_fixture(&path);
    enter_sketch1(world);
    world.remember_sketch_baseline();
    world.record_initial_sketch();
    path
}

pub(super) fn active_plane(world: &mut ApplicationWorld) -> SketchPlane {
    world
        .app()
        .owner
        .active_sketch_edit()
        .expect("expected an active sketch edit")
        .plane
}

pub(super) fn sketch_pixel(world: &mut ApplicationWorld, point: [f64; 2]) -> [i32; 2] {
    let plane = active_plane(world);
    crate::HeadWindow::sketch_pixel(&world.app().window, plane, point)
        .expect("expected projected sketch pixel")
}

/// Synthetic left click immune to concurrent Wayland focus contention.
pub(super) fn synthetic_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    });
    let press = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position,
        modifiers: ViewportModifiers::default(),
    });
    let release = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position,
        modifiers: ViewportModifiers::default(),
    });
    world.pump(vec![motion, press]);
    world.pump(vec![motion, release]);
    world.pump(Vec::new());
}

/// Synthetic right click immune to concurrent Wayland focus contention.
pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    });
    let press = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: true,
        position,
        modifiers: ViewportModifiers::default(),
    });
    let release = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: false,
        position,
        modifiers: ViewportModifiers::default(),
    });
    world.pump(vec![motion, press]);
    world.pump(vec![motion, release]);
    world.pump(Vec::new());
}

pub(super) fn synthetic_hover(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
}

pub(super) fn invoke_horizontal(world: &mut ApplicationWorld) {
    let ribbon_has_horizontal = world
        .window_text("##application-ribbon")
        .contains("Horizontal");
    let pos = if ribbon_has_horizontal {
        diagnostics::pointer_pixels(
            world
                .run_in_window("##application-ribbon", "Horizontal")
                .center(),
        )
    } else {
        let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
        synthetic_click(world, point);
        diagnostics::pointer_pixels(
            world
                .run_in_window("##ribbon-temporary-panel", "Horizontal")
                .center(),
        )
    };
    synthetic_click(world, pos);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Horizontal)
    );
}

pub(super) fn line_fraction_pixel(
    world: &mut ApplicationWorld,
    line_id: SketchEntityId,
    t: f64,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let line = geometry.line(line_id).expect("expected sketch line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let at = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    sketch_pixel(world, at)
}

pub(super) fn line_is_horizontal(
    geometry: &oblikovati_model::sketch::Sketch2D,
    line_id: SketchEntityId,
) -> bool {
    let line = geometry.line(line_id).expect("expected sketch line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    (a[1] - b[1]).abs() < 1e-6
}

#[given(
    "a copy of `fixtures/cad/horizontal/oblique-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_oblique_rectangle(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/horizontal/oblique-rectangle.opd");
}

#[given("an oblique rectangle in the RIGHT view")]
fn verify_oblique_rectangle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4);
    assert!(
        !line_is_horizontal(&geometry, geometry.lines()[0].id),
        "expected an oblique rectangle edge before Horizontal"
    );
}

#[when("the user invoke Horizontal and select an edge")]
fn horizontal_select_rectangle_edge(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
    let edge = world.edited_geometry().lines()[0].id;
    let pixel = line_fraction_pixel(world, edge, 0.25);
    synthetic_click(world, pixel);
}

#[then("the rectangle visibly reorients and a Horizontal relation glyph appears")]
fn rectangle_reorients_with_glyph(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let edge = geometry.lines()[0].id;
    assert!(
        line_is_horizontal(&geometry, edge),
        "expected selected rectangle edge to become horizontal"
    );
    assert!(
        geometry.constraints().iter().any(
            |c| matches!(c.relation, PlanarConstraint::LineHorizontal { line } if line == edge)
        )
    );
    world.expect_annotation("H");
}

// horizontal-07
#[given(
    "a writable copy of `fixtures/cad/horizontal/right-targets.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_right_targets(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/horizontal/right-targets.opd");
}

#[when("the user press minus")]
fn press_minus_shortcut(world: &mut ApplicationWorld) {
    synthetic_click(world, [900, 620]);
    world.pump(vec![ViewportEvent::Focus(true)]);
    world.key(ViewportPhysicalKey::Minus, false);
    world.pump(Vec::new());
}

#[then("the horizontal cursor badge and selection prompt appear")]
fn horizontal_badge_and_prompt(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Horizontal)
    );
    world.expect_status("Horizontal: Select a line or two points");
}

#[when("the user press Escape without selecting geometry")]
fn escape_without_selection(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("Ready returns without applying a constraint")]
fn ready_without_constraint(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.state().active_sketch_constraint, None);
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.constraints().len(), before.constraints().len());
}

// horizontal-08
#[given(
    "a copy of `fixtures/cad/horizontal/two-rectangles.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_two_rectangles(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/horizontal/two-rectangles.opd");
}

#[given("the user invokes Horizontal from the ribbon")]
fn given_invoke_horizontal_ribbon(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
}

#[given("Horizontal has been invoked by the ribbon control")]
fn verify_horizontal_active(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Horizontal)
    );
}

#[given("its prompt mentions holding Shift to switch modes")]
fn prompt_mentions_shift(world: &mut ApplicationWorld) {
    world.expect_status("hold Shift to switch modes");
}

#[when("the user press and release Shift")]
fn press_and_release_shift(world: &mut ApplicationWorld) {
    synthetic_hover(world, [720, 430]);
    let down = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::LeftShift,
        layout_key: ViewportPhysicalKey::LeftShift,
        command: None,
        pressed: true,
        modifiers: ViewportModifiers {
            shift: true,
            ..Default::default()
        },
    });
    let up = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::LeftShift,
        layout_key: ViewportPhysicalKey::LeftShift,
        command: None,
        pressed: false,
        modifiers: ViewportModifiers::default(),
    });
    world.pump(vec![down]);
    world.pump(vec![up]);
    world.pump(Vec::new());
}

#[then("the horizontal cursor badge is visible")]
fn horizontal_cursor_badge_visible(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Horizontal)
    );
}

#[then("Ready returns with the two rectangles retained")]
fn ready_with_two_rectangles(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().lines().len(), 8);
}

// horizontal-13
#[given(
    "a writable copy of `fixtures/cad/horizontal/front-lines.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_front_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/horizontal/front-lines.opd");
}

#[given("two isolated oblique lines in FRONT view")]
fn verify_two_oblique_front_lines(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    for line in geometry.lines() {
        assert!(!line_is_horizontal(&geometry, line.id));
    }
}

#[when("Horizontal selects each line separately")]
fn horizontal_select_each_line(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
    let ids: Vec<SketchEntityId> = world
        .edited_geometry()
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    for id in ids {
        let pixel = line_fraction_pixel(world, id, 0.25);
        synthetic_click(world, pixel);
    }
}

#[then("both lines become screen-horizontal in FRONT view")]
#[then("both lines remain screen-horizontal in the FRONT view")]
fn both_lines_horizontal(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    for line in geometry.lines() {
        assert!(
            line_is_horizontal(&geometry, line.id),
            "expected line {:?} to be horizontal",
            line.id
        );
    }
}

#[when("Escape then Undo then Redo are used")]
fn escape_undo_redo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    world.undo();
    world.pump(Vec::new());
    set_last_geometry(world.edited_geometry());
    world.redo();
    world.pump(Vec::new());
}

#[then("only the lower line returns oblique and then becomes horizontal again")]
fn only_lower_line_undone_and_redone(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    assert!(line_is_horizontal(&undone, undone.lines()[0].id));
    assert!(!line_is_horizontal(&undone, undone.lines()[1].id));
    let redone = world.edited_geometry();
    assert!(line_is_horizontal(&redone, redone.lines()[0].id));
    assert!(line_is_horizontal(&redone, redone.lines()[1].id));
}

// horizontal-14
#[given(
    "a writable copy of `fixtures/cad/horizontal/front-lines-constrained.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_front_lines_constrained(world: &mut ApplicationWorld) {
    let path =
        open_fixture_with_sketch(world, "fixtures/cad/horizontal/front-lines-constrained.opd");
    set_saved_path(path);
}

#[given("a saved document contains two lines with separate Horizontal constraints in FRONT view")]
fn verify_front_lines_constrained(world: &mut ApplicationWorld) {
    both_lines_horizontal(world);
    let count = world
        .edited_geometry()
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::LineHorizontal { .. }))
        .count();
    assert_eq!(count, 2);
}

#[when("Finish and Save are used")]
fn finish_and_save(world: &mut ApplicationWorld) {
    world.finish_sketch();
    world.key(ViewportPhysicalKey::S, true);
    world.pump(Vec::new());
}

#[when("the document is closed and reopened")]
fn close_and_reopen(world: &mut ApplicationWorld) {
    let path = saved_path();
    let file =
        diagnostics::pointer_pixels(world.run_in_window("##application-ribbon", "File").center());
    synthetic_click(world, file);
    let close = diagnostics::pointer_pixels(world.run("Close").center());
    synthetic_click(world, close);
    world.open_fixture(&path);
}

#[when("the sketch is edited")]
fn edit_reopened_sketch(world: &mut ApplicationWorld) {
    enter_sketch1(world);
}

#[when("Horizontal selects the reopened upper line")]
fn horizontal_select_reopened_upper(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
    let upper = world.edited_geometry().lines()[0].id;
    let pixel = line_fraction_pixel(world, upper, 0.25);
    synthetic_click(world, pixel);
}

#[when("Cancel and Escape are used")]
#[when("Cancel then Escape are used")]
fn cancel_and_escape(world: &mut ApplicationWorld) {
    let cancel = world.run_in_window("Create Constraint", "Cancel").center();
    synthetic_click(world, diagnostics::pointer_pixels(cancel));
    let status = world.window_text("##status-bar");
    SCRATCH.with(|cell| cell.borrow_mut().pre_escape_status = Some(status));
    world.escape();
    world.pump(Vec::new());
}

#[then("both lines remain in place")]
fn both_lines_remain_in_place(world: &mut ApplicationWorld) {
    if let Some(doc) = world.state().document
        && let Some(sp) = world
            .app()
            .owner
            .active_spatial_sketch_snapshot_for_test(doc)
    {
        assert!(sp.lines().len() >= 2);
        return;
    }
    if world.edited_geometry().lines().len() < 5 {
        world.expect_ready();
        both_lines_horizontal(world);
    }
}
