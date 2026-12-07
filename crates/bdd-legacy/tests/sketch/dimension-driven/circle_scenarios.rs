// SPDX-License-Identifier: GPL-2.0-only
//! Circle-fixture scenarios for `features/sketch/dimension-driven/scenario.feature` (02, 03, 05-11).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    annotation_by_name_pixel, annotation_by_text_pixel, annotation_line_midpoint_pixel,
    circle_geometry, circle_pick_pixel, circle_place_pixel, exit_to_ready, expect_circle_unchanged,
    hover, left_click, right_click, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

fn open_driven_d74(world: &mut ApplicationWorld) {
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let pos = annotation_by_name_pixel(world, "d74");
    left_click(world, pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn expect_driven_dialog_15(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Driven Dimension").is_some(),
        "expected Driven Dimension dialog to be open"
    );
    world.expect_text("d74");
    let text = world.window_text("Driven Dimension");
    assert!(
        text.contains("15.000mm") || text.contains("15.000 mm"),
        "expected 15.000 mm in Driven Dimension, got {text:?}"
    );
    let compact = if text.contains("15.000 mm") {
        "15.000 mm"
    } else {
        "15.000mm"
    };
    let run = world.run_in_window("Driven Dimension", compact).clone();
    assert!(
        world.text_run_is_selected(&run),
        "expected {compact:?} to be selected in Driven Dimension"
    );
}

fn clear_checked_driven_on_d74(world: &mut ApplicationWorld) {
    let pos = annotation_by_name_pixel(world, "d74");
    hover(world, pos);
    right_click(world, pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        world
            .state()
            .sketch_context
            .as_ref()
            .is_some_and(|ctx| ctx.driven_dimension),
        "expected Driven Dimension to be checked in radius menu"
    );
    let item = diagnostics::pointer_pixels(world.run("Driven Dimension").center());
    left_click(world, item);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn delete_diameter_40(world: &mut ApplicationWorld) {
    let pos = annotation_line_midpoint_pixel(world, "40");
    right_click(world, pos);
    world.pump(Vec::new());
    let item = diagnostics::pointer_pixels(world.run("Delete").center());
    left_click(world, item);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_no_annotation("40");
}

#[given("the circle radius has been converted to driven (15)")]
#[given("the converted radius displays (15)")]
#[given("the circle radius annotation is driven and displays (15)")]
fn circle_radius_is_driven_15(world: &mut ApplicationWorld) {
    with_state(|s| s.recorded_circle = Some(circle_geometry(world)));
    world.expect_annotation("(15)");
}

#[when("the user select it while General Dimension is active")]
#[when("the user start General Dimension and select the annotation")]
fn select_driven_radius_in_general_dimension(world: &mut ApplicationWorld) {
    open_driven_d74(world);
}

#[then("Driven Dimension d74 displays selected 15.000 mm in a gray field")]
#[then("Driven Dimension d74 shows selected 15.000 mm")]
fn driven_d74_shows_selected_15(world: &mut ApplicationWorld) {
    expect_driven_dialog_15(world);
}

#[then("the displayed value remains 15.000 mm")]
fn driven_value_remains_15(world: &mut ApplicationWorld) {
    let text = world.window_text("Driven Dimension");
    assert!(
        text.contains("15.000mm") || text.contains("15.000 mm"),
        "expected 15.000 mm to remain unchanged, got {text:?}"
    );
}

#[when("the user press Escape and then Escape as separate actions")]
fn double_escape_separate(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Driven Dimension").is_none(),
        "expected first Escape to close Driven Dimension"
    );
    world.escape();
    world.pump(Vec::new());
}

#[then("the dialog closes and the command returns to Ready")]
fn dialog_closed_and_ready(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Driven Dimension").is_none());
    world.expect_ready();
}

#[given("diameter 40 controls the circle and its radius displays (20)")]
#[given("diameter 40 controls the circle and the radius displays (20)")]
#[given("the circle radius is driven (20) and diameter 40 is present")]
fn diameter_40_and_driven_radius_20(world: &mut ApplicationWorld) {
    with_state(|s| s.recorded_circle = Some(circle_geometry(world)));
    world.expect_annotation("40");
    world.expect_annotation("(20)");
}

#[when("the user clear checked Driven Dimension from the radius menu")]
#[when("the user right-click the radius and clear checked Driven Dimension")]
#[when("clear checked Driven Dimension in the radius annotation menu")]
fn clear_checked_driven_dimension(world: &mut ApplicationWorld) {
    clear_checked_driven_on_d74(world);
}

#[then("Change Style of Multiple Sketch Objects opens with an error tree")]
fn change_style_modal_opens(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Change Style of Multiple Sketch Objects").is_some(),
        "expected Change Style of Multiple Sketch Objects modal"
    );
}

