// SPDX-License-Identifier: GPL-2.0-only
//! Native window BDD step bindings for `features/sketch/auto-dimension`.
#[path = "fixture.rs"]
mod fixture;

use super::super::{ApplicationWorld, diagnostics};
use cucumber::{given, then, when};
use fixture::{
    AUTO_DIM_WIN, click_dialog_control, left_click, open_auto_dimension_dialog,
    open_auto_dimension_fixture, press_ctrl_z, press_escape, status,
};

#[given(
    regex = r"^(?:a copy of )?`fixtures/cad/auto-dimension/([a-z0-9-]+)\.opd` is open in an editable sketch$"
)]
fn given_fixture_open(world: &mut ApplicationWorld, name: String) {
    open_auto_dimension_fixture(world, &name);
}

#[given(
    regex = r"^the sketch contains one undimensioned (circle|line) and displays ([0-9]+) Dimensions Required$"
)]
fn given_one_undimensioned_curve(world: &mut ApplicationWorld, kind: String, expected: usize) {
    let geometry = world.edited_geometry();
    match kind.as_str() {
        "circle" => assert_eq!(geometry.circles().len(), 1, "expected 1 circle"),
        "line" => assert_eq!(geometry.lines().len(), 1, "expected 1 line"),
        other => panic!("unexpected curve kind {other}"),
    }
    assert_eq!(
        geometry.dimensional_constraints().count(),
        0,
        "expected undimensioned sketch"
    );
    assert_eq!(world.dimensions_needed(), expected);
}

#[given("no sketch curve is selected")]
fn given_no_curve_selected(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_selection.entities.is_empty(),
        "expected no sketch curve selected"
    );
}

#[given("the user opens Auto Dimension and applies it to the isolated line")]
fn given_open_and_apply_line(world: &mut ApplicationWorld) {
    open_auto_dimension_dialog(world);
    click_dialog_control(world, "Apply");
}

#[given(
    "the 206.514 dimension is displayed and the dialog remains open with Dimensions Required displaying 2"
)]
fn given_line_dimension_and_dialog_open(world: &mut ApplicationWorld) {
    assert_label_present(world, "206.514");
    assert!(diagnostics::window_geometry(AUTO_DIM_WIN).is_some());
    assert_eq!(status(world).dimensions_required, 2);
    assert_eq!(world.dimensions_needed(), 2);
}

#[when("The MCAD Software opens Auto Dimension")]
#[when("The MCAD Software opens Auto Dimension using the small command beside Dimension")]
fn when_open_auto_dimension(world: &mut ApplicationWorld) {
    open_auto_dimension_dialog(world);
}

#[when("The MCAD Software opens Auto Dimension and clicks Apply")]
fn when_open_and_apply(world: &mut ApplicationWorld) {
    open_auto_dimension_dialog(world);
    click_dialog_control(world, "Apply");
}

#[when("The MCAD Software opens Auto Dimension and clears Constraints")]
fn when_open_clear_constraints(world: &mut ApplicationWorld) {
    open_auto_dimension_dialog(world);
    click_dialog_control(world, "Constraints");
}

#[when("The MCAD Software opens Auto Dimension and clears Dimensions")]
fn when_open_clear_dimensions(world: &mut ApplicationWorld) {
    open_auto_dimension_dialog(world);
    click_dialog_control(world, "Dimensions");
}

#[when("The MCAD Software opens Auto Dimension and clears Dimensions and Constraints")]
fn when_open_clear_both(world: &mut ApplicationWorld) {
    open_auto_dimension_dialog(world);
    click_dialog_control(world, "Dimensions");
    click_dialog_control(world, "Constraints");
}

#[when("The MCAD Software clicks Apply")]
fn when_click_apply(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Apply");
}

#[when("The MCAD Software clicks Remove")]
fn when_click_remove(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Remove");
}

#[when("The MCAD Software clicks Done")]
fn when_click_done(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Done");
}

#[when("The MCAD Software clicks Done and presses Ctrl+Z")]
fn when_done_and_undo(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Done");
    press_ctrl_z(world);
}

#[when("The MCAD Software clicks Done and presses Ctrl+Z twice")]
fn when_done_and_undo_twice(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Done");
    press_ctrl_z(world);
    press_ctrl_z(world);
}

