// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01–04 and 12–17: Cancellation, midpoint pick, invalid expression, delete/history, endpoint-pair distance.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    expect_editor_selected, hover, left_click, line_offset_pixel, line_pixel, line_point_sketch,
    place_line_dimension_with_menu, right_click, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the existing annotations 20 and 50 are visible")]
fn annotations_20_and_50_visible(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
    world.expect_annotation("50");
}

#[when("D then Escape are performed")]
fn d_then_escape(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[then("Ready is displayed with no new annotation")]
fn ready_no_new_annotation(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 2);
}

#[when("D and the endpoint click are performed")]
fn d_and_endpoint_click(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let endpoint = line_pixel(world, 0, 1.);
    left_click(world, endpoint);
    world.pump(Vec::new());
}

#[then("the Point Sketch3 selection label is visible")]
#[then("a Point selection label appears for Sketch3")]
fn point_sketch3_label_visible(world: &mut ApplicationWorld) {
    let cue = world
        .state()
        .sketch_pick_cue
        .expect("expected a Point pick cue for Sketch3");
    assert!(
        cue.text.contains("Point") && cue.text.contains("Sketch3"),
        "expected Point Sketch3 cue, got {:?}",
        cue.text
    );
}

#[when("Escape is performed")]
#[when("a second Escape is performed")]
#[when("Escape closes the editor")]
#[when("the user press Escape to close the editor")]
fn perform_escape(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the label closes while the geometry-selection prompt remains")]
fn label_closes_prompt_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_pick_cue.is_none());
    assert!(world.state().dimension_tool_active);
    world.expect_status("Dimension: select");
}

#[given("the separate lower-right line has no dimension annotation")]
fn second_line_undimensioned(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().lines().len() >= 2);
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 2);
}

#[when("D and its interior click are performed")]
fn d_and_second_line_interior(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let interior = line_pixel(world, 1, 0.3);
    left_click(world, interior);
    world.pump(Vec::new());
}

#[when("the pointer moves below the line")]
fn move_pointer_below_second_line(world: &mut ApplicationWorld) {
    let below = line_offset_pixel(world, 1, 0.5, [0., -1.2]);
    hover(world, below);
    world.pump(Vec::new());
}

#[then("a screen-horizontal numeric preview is visible")]
#[then("a numeric component preview is visible below the line")]
fn numeric_preview_visible(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let has_preview = annotations.labels.iter().any(|label| {
        label.role == oblikovati_gui::GuiDimensionLabelRole::Preview
            && label.text.chars().any(|c| c.is_ascii_digit())
    });
    assert!(
        has_preview,
        "expected numeric preview label, got {:?}",
        annotations.labels
    );
}

#[then("the preview disappears and Ready is displayed")]
fn preview_disappears_ready(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let has_preview = annotations
        .labels
        .iter()
        .any(|label| label.role == oblikovati_gui::GuiDimensionLabelRole::Preview);
    assert!(!has_preview, "expected preview to disappear");
    world.expect_ready();
}

#[then("no annotation is placed on that line")]
fn no_annotation_placed(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 2);
}

#[given(
    "the user places a Vertical component dimension on the second line to open its editor in this session"
)]
fn place_vertical_on_second_line(world: &mut ApplicationWorld) {
    let end = line_point_sketch(world, 1, 1.);
    with_state(|s| s.recorded_point = Some(end));
    place_line_dimension_with_menu(world, 1, "Vertical", [1.5, 0.]);
}

#[given("placement opens Edit Dimension d65 with 33.7390751 mm selected")]
fn placement_opens_d65(world: &mut ApplicationWorld) {
    expect_editor_selected(world, "d65", "33.7390751 mm");
}

#[when("slash replaces the selected value")]
fn type_slash(world: &mut ApplicationWorld) {
    world.type_text("/");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the incomplete expression is displayed red")]
fn incomplete_slash_red(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let run = world.run_in_window("Edit Dimension", "/").clone();
    let [red, green, blue] = run.color;
    assert!(
        red > 200 && green < 100 && blue < 100,
        "expected red '/' in Edit Dimension, got rgb=({red},{green},{blue}) run={run:?} window={:?}",
        world.window_text("Edit Dimension")
    );
}

#[when("Return is performed")]
fn perform_return(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

#[then("the expression cannot be evaluated warning opens with OK")]
fn eval_warning_with_ok(world: &mut ApplicationWorld) {
    world.expect_text("The expression cannot be evaluated.");
    world.expect_text("OK");
}

#[then("the editor returns with the slash selected")]
fn editor_returns_slash_selected(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry("Edit Dimension").is_some());
    let run = world.run_in_window("Edit Dimension", "/").clone();
    assert!(world.text_run_is_selected(&run));
}

#[then("the annotation remains 33.739 and the visible line position is retained")]
fn annotation_33_739_retained(world: &mut ApplicationWorld) {
    world.expect_annotation("33.739");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = line_point_sketch(world, 1, 1.);
    assert!((now[0] - before[0]).hypot(now[1] - before[1]) < 1e-4);
}

#[when("the subsequent Escape and Undo are performed")]
fn subsequent_escape_and_undo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    if world.state().dimension_tool_active {
        world.escape();
        world.pump(Vec::new());
    }
    world.undo();
    world.pump(Vec::new());
}