#[when("expand the resulting error tree")]
#[when("the user expand the tree")]
fn expand_style_error_tree(world: &mut ApplicationWorld) {
    change_style_modal_opens(world);
    let root_label: String = world
        .state()
        .browser
        .as_ref()
        .map(|b| b.name.as_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("Part1")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let node = diagnostics::pointer_pixels(
        world
            .run_in_window("Change Style of Multiple Sketch Objects", &root_label)
            .center(),
    );
    left_click(world, node);
    world.pump(Vec::new());
}

#[then("the diagnostic says changing this dimension to Normal would over-constrain the sketch")]
#[then("the error says changing this dimension to Normal would over-constrain the sketch")]
fn error_says_normal_would_overconstrain(world: &mut ApplicationWorld) {
    let text: String = world
        .window_text("Change Style of Multiple Sketch Objects")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();
    assert!(
        text.contains("changingthisdimensiontonormalwouldover-constrainthesketch"),
        "expected over-constrain diagnostic in {text:?}"
    );
}

#[then("diameter 40 and driven radius (20) remain visible")]
#[then("diameter 40 and radius (20) remain visible")]
fn diameter_40_and_radius_20_remain(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Change Style of Multiple Sketch Objects").is_none(),
        "expected style error modal to close after Cancel"
    );
    world.expect_annotation("40");
    world.expect_annotation("(20)");
}

#[given("the circle has a driving radius of 15")]
fn circle_has_driving_radius_15(world: &mut ApplicationWorld) {
    with_state(|s| s.recorded_circle = Some(circle_geometry(world)));
    world.expect_annotation("15");
}

#[when("the user choose Driven Dimension in its annotation menu")]
fn choose_driven_in_radius_menu(world: &mut ApplicationWorld) {
    let pos = annotation_by_name_pixel(world, "d74");
    right_click(world, pos);
    world.pump(Vec::new());
    if !world.shows("Driven Dimension") {
        world.escape();
        world.pump(Vec::new());
        world
            .app()
            .window
            .native
            .view
            .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.1 })
            .unwrap();
        world.pump(Vec::new());
        let pos = annotation_by_name_pixel(world, "d74");
        right_click(world, pos);
        world.pump(Vec::new());
    }
    let item = diagnostics::pointer_pixels(world.run("Driven Dimension").center());
    left_click(world, item);
    world.pump(Vec::new());
}

#[then("the annotation becomes (15) without visible circle movement")]
#[then("the displayed value changes to (15) without visible circle movement")]
fn annotation_becomes_driven_15(world: &mut ApplicationWorld) {
    world.expect_annotation("(15)");
    world.expect_no_annotation("15");
    expect_circle_unchanged(world);
}