#[when("The MCAD Software clicks Done and reopens Auto Dimension")]
fn when_done_and_reopen(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Done");
    assert!(diagnostics::window_geometry(AUTO_DIM_WIN).is_none());
    open_auto_dimension_dialog(world);
}

#[when("The MCAD Software presses Ctrl+Z again")]
fn when_undo_again(world: &mut ApplicationWorld) {
    press_ctrl_z(world);
}

#[when("The MCAD Software selects the circle")]
fn when_select_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().first().expect("expected one circle");
    let center = geometry.point(circle.center).unwrap().position;
    let perimeter = [center[0] + circle.radius, center[1]];
    let pixel = world.sketch_pixel_of(perimeter);
    left_click(world, pixel);
}

#[when("The MCAD Software presses Escape")]
fn when_press_escape(world: &mut ApplicationWorld) {
    press_escape(world);
}

#[then("Dimensions and Constraints are checked")]
#[then("Dimensions and Constraints are both checked")]
fn then_both_checked(world: &mut ApplicationWorld) {
    let current = status(world);
    assert!(current.dimensions, "expected Dimensions checked");
    assert!(current.constraints, "expected Constraints checked");
}

#[then("Dimensions is checked and Constraints is cleared")]
fn then_dimensions_only(world: &mut ApplicationWorld) {
    let current = status(world);
    assert!(current.dimensions, "expected Dimensions checked");
    assert!(!current.constraints, "expected Constraints cleared");
}

#[then("Dimensions is cleared and Constraints is checked")]
fn then_constraints_only(world: &mut ApplicationWorld) {
    let current = status(world);
    assert!(!current.dimensions, "expected Dimensions cleared");
    assert!(current.constraints, "expected Constraints checked");
}

#[then(regex = r"^the dialog displays ([0-9]+) Dimensions Required$")]
fn then_dialog_displays_dof(world: &mut ApplicationWorld, expected: usize) {
    let current = status(world);
    assert_eq!(current.dimensions_required, expected);
    let text = world.window_text(AUTO_DIM_WIN);
    assert!(
        text.contains(&format!("{expected}DimensionsRequired")),
        "expected {expected} Dimensions Required in dialog text {text:?}"
    );
}

#[then(regex = r"^Dimensions Required (?:displays|becomes|returns to|remains) ([0-9]+)$")]
fn then_dimensions_required(world: &mut ApplicationWorld, expected: usize) {
    assert_eq!(world.dimensions_needed(), expected);
    if let Some(current) = world.state().auto_dimension {
        assert_eq!(current.dimensions_required, expected);
    }
}

#[then(regex = r"^a green diagonal diameter annotation labelled ([0-9.]+) appears$")]
fn then_diameter_annotation_appears(world: &mut ApplicationWorld, value: String) {
    assert_label_present(world, &value);
}

#[then("a green line dimension labelled 206.514 appears")]
fn then_line_dimension_appears(world: &mut ApplicationWorld) {
    assert_label_present(world, "206.514");
}

#[then("the dialog is closed and the annotation is removed")]
fn then_dialog_closed_and_annotation_removed(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(AUTO_DIM_WIN).is_none());
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
}

#[then("the line dimension disappears")]
#[then("no dimension annotation appears")]
#[then("the sketch has no diameter annotation")]
fn then_no_dimension_annotation(world: &mut ApplicationWorld) {
    assert_eq!(
        world.edited_geometry().dimensional_constraints().count(),
        0,
        "expected no dimensional constraints"
    );
}

#[then("the line dimension reappears")]
fn then_line_dimension_reappears(world: &mut ApplicationWorld) {
    assert_label_present(world, "206.514");
}

#[then("the circle has no diameter annotation and Dimensions Required returns to 3")]
fn then_circle_no_diameter_dof_3(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
    assert_eq!(world.dimensions_needed(), 3);
}

#[then("the circle remains visible without a dimension annotation")]
fn then_circle_visible_without_annotation(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(AUTO_DIM_WIN).is_none());
    assert_eq!(world.edited_geometry().circles().len(), 1);
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
}

#[then("the circle perimeter is highlighted blue")]
fn then_circle_highlighted_blue(world: &mut ApplicationWorld) {
    assert!(
        !world.state().sketch_selection.entities.is_empty(),
        "expected circle perimeter to be highlighted in sketch_selection"
    );
}

