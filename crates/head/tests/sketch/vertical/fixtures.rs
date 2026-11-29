// SPDX-License-Identifier: GPL-2.0-only
//! Shared Vertical helpers, rectangle-edge, fixed-line, and cancel scenarios (01–03, 11).
use super::horizontal_fixtures::{
    line_fraction_pixel, line_is_horizontal, open_fixture_with_sketch, pre_escape_status,
    sketch_pixel, synthetic_click,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use std::cell::RefCell;

#[derive(Default)]
struct VerticalScratch {
    target_line: Option<SketchEntityId>,
    first_undo_glyphs_hidden: bool,
    first_undo_geometry: Option<Sketch2D>,
    second_undo_geometry: Option<Sketch2D>,
    first_redo_geometry: Option<Sketch2D>,
    first_redo_glyphs_hidden: bool,
}

thread_local! {
    static SCRATCH: RefCell<VerticalScratch> = RefCell::new(VerticalScratch::default());
}

pub(super) fn set_target_line(id: SketchEntityId) {
    SCRATCH.with(|cell| cell.borrow_mut().target_line = Some(id));
}

pub(super) fn target_line(world: &mut ApplicationWorld) -> SketchEntityId {
    SCRATCH
        .with(|cell| cell.borrow().target_line)
        .unwrap_or_else(|| world.edited_geometry().lines()[0].id)
}

pub(super) fn record_double_undo(
    first_glyphs_hidden: bool,
    first_geometry: Sketch2D,
    second_geometry: Sketch2D,
) {
    SCRATCH.with(|cell| {
        let mut s = cell.borrow_mut();
        s.first_undo_glyphs_hidden = first_glyphs_hidden;
        s.first_undo_geometry = Some(first_geometry);
        s.second_undo_geometry = Some(second_geometry);
    });
}

pub(super) fn double_undo_snapshot() -> (bool, Sketch2D, Sketch2D) {
    SCRATCH.with(|cell| {
        let s = cell.borrow();
        (
            s.first_undo_glyphs_hidden,
            s.first_undo_geometry
                .clone()
                .expect("expected first undo geometry"),
            s.second_undo_geometry
                .clone()
                .expect("expected second undo geometry"),
        )
    })
}

pub(super) fn record_double_redo(first_geometry: Sketch2D, first_glyphs_hidden: bool) {
    SCRATCH.with(|cell| {
        let mut s = cell.borrow_mut();
        s.first_redo_geometry = Some(first_geometry);
        s.first_redo_glyphs_hidden = first_glyphs_hidden;
    });
}

pub(super) fn double_redo_snapshot() -> (Sketch2D, bool) {
    SCRATCH.with(|cell| {
        let s = cell.borrow();
        (
            s.first_redo_geometry
                .clone()
                .expect("expected first redo geometry"),
            s.first_redo_glyphs_hidden,
        )
    })
}

pub(super) fn invoke_vertical(world: &mut ApplicationWorld) {
    let ribbon_has_vertical = world
        .window_text("##application-ribbon")
        .contains("Vertical");
    let pos = if ribbon_has_vertical {
        diagnostics::pointer_pixels(
            world
                .run_in_window("##application-ribbon", "Vertical")
                .center(),
        )
    } else {
        let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
        synthetic_click(world, point);
        diagnostics::pointer_pixels(
            world
                .run_in_window("##ribbon-temporary-panel", "Vertical")
                .center(),
        )
    };
    synthetic_click(world, pos);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Vertical)
    );
}

pub(super) fn line_is_vertical(geometry: &Sketch2D, line_id: SketchEntityId) -> bool {
    let line = geometry.line(line_id).expect("expected sketch line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    (a[0] - b[0]).abs() < 1e-6
}

pub(super) fn annotation_count(world: &ApplicationWorld, text: &str) -> usize {
    world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == 0 && run.text == text)
        .count()
}

pub(super) fn expect_vertical_first_prompt(world: &ApplicationWorld) {
    world.expect_status("Vertical: Select a line or two points");
}

// vertical-01
#[given(
    "a writable copy of `fixtures/cad/horizontal/oblique-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_writable_oblique_rectangle(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/horizontal/oblique-rectangle.opd");
}

#[given("the rectangle is oblique and has no Horizontal relation on the edge to be selected")]
fn verify_oblique_rectangle_no_horizontal(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4);
    let edge = geometry.lines()[0].id;
    set_target_line(edge);
    assert!(
        !line_is_vertical(&geometry, edge) && !line_is_horizontal(&geometry, edge),
        "expected an oblique rectangle edge before Vertical"
    );
    assert!(
        !geometry.constraints().iter().any(
            |c| matches!(c.relation, PlanarConstraint::LineHorizontal { line } if line == edge)
        )
    );
}