#[when("the user place its diameter dimension and enter 4 then 0 then Return")]
fn place_diameter_and_enter_40(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pick = circle_pick_pixel(world);
    left_click(world, pick);
    world.pump(Vec::new());
    let place = circle_place_pixel(world);
    hover(world, place);
    world.pump(Vec::new());
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
    for key in ["4", "0"] {
        world.type_text(key);
        world.pump(Vec::new());
    }
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the circle enlarges and the driven radius updates to (20)")]
fn circle_enlarges_and_driven_updates_20(world: &mut ApplicationWorld) {
    let (_, radius) = circle_geometry(world);
    assert!(
        (radius - 2.0).abs() < 1e-3,
        "expected circle radius 2.0 cm (20 mm), got {radius}"
    );
    world.expect_annotation("40");
    world.expect_annotation("(20)");
}

#[when("the user exit General Dimension, open Measure and select the circle")]
fn exit_dimension_open_measure_select_circle(world: &mut ApplicationWorld) {
    exit_to_ready(world);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let pick = circle_pick_pixel(world);
    left_click(world, pick);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Measure reports diameter 40.000 mm and radius 20.000 mm")]
fn measure_reports_40_and_20(world: &mut ApplicationWorld) {
    let text: String = world
        .window_text("Measure")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    assert!(
        text.contains("Diameter40.000mm") && text.contains("Radius20.000mm"),
        "expected Measure to report 40.000 mm and 20.000 mm, got {text:?}"
    );
}

#[when("the user close Measure and undo the diameter value edit")]
fn close_measure_and_undo_edit(world: &mut ApplicationWorld) {
    let done = diagnostics::pointer_pixels(world.run_in_window("Measure", "Done").center());
    left_click(world, done);
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
}

#[then("the smaller circle, diameter 30 and radius (15) return")]
fn smaller_circle_30_and_15_return(world: &mut ApplicationWorld) {
    let (_, radius) = circle_geometry(world);
    assert!(
        (radius - 1.5).abs() < 1e-3,
        "expected circle radius 1.5 cm (15 mm), got {radius}"
    );
    world.expect_annotation("30");
    world.expect_annotation("(15)");
}

#[then("the larger circle, diameter 40 and radius (20) return")]
fn larger_circle_40_and_20_return(world: &mut ApplicationWorld) {
    let (_, radius) = circle_geometry(world);
    assert!(
        (radius - 2.0).abs() < 1e-3,
        "expected circle radius 2.0 cm (20 mm), got {radius}"
    );
    world.expect_annotation("40");
    world.expect_annotation("(20)");
}

#[when("the user delete diameter 40 through its dimension-line marking menu")]
fn delete_diameter_40_step(world: &mut ApplicationWorld) {
    delete_diameter_40(world);
}

#[then("radius 20 is displayed without parentheses or a warning")]
fn radius_20_driving_no_warning(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Change Style of Multiple Sketch Objects").is_none());
    world.expect_annotation("20");
    world.expect_no_annotation("(20)");
}

#[then("the circle does not visibly move")]
fn circle_does_not_move(world: &mut ApplicationWorld) {
    expect_circle_unchanged(world);
}

#[when("the user undo and then redo as separate actions")]
fn undo_then_redo_separate(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    world.expect_annotation("(20)");
    world.redo();
    world.pump(Vec::new());
}

#[then("the annotation changes to (20) and then 20 respectively")]
fn annotation_changed_to_20_after_redo(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
    world.expect_no_annotation("(20)");
}

#[given(
    "the user deletes the diameter, converts the radius to driving, then undoes the conversion in this session"
)]
fn setup_delete_diameter_convert_and_undo(world: &mut ApplicationWorld) {
    with_state(|s| s.recorded_circle = Some(circle_geometry(world)));
    delete_diameter_40(world);
    clear_checked_driven_on_d74(world);
    radius_20_driving_no_warning(world);
    world.undo();
    world.pump(Vec::new());
    world.expect_annotation("(20)");
}

#[when("the user right-click its annotation and choose Delete")]
fn right_click_driven_and_delete(world: &mut ApplicationWorld) {
    let pos = annotation_by_text_pixel(world, "(20)");
    right_click(world, pos);
    world.pump(Vec::new());
    let item = diagnostics::pointer_pixels(world.run("Delete").center());
    left_click(world, item);
    world.pump(Vec::new());
}

#[then("its annotation and leader disappear while the circle remains visible")]
#[then("they disappear again while the circle remains visible")]
fn driven_annotation_and_leader_disappear(world: &mut ApplicationWorld) {
    world.expect_no_annotation("(20)");
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[then("(20) and the leader return")]
fn driven_20_and_leader_return(world: &mut ApplicationWorld) {
    world.expect_annotation("(20)");
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let label = annotations
        .labels
        .iter()
        .find(|label| label.text == "(20)")
        .expect("expected (20) annotation");
    assert!(label.line.is_some(), "expected radial leader line for (20)");
}
