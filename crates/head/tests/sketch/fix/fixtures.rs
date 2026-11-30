// SPDX-License-Identifier: GPL-2.0-only
//! Shared Fix helpers and point, line, history, and circle scenarios.
use super::horizontal_fixtures::{
    line_fraction_pixel, open_fixture_with_sketch, sketch_pixel, synthetic_click, synthetic_hover,
    synthetic_right_click,
};
use super::tangent_fixtures::{circle_boundary_pixel, open_measure};
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::client::Client;
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_viewport::ViewportEvent;
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct FixScratch {
    pub last_geometry: Option<Sketch2D>,
    pub post_escape_geometry: Option<Sketch2D>,
    pub pre_escape_status: Option<String>,
    pub initial_point: Option<[f64; 2]>,
    pub moved_point: Option<[f64; 2]>,
    pub measure_text: Option<String>,
}

thread_local! {
    pub(super) static FIX_SCRATCH: RefCell<FixScratch> = RefCell::new(FixScratch::default());
}

pub(super) fn reset_scratch() {
    FIX_SCRATCH.with(|cell| *cell.borrow_mut() = FixScratch::default());
}

pub(super) fn invoke_fix(world: &mut ApplicationWorld) {
    world.pump(vec![ViewportEvent::Focus(true)]);
    let ribbon_has_fix = world.window_text("##application-ribbon").contains("Fix");
    let pos = if ribbon_has_fix {
        diagnostics::pointer_pixels(world.run_in_window("##application-ribbon", "Fix").center())
    } else {
        let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
        synthetic_click(world, point);
        diagnostics::pointer_pixels(
            world
                .run_in_window("##ribbon-temporary-panel", "Fix")
                .center(),
        )
    };
    world.pump(vec![ViewportEvent::Focus(true)]);
    synthetic_click(world, pos);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Fix)
    );
}

pub(super) fn standalone_point_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    geometry
        .points()
        .iter()
        .find(|point| point.id != SketchEntityId(1))
        .expect("expected standalone point")
        .id
}

pub(super) fn standalone_point_pos(world: &mut ApplicationWorld) -> [f64; 2] {
    let geometry = world.edited_geometry();
    let id = standalone_point_id(world);
    geometry.point(id).expect("expected point").position
}

pub(super) fn standalone_point_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let pos = standalone_point_pos(world);
    sketch_pixel(world, pos)
}

pub(super) fn sketch_dof(world: &mut ApplicationWorld) -> i64 {
    Client::new(world.app().owner.document_host())
        .sketch()
        .get(&oblikovati_api::wire::SketchArgs::default())
        .expect("expected sketch inspection")
        .dof
}

fn synthetic_drag(world: &mut ApplicationWorld, from: [i32; 2], to: [i32; 2]) {
    use oblikovati_viewport::{ViewportButton, ViewportInput, ViewportModifiers};
    let mods = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position: from,
            modifiers: mods,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: from,
            modifiers: mods,
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: to,
        modifiers: mods,
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position: to,
        modifiers: mods,
    })]);
    world.pump(Vec::new());
}

pub(super) fn measure_standalone_point(world: &mut ApplicationWorld) -> String {
    open_measure(world);
    let pixel = standalone_point_pixel(world);
    if let Some((origin, size)) = diagnostics::window_geometry("Measure") {
        let [ox, oy] = diagnostics::pointer_pixels(origin);
        let [ex, ey] = diagnostics::pointer_pixels([origin[0] + size[0], origin[1] + size[1]]);
        if pixel[0] >= ox - 24 && pixel[0] <= ex + 24 && pixel[1] >= oy - 24 && pixel[1] <= ey + 24
        {
            let from = diagnostics::pointer_pixels([origin[0] + 40.0, origin[1] + 10.0]);
            synthetic_drag(world, from, [260, 220]);
        }
    }
    synthetic_click(world, pixel);
    let text = world.window_text("Measure");
    FIX_SCRATCH.with(|cell| cell.borrow_mut().measure_text = Some(text.clone()));
    text
}

pub(super) fn close_measure_if_open(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_some() {
        let done = diagnostics::pointer_pixels(world.run_in_window("Measure", "Done").center());
        synthetic_click(world, done);
    }
}