#[then("the annotation disappears and Ready is displayed")]
fn annotation_disappears_ready(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 2);
    assert!(
        world.state().sketch_at_ready,
        "expected sketch at Ready after Undo, status: {:?}",
        world.status_text()
    );
}

#[then("the 33.739 annotation returns")]
fn annotation_33_739_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("33.739");
}

#[given("the retained 33.739 annotation")]
fn retained_33_739(world: &mut ApplicationWorld) {
    world.expect_annotation("33.739");
}

#[when("its right-click marking menu opens and Delete is clicked")]
fn right_click_annotation_delete(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let pos = annotations
        .labels
        .iter()
        .find(|label| label.text == "33.739")
        .expect("expected 33.739 annotation")
        .position;
    let center = world.sketch_pixel_of(pos);
    right_click(world, center);
    world.pump(Vec::new());
    let delete = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == "Delete")
        .expect("expected Delete in marking menu")
        .center();
    left_click(world, diagnostics::pointer_pixels(delete));
    world.pump(Vec::new());
}

#[then("the annotation disappears while the visible line remains")]
fn annotation_disappears_line_remains(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 2);
    assert_eq!(world.edited_geometry().lines().len(), 2);
}

#[then("the annotation disappears again")]
fn annotation_disappears_again(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 2);
}

#[given("the user deletes the second line’s d65 annotation in this session")]
fn delete_d65_in_session(world: &mut ApplicationWorld) {
    right_click_annotation_delete(world);
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 2);
}

#[given("the separate lower-right line after annotation deletion")]
fn second_line_after_deletion(world: &mut ApplicationWorld) {
    let end = line_point_sketch(world, 1, 1.);
    with_state(|s| s.recorded_point = Some(end));
}

#[when("D and two endpoint clicks are performed")]
fn d_and_two_endpoint_clicks(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let p0 = line_pixel(world, 1, 0.);
    let p1 = line_pixel(world, 1, 1.);
    left_click(world, p0);
    left_click(world, p1);
    world.pump(Vec::new());
}

#[when("the dimension is placed below the line")]
fn place_dimension_below_second_line(world: &mut ApplicationWorld) {
    let p0 = line_point_sketch(world, 1, 0.);
    let p1 = line_point_sketch(world, 1, 1.);
    let place = world.sketch_pixel_of([p0[0].midpoint(p1[0]) + 1.5, p0[1].midpoint(p1[1])]);
    left_click(world, place);
    world.pump(Vec::new());
}

#[then("the annotation reads 30 and the second endpoint visibly shifts left")]
fn annotation_30_shifts(world: &mut ApplicationWorld) {
    world.expect_annotation("30");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = line_point_sketch(world, 1, 1.);
    assert!(
        (now[0] - before[0]).hypot(now[1] - before[1]) > 0.05,
        "expected endpoint shift from {before:?}, got {now:?}"
    );
}

#[then("Ready is displayed")]
fn ready_displayed(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[given("d66 is accepted as 30")]
fn d66_is_30(world: &mut ApplicationWorld) {
    world.expect_annotation("30");
}

#[when("Measure selects both resulting endpoints")]
fn measure_second_line_endpoints(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let p0 = line_pixel(world, 1, 0.);
    let p1 = line_pixel(world, 1, 1.);
    left_click(world, p0);
    left_click(world, p1);
    world.pump(Vec::new());
}

#[then("both selections are Point")]
fn both_selections_point(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Point");
    world.expect_measure("Selection 2: Point");
}

#[then("Delta Z is 30.000 mm and Delta Y is 16.870 mm")]
fn delta_z_30_y_16_870(world: &mut ApplicationWorld) {
    world.expect_measure("Z 30.000");
    let text = world.window_text("Measure");
    assert!(
        text.contains("Y16.870") || text.contains("Y16.869"),
        "expected Delta Y 16.870 (or 16.8695 rounding) in Measure, got {text:?}"
    );
}

#[then("Delta X is 0.000 mm and separation is 34.418 mm")]
fn delta_x_0_sep_34_418(world: &mut ApplicationWorld) {
    world.expect_measure("X 0.000");
    world.expect_measure("Minimum distance 34.418 mm");
}

#[given("the sketch contains an undimensioned 9 mm line")]
fn undimensioned_9_mm_line(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 1);
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
}