#[when("the user invokes Vertical and select an edge")]
fn vertical_select_rectangle_edge(world: &mut ApplicationWorld) {
    invoke_vertical(world);
    let edge = target_line(world);
    let pixel = line_fraction_pixel(world, edge, 0.25);
    synthetic_click(world, pixel);
}

#[then("the rectangle visibly reorients")]
fn rectangle_reorients_vertical(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let edge = target_line(world);
    assert!(
        line_is_vertical(&geometry, edge),
        "expected selected rectangle edge to become vertical"
    );
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::LineVertical { line } if line == edge))
    );
    world.expect_annotation("V");
}

#[then("the result remains")]
fn rectangle_result_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    let has_equal = geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Lines {
                relation: oblikovati_model::sketch::LineRelation::EqualLength,
                ..
            }
        )
    });
    if has_equal {
        let lines = geometry.lines();
        assert_eq!(lines.len(), 4);
        let first_len = super::equal_fixtures::line_length(&geometry, lines[0].id);
        for line in lines {
            let len = super::equal_fixtures::line_length(&geometry, line.id);
            assert!((len - first_len).abs() < 1e-4, "expected square edges");
        }
        return;
    }
    let edge = target_line(world);
    assert!(line_is_vertical(&geometry, edge));
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::LineVertical { line } if line == edge))
    );
}

// vertical-02 & vertical-11
#[given("the independent oblique line is fixed")]
#[given("the independent oblique line has been fixed")]
fn verify_fixed_oblique_line_vertical(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line = geometry.lines()[0];
    set_target_line(line.id);
    assert!(!line_is_vertical(&geometry, line.id));
    for endpoint in line.endpoints {
        assert!(geometry.constraints().iter().any(
            |c| matches!(c.relation, PlanarConstraint::Fix { point, .. } if point == endpoint)
        ));
    }
}

#[when("Vertical selects its interior")]
#[when("Vertical selects its interior away from midpoint")]
fn vertical_select_target_interior(world: &mut ApplicationWorld) {
    invoke_vertical(world);
    let line_id = target_line(world);
    let pixel = line_fraction_pixel(world, line_id, 0.25);
    synthetic_click(world, pixel);
}

#[then("Create Constraint reports Cannot constrain or dimension reference or fixed geometry")]
fn vertical_fixed_geometry_dialog(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Cannot constrain or dimension reference or fixed geometry");
}

#[then("the first-selection prompt precedes Ready and the fixed line remains visibly in place")]
fn first_prompt_precedes_ready_fixed_line(world: &mut ApplicationWorld) {
    let status = pre_escape_status().expect("expected captured status after Cancel");
    assert!(
        status.contains("Selectalineortwopoints") || status.contains("Select a line or two points"),
        "expected first-selection prompt after Cancel, got {status:?}"
    );
    world.expect_ready();
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(current.same_recipe(before));
}

#[then("the first-selection prompt returns")]
fn vertical_first_prompt_returns(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_none());
    expect_vertical_first_prompt(world);
}

#[then("Ready returns with the oblique line and lock glyph visibly retained")]
fn ready_oblique_line_and_lock_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(current.same_recipe(before));
    let line = current.lines()[0];
    assert!(!line_is_vertical(&current, line.id));
    for endpoint in line.endpoints {
        assert!(current.constraints().iter().any(
            |c| matches!(c.relation, PlanarConstraint::Fix { point, .. } if point == endpoint)
        ));
    }
}

#[then("no Vertical glyph is added to that line")]
fn no_vertical_glyph_added(world: &mut ApplicationWorld) {
    world.expect_no_annotation("V");
    let geometry = world.edited_geometry();
    assert!(
        !geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::LineVertical { .. }))
    );
}

// vertical-03
#[given(
    "a writable copy of `fixtures/cad/snap-to-grid/four-dof.opd` is open with Sketch1 being edited"
)]
fn open_four_dof_sketch(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/snap-to-grid/four-dof.opd");
}

#[given("the user invokes Vertical and selects one endpoint of its unconstrained line")]
fn vertical_select_one_endpoint(world: &mut ApplicationWorld) {
    invoke_vertical(world);
    let geometry = world.edited_geometry();
    let endpoint = geometry.lines()[0].endpoints[0];
    let pos = geometry.point(endpoint).unwrap().position;
    let pixel = sketch_pixel(world, pos);
    synthetic_click(world, pixel);
    assert_eq!(world.state().sketch_selection.entities.len(), 1);
}

#[when("the user presses Escape before selecting a second point")]
fn presses_escape_before_second_point(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}