pub(super) fn expect_fix_glyph(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|mark| mark.text == "Fix"),
        "expected visible Fix padlock glyph on sketch canvas"
    );
}

pub(super) fn expect_no_fix_glyph(world: &mut ApplicationWorld) {
    assert!(
        !world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|mark| mark.text == "Fix"),
        "expected no visible Fix padlock glyph on sketch canvas"
    );
}

fn has_fix_or_ground(geometry: &Sketch2D) -> bool {
    geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Fix { .. }
                | PlanarConstraint::Ground { .. }
                | PlanarConstraint::FixCircle { .. }
        )
    })
}

// Fixtures
#[given("The MCAD Software has fixtures/cad/fix/point-free.opd open for sketch editing")]
fn open_fix_point_free(world: &mut ApplicationWorld) {
    reset_scratch();
    open_fixture_with_sketch(world, "fixtures/cad/fix/point-free.opd");
    let pos = standalone_point_pos(world);
    FIX_SCRATCH.with(|cell| cell.borrow_mut().initial_point = Some(pos));
}

#[given("The MCAD Software has fixtures/cad/fix/point-fixed.opd open for sketch editing")]
fn open_fix_point_fixed(world: &mut ApplicationWorld) {
    reset_scratch();
    open_fixture_with_sketch(world, "fixtures/cad/fix/point-fixed.opd");
    let pos = standalone_point_pos(world);
    FIX_SCRATCH.with(|cell| cell.borrow_mut().initial_point = Some(pos));
}

#[given("The MCAD Software has fixtures/cad/fix/line-free.opd open for sketch editing")]
fn open_fix_line_free(world: &mut ApplicationWorld) {
    reset_scratch();
    open_fixture_with_sketch(world, "fixtures/cad/fix/line-free.opd");
}

#[given("The MCAD Software has fixtures/cad/fix/line-grounded.opd open for sketch editing")]
fn open_fix_line_grounded(world: &mut ApplicationWorld) {
    reset_scratch();
    open_fixture_with_sketch(world, "fixtures/cad/fix/line-grounded.opd");
}

#[given("The MCAD Software has fixtures/cad/fix/circle-d8.opd open for sketch editing")]
fn open_fix_circle_d8(world: &mut ApplicationWorld) {
    reset_scratch();
    open_fixture_with_sketch(world, "fixtures/cad/fix/circle-d8.opd");
}

// fix-01
#[given("the standalone point is at global X 0.000, Y 2.862, Z -85.283 mm")]
fn verify_standalone_point_coordinates(world: &mut ApplicationWorld) {
    let pos = standalone_point_pos(world);
    assert!((pos[0] - 0.2862).abs() < 1e-4, "unexpected Y cm: {pos:?}");
    assert!((pos[1] - -8.5283).abs() < 1e-4, "unexpected Z cm: {pos:?}");
}

#[when("Fix is invoked and the point is selected")]
#[when("Fix is applied to the standalone point")]
fn fix_invoke_and_select_point(world: &mut ApplicationWorld) {
    invoke_fix(world);
    let pixel = standalone_point_pixel(world);
    synthetic_click(world, pixel);
}

#[then("a padlock glyph appears and Fix remains available for another selection")]
fn padlock_glyph_and_fix_active(world: &mut ApplicationWorld) {
    expect_fix_glyph(world);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Fix)
    );
    world.expect_status("Fix: Select a curve or point");
}

#[then("the applied constraint remains")]
fn applied_fix_constraint_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(has_fix_or_ground(&world.edited_geometry()));
    expect_fix_glyph(world);
}

// fix-02 & fix-08
#[when("Fix selects the line interior")]
fn fix_selects_line_interior(world: &mut ApplicationWorld) {
    invoke_fix(world);
    let line_id = world.edited_geometry().lines()[0].id;
    let pixel = line_fraction_pixel(world, line_id, 0.25);
    synthetic_click(world, pixel);
}

#[then("a Tip dialog reports Sketch constraint already exists")]
fn tip_dialog_already_exists(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Sketch constraint already exists");
}