#[then("the circle highlight clears")]
fn then_circle_highlight_clears(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_selection.entities.is_empty(),
        "expected circle highlight to clear after Apply"
    );
}

#[then("the settled dialog shows a Curves selector")]
fn then_dialog_shows_curves(world: &mut ApplicationWorld) {
    let text = world.window_text(AUTO_DIM_WIN);
    assert!(
        text.contains("Curves"),
        "expected Curves selector in {text:?}"
    );
}

#[then("Apply, Remove and Done are displayed")]
fn then_buttons_displayed(world: &mut ApplicationWorld) {
    let text = world.window_text(AUTO_DIM_WIN);
    assert!(text.contains("Apply"), "expected Apply in {text:?}");
    assert!(text.contains("Remove"), "expected Remove in {text:?}");
    assert!(text.contains("Done"), "expected Done in {text:?}");
}

#[then("the dialog closes and the empty sketch remains unchanged")]
fn then_dialog_closed_empty_unchanged(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(AUTO_DIM_WIN).is_none());
    let geometry = world.edited_geometry();
    assert!(geometry.lines().is_empty());
    assert!(geometry.circles().is_empty());
    assert!(geometry.arcs().is_empty());
    assert_eq!(world.dimensions_needed(), 0);
}

fn assert_label_present(world: &mut ApplicationWorld, expected: &str) {
    assert!(
        world.edited_geometry().dimensional_constraints().count() >= 1,
        "expected at least one dimensional constraint for {expected:?}"
    );
    world.expect_annotation(expected);
}

fn open_underconstrained_anchored_sketch(world: &mut ApplicationWorld) {
    use oblikovati_model::sketch::{
        SketchGeometricConstraintCreation, SketchPointInput, SketchPrimitiveCreation,
    };
    world.start_empty_sketch();
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("expected active sketch edit");
    world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Circle {
                center: SketchPointInput::New([0.0, 0.0]),
                radius: 1.0,
                construction: false,
            },
        )
        .expect("create circle");
    let center = world
        .edited_geometry()
        .circles()
        .first()
        .expect("expected created circle")
        .center;
    let fix = SketchGeometricConstraintCreation::Fix { point: center };
    world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_geometric_constraint(edit.sketch, &fix)
        .expect("fix circle center");
    world.pump(Vec::new());
    assert!(
        world.dimensions_needed() > 0,
        "expected dimensions needed above 0"
    );
}

#[given("a sketch whose status reports a count of dimensions needed above 0")]
fn given_sketch_dimensions_needed_above_zero(world: &mut ApplicationWorld) {
    open_underconstrained_anchored_sketch(world);
    assert_eq!(world.dimensions_needed(), 1);
}

#[when("the user opens Auto Dimension with Dimensions and Constraints checked and chooses Apply")]
fn when_open_both_checked_and_apply(world: &mut ApplicationWorld) {
    open_auto_dimension_dialog(world);
    let current = status(world);
    assert!(current.dimensions, "expected Dimensions checked");
    assert!(current.constraints, "expected Constraints checked");
    click_dialog_control(world, "Apply");
}

#[then("the required count decreases to 0")]
fn then_required_count_zero(world: &mut ApplicationWorld) {
    assert_eq!(world.dimensions_needed(), 0);
    assert_eq!(status(world).dimensions_required, 0);
}

#[then("the status reads Fully Constrained without reapplying")]
fn then_status_fully_constrained(world: &mut ApplicationWorld) {
    assert_eq!(world.dimensions_needed(), 0);
    world.expect_status("Fully Constrained");
}

#[given("Auto Dimension has made a sketch Fully Constrained")]
fn given_auto_dimension_fully_constrained(world: &mut ApplicationWorld) {
    open_underconstrained_anchored_sketch(world);
    open_auto_dimension_dialog(world);
    click_dialog_control(world, "Apply");
    assert_eq!(world.dimensions_needed(), 0);
    world.expect_status("Fully Constrained");
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 1);
}

#[when("the user chooses Remove in the Auto Dimension panel")]
fn when_choose_remove_in_panel(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Remove");
}

#[then("the created dimensions and constraints are removed and the needed count returns")]
fn then_created_removed_and_needed_count_returns(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
    assert_eq!(world.dimensions_needed(), 1);
    assert_eq!(status(world).dimensions_required, 1);
}