#[when("the later line-interior selection opens Edit Dimension d1")]
fn open_d1_from_line_interior(world: &mut ApplicationWorld) {
    let a = line_point_sketch(world, 0, 0.);
    let b = line_point_sketch(world, 0, 1.);
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy).max(1e-6);
    let normal = [-dy / len * 0.5, dx / len * 0.5];
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let interior = line_pixel(world, 0, 0.3);
    left_click(world, interior);
    let place = line_offset_pixel(world, 0, 0.5, normal);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_text("d1");
}

#[when("Return accepts the displayed 9 mm value and Escape exits")]
fn return_accepts_and_escape_exits(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[then("the editor closes and the accepted dimension remains")]
fn editor_closes_dimension_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("9");
    world.expect_ready();
}

#[given("General Dimension is active")]
fn general_dimension_active(world: &mut ApplicationWorld) {
    let state = world.state();
    if state
        .document
        .is_some_and(|id| state.drawing_documents.contains_key(&id))
    {
        super::super::drawing_general_dimension::verify_active_in_drawing(world);
        return;
    }
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    assert!(world.state().dimension_tool_active);
}

#[when("the intended line-interior click lands on its midpoint")]
fn click_lands_on_midpoint(world: &mut ApplicationWorld) {
    let mid = line_pixel(world, 0, 0.5);
    left_click(world, mid);
    world.pump(Vec::new());
}

#[then("Middle Point Sketch3 is displayed")]
fn middle_point_sketch3_displayed(world: &mut ApplicationWorld) {
    let cue = world
        .state()
        .sketch_pick_cue
        .expect("expected Middle Point cue");
    assert!(
        cue.text.contains("Middle Point") && cue.text.contains("Sketch3"),
        "expected Middle Point Sketch3, got {:?}",
        cue.text
    );
}

#[when("the user restart General Dimension and select the line interior")]
fn restart_dimension_select_interior(world: &mut ApplicationWorld) {
    world.escape();
    world.escape();
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let interior = line_pixel(world, 0, 0.25);
    left_click(world, interior);
    let below = line_offset_pixel(world, 0, 0.5, [0., -1.2]);
    hover(world, below);
    world.pump(Vec::new());
}

#[given("General Dimension has opened an editor for a placed 33.739 mm annotation")]
fn editor_open_for_33_739(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_some());
    world.expect_annotation("33.739");
}

#[when("the user enter an incomplete slash expression and dismiss the evaluation warning")]
fn enter_slash_dismiss_warning(world: &mut ApplicationWorld) {
    world.type_text("/");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.expect_text("The expression cannot be evaluated.");
    world.click_text("OK");
    world.pump(Vec::new());
}

#[then("the placed 33.739 annotation remains")]
fn placed_33_739_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("33.739");
}

#[then("the editor remains closed and the geometry-selection prompt is still visible")]
fn editor_closed_prompt_visible(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    assert!(world.state().dimension_tool_active);
    world.expect_status("Dimension: select");
}

#[given(
    "the user places and accepts the second line’s 33.7390751 mm Vertical component in this session"
)]
fn place_and_accept_33_739(world: &mut ApplicationWorld) {
    place_line_dimension_with_menu(world, 1, "Vertical", [1.5, 0.]);
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[given("a 33.739 mm component dimension has been placed")]
fn component_33_739_placed(world: &mut ApplicationWorld) {
    world.expect_annotation("33.739");
}
#[when("the user undo the placement")]
fn undo_placement(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}
#[then("the annotation disappears")]
fn annotation_disappears(world: &mut ApplicationWorld) {
    let expected = usize::from(
        world.edited_geometry().lines().len() > 1 && world.state().auto_dimension.is_none(),
    ) * 2;
    assert_eq!(
        world.edited_geometry().dimensional_constraints().count(),
        expected
    );
}
#[when("the user redo the placement")]
fn redo_placement(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}
#[then("the annotation returns")]
fn annotation_returns(world: &mut ApplicationWorld) {
    let sole = world.edited_geometry().dimensional_constraints().count() == 1;
    world.expect_annotation(if sole { "45" } else { "33.739" });
}