#[then("OK and Help are visible")]
fn ok_and_help_visible(world: &mut ApplicationWorld) {
    let text = world.window_text("Create Constraint");
    assert!(text.contains("OK"), "expected OK button in {text:?}");
    assert!(text.contains("Help"), "expected Help button in {text:?}");
}

#[when("OK and Escape are pressed")]
fn ok_and_escape_pressed(world: &mut ApplicationWorld) {
    let ok = world.run_in_window("Create Constraint", "OK").center();
    synthetic_click(world, diagnostics::pointer_pixels(ok));
    let status = world.window_text("##status-bar");
    FIX_SCRATCH.with(|cell| cell.borrow_mut().pre_escape_status = Some(status));
    world.escape();
    world.pump(Vec::new());
}

#[then("the curve-or-point prompt precedes Ready and the original lock remains")]
fn prompt_precedes_ready_and_lock_remains(world: &mut ApplicationWorld) {
    let pre = FIX_SCRATCH
        .with(|cell| cell.borrow().pre_escape_status.clone())
        .expect("expected pre-escape status");
    assert!(
        pre.contains("Selectacurveorpoint"),
        "expected curve-or-point prompt before Escape, got {pre:?}"
    );
    world.expect_ready();
    assert!(has_fix_or_ground(&world.edited_geometry()));
    expect_fix_glyph(world);
}

// fix-03
#[when("Fix is invoked")]
fn fix_is_invoked(world: &mut ApplicationWorld) {
    invoke_fix(world);
}

#[then("Ready returns with the existing lock and geometry retained")]
fn ready_retains_existing_lock_and_geometry(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(current.same_recipe(before));
    assert!(has_fix_or_ground(&current));
    expect_fix_glyph(world);
}

// fix-04
#[then("its padlock glyph appears")]
fn padlock_glyph_appears(world: &mut ApplicationWorld) {
    expect_fix_glyph(world);
}

#[when("Control+Z is pressed")]
fn control_z_pressed(world: &mut ApplicationWorld) {
    if !world.state().sketch_at_ready {
        world.escape();
        world.pump(Vec::new());
    }
    world.undo();
    world.pump(Vec::new());
}

#[then("its padlock glyph disappears")]
fn padlock_glyph_disappears(world: &mut ApplicationWorld) {
    assert!(!has_fix_or_ground(&world.edited_geometry()));
    expect_no_fix_glyph(world);
}

#[when("Control+Y is pressed and the point is selected")]
fn control_y_and_select_point(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
    let pixel = standalone_point_pixel(world);
    synthetic_click(world, pixel);
}

#[then("its padlock glyph is visible again")]
fn padlock_glyph_visible_again(world: &mut ApplicationWorld) {
    assert!(has_fix_or_ground(&world.edited_geometry()));
    expect_fix_glyph(world);
}

// fix-07
#[when("the line lock is right-clicked")]
fn right_click_line_lock(world: &mut ApplicationWorld) {
    let mark = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .find(|m| m.text == "Fix")
        .expect("expected Fix constraint mark on line");
    let base = sketch_pixel(world, mark.at);
    let pos = [base[0] + 14, base[1] + 12];
    synthetic_hover(world, pos);
    synthetic_right_click(world, pos);
}

#[then("the associated line highlights blue and the lock red")]
fn line_lock_context_highlights(world: &mut ApplicationWorld) {
    let context = world
        .state()
        .sketch_context
        .expect("expected glyph context menu to be open");
    assert!(context.glyph.is_some());
    let marks = world.app().owner.sketch_constraint_marks();
    let line_id = world.edited_geometry().lines()[0].id;
    assert!(
        marks
            .iter()
            .any(|mark| Some(mark.constraint) == context.glyph && mark.related.contains(&line_id)),
        "expected Fix mark to reference line {line_id:?}, marks={marks:?}"
    );
    world.expect_text("Delete");
}

#[then("the lock disappears and the line becomes purple without visibly moving")]
fn lock_disappears_line_purple(world: &mut ApplicationWorld) {
    expect_no_fix_glyph(world);
    let current = world.edited_geometry();
    assert!(!has_fix_or_ground(&current));
    assert!(sketch_dof(world) > 0, "expected under-constrained line");
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.points(), before.points());
}

#[when("Undo and Redo are used")]
fn undo_and_redo_used(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    FIX_SCRATCH.with(|cell| cell.borrow_mut().last_geometry = Some(world.edited_geometry()));
    world.redo();
    world.pump(Vec::new());
}

#[then("the white line and lock return followed by the purple line without the lock")]
fn white_line_lock_then_purple_without_lock(world: &mut ApplicationWorld) {
    let undone = FIX_SCRATCH
        .with(|cell| cell.borrow().last_geometry.clone())
        .expect("expected undone geometry");
    assert!(has_fix_or_ground(&undone));
    let redone = world.edited_geometry();
    assert!(!has_fix_or_ground(&redone));
    assert!(sketch_dof(world) > 0);
    expect_no_fix_glyph(world);
}

// fix-08
#[then("a lock returns and the curve-or-point prompt remains active")]
fn lock_returns_prompt_active(world: &mut ApplicationWorld) {
    assert!(has_fix_or_ground(&world.edited_geometry()));
    expect_fix_glyph(world);
    world.expect_status("Fix: Select a curve or point");
}

#[when("Escape, Undo, and Redo are used")]
fn escape_undo_redo_used(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    FIX_SCRATCH.with(|cell| cell.borrow_mut().post_escape_geometry = Some(world.edited_geometry()));
    world.undo();
    world.pump(Vec::new());
    FIX_SCRATCH.with(|cell| cell.borrow_mut().last_geometry = Some(world.edited_geometry()));
    world.redo();
    world.pump(Vec::new());
}

#[then("Ready retains the lock before history removes and restores it")]
fn ready_retains_lock_history_removes_restores(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    let after_escape = FIX_SCRATCH
        .with(|cell| cell.borrow().post_escape_geometry.clone())
        .expect("expected post-escape geometry");
    assert!(has_fix_or_ground(&after_escape));
    let undone = FIX_SCRATCH
        .with(|cell| cell.borrow().last_geometry.clone())
        .expect("expected undone geometry");
    assert!(!has_fix_or_ground(&undone));
    assert!(has_fix_or_ground(&world.edited_geometry()));
    expect_fix_glyph(world);
}

// fix-10
#[when("Fix is invoked and the circle edge is selected")]
fn fix_invoked_circle_edge_selected(world: &mut ApplicationWorld) {
    invoke_fix(world);
    let circle_id = world.edited_geometry().circles()[0].id;
    let pixel = circle_boundary_pixel(world, circle_id, 0.0);
    synthetic_click(world, pixel);
}

#[then("Create Constraint reports that adding the constraint would over-constrain the sketch")]
fn create_constraint_reports_over_constrained(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Adding this constraint will over-constrain the sketch");
}

#[when("the warning is canceled and the circle center is selected")]
fn cancel_warning_select_circle_center(world: &mut ApplicationWorld) {
    let cancel = world.run_in_window("Create Constraint", "Cancel").center();
    synthetic_click(world, diagnostics::pointer_pixels(cancel));
    assert!(diagnostics::window_geometry("Create Constraint").is_none());
    let geometry = world.edited_geometry();
    let center = geometry.circles()[0].center;
    let center_pos = geometry.point(center).unwrap().position;
    let pixel = sketch_pixel(world, center_pos);
    synthetic_click(world, pixel);
}

#[then("a lock glyph appears at the center")]
fn lock_glyph_at_circle_center(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let center = geometry.circles()[0].center;
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Fix { point, .. } if point == center))
    );
    expect_fix_glyph(world);
}

#[then("the circle outline remains white in the recorded view")]
fn circle_outline_remains_white(world: &mut ApplicationWorld) {
    assert_eq!(sketch_dof(world), 0, "expected fully constrained circle");
}

#[then("Fix remains active")]
fn fix_remains_active(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Fix)
    );
}

#[then("the circle and its accepted center lock remain visible")]
fn circle_and_center_lock_remain_visible(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().circles().len(), 1);
    assert_eq!(sketch_dof(world), 0);
    expect_fix_glyph(world);
}
