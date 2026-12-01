// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `sketch/chamfer` scenarios: methods, chamfer-01, 04, 05, 06, 07, 08.
use super::super::{ApplicationWorld, diagnostics};
use super::chamfer_helpers::{
    CHAMFER_WIN, EdgeSide, WARNING_WIN, active_sketch, annotations, chamfer_status,
    click_chamfer_button, click_edge, click_edge_at, diagonals, hover, left_click, open_chamfer,
    redo, replace_chamfer_field, undo,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchChamferMethod;
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "this session has been prepared with the captured Chamfer values of 2 mm, 2 mm and 45 degrees for the respective methods"
)]
fn prepare_captured_values(world: &mut ApplicationWorld) {
    open_chamfer(world);
    click_chamfer_button(world, "Two Distances");
    replace_chamfer_field(world, "Distance1", "2 mm");
    replace_chamfer_field(world, "Distance2", "2 mm");
    click_chamfer_button(world, "Distance & Angle");
    replace_chamfer_field(world, "Distance", "2 mm");
    replace_chamfer_field(world, "Angle", "45 deg");
    click_chamfer_button(world, "Equal Distance");
    replace_chamfer_field(world, "Distance", "2 mm");
    click_chamfer_button(world, "OK");
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_none());
}

#[when("the user open Chamfer")]
fn when_open_chamfer(world: &mut ApplicationWorld) {
    open_chamfer(world);
}

#[then("the single-distance method shows Distance 2 mm")]
fn then_single_distance_2mm(world: &mut ApplicationWorld) {
    let status = chamfer_status(world);
    assert_eq!(status.method, GuiSketchChamferMethod::EqualDistance);
    assert!(status.distance.contains("2"));
    assert!(world.window_text(CHAMFER_WIN).contains("Distance"));
}

#[when("the user select the two-distance method")]
fn when_select_two_distance(world: &mut ApplicationWorld) {
    click_chamfer_button(world, "Two Distances");
}

#[then("Distance1 and Distance2 each show 2 mm")]
fn then_two_distance_2mm(world: &mut ApplicationWorld) {
    let status = chamfer_status(world);
    assert_eq!(status.method, GuiSketchChamferMethod::TwoDistances);
    assert!(status.distance1.contains("2"));
    assert!(status.distance2.contains("2"));
}

#[when("the user select the distance-and-angle method")]
fn when_select_distance_angle(world: &mut ApplicationWorld) {
    click_chamfer_button(world, "Distance & Angle");
}

#[then("Distance shows 2 mm and Angle shows 45 degrees")]
fn then_distance_2_angle_45(world: &mut ApplicationWorld) {
    let status = chamfer_status(world);
    assert_eq!(status.method, GuiSketchChamferMethod::DistanceAndAngle);
    assert!(status.distance.contains("2"));
    assert!(status.angle.contains("45"));
}

#[when("the user return to the single-distance method")]
fn when_return_single_distance(world: &mut ApplicationWorld) {
    click_chamfer_button(world, "Equal Distance");
}

#[then("the single Distance control is displayed")]
fn then_single_distance_displayed(world: &mut ApplicationWorld) {
    let status = chamfer_status(world);
    assert_eq!(status.method, GuiSketchChamferMethod::EqualDistance);
    let text = world.window_text(CHAMFER_WIN);
    assert!(text.contains("Distance"));
    assert!(!text.contains("Distance2"));
}

#[given("the upper-left rectangular junction is square")]
#[given("the rectangle has a square upper-left corner")]
fn given_upper_left_square(world: &mut ApplicationWorld) {
    assert!(diagonals(world).is_empty(), "expected square corners");
}

#[when("the user open Chamfer and retain single distance 2 mm")]
fn when_open_chamfer_single_2mm(world: &mut ApplicationWorld) {
    open_chamfer(world);
    click_chamfer_button(world, "Equal Distance");
    replace_chamfer_field(world, "Distance", "2 mm");
}

#[when("the user select the horizontal segment followed by the upper vertical segment")]
fn when_select_top_then_left(world: &mut ApplicationWorld) {
    click_edge(world, EdgeSide::Top);
    click_edge(world, EdgeSide::Left);
}

#[then("a diagonal and distance annotations appear immediately")]
fn then_diagonal_and_annotations(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 1, "expected 1 chamfer diagonal");
    assert!(
        annotations(world).len() >= 2,
        "expected distance annotations"
    );
}

#[then("the Chamfer dialog remains open")]
fn then_chamfer_remains_open(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(CHAMFER_WIN).is_some(),
        "expected 2D Chamfer dialog to remain open"
    );
}

#[when("the user click OK")]
fn when_click_ok(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Rectangular Pattern").is_some() {
        let at =
            diagnostics::pointer_pixels(world.run_in_window("Rectangular Pattern", "OK").center());
        world.click(at);
        world.pump(Vec::new());
        world.pump(Vec::new());
        return;
    }
    if world.state().sketch_circular_pattern.is_some() {
        let at = diagnostics::pointer_pixels(
            world
                .run_in_window("Circular Pattern###sketch-circular-pattern", "OK")
                .center(),
        );
        world.click(at);
        world.pump(Vec::new());
        return;
    }
    if world
        .state()
        .sketch_polygon
        .as_ref()
        .is_some_and(|p| p.range_warning.is_some())
    {
        let at = diagnostics::pointer_pixels(
            world
                .run_in_window("Expression Out of Range", "OK")
                .center(),
        );
        world.click(at);
        world.pump(Vec::new());
        return;
    }
    click_chamfer_button(world, "OK");
}

#[then("the dialog closes and the diagonal remains")]
fn then_dialog_closes_diagonal_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_none());
    assert_eq!(diagonals(world).len(), 1);
}

#[given(
    "the user creates and commits a 2 mm single-distance chamfer at the upper-left corner in this session"
)]
fn given_created_2mm_chamfer(world: &mut ApplicationWorld) {
    when_open_chamfer_single_2mm(world);
    when_select_top_then_left(world);
    click_chamfer_button(world, "OK");
    assert_eq!(diagonals(world).len(), 1);
}

#[when("the user undo the operation")]
fn when_undo(world: &mut ApplicationWorld) {
    undo(world);
}

#[then("the square junction and full vertical source return")]
fn then_square_junction_returns(world: &mut ApplicationWorld) {
    assert!(
        diagonals(world).is_empty(),
        "expected diagonal removed on undo"
    );
    assert!(
        annotations(world).is_empty(),
        "expected annotations removed on undo"
    );
}

#[when("the user redo the operation")]
fn when_redo(world: &mut ApplicationWorld) {
    redo(world);
}

#[then("the diagonal and annotations return")]
fn then_diagonal_and_annotations_return(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 1);
    assert!(annotations(world).len() >= 2);
}

#[given(
    "the user creates and accepts a distance-and-angle chamfer with Distance 2 mm and Angle 30 degrees in this session"
)]
fn given_created_distance_angle_chamfer(world: &mut ApplicationWorld) {
    open_chamfer(world);
    click_chamfer_button(world, "Distance & Angle");
    replace_chamfer_field(world, "Distance", "2 mm");
    replace_chamfer_field(world, "Angle", "30 deg");
    click_edge(world, EdgeSide::Top);
    click_edge(world, EdgeSide::Right);
    click_chamfer_button(world, "OK");
    assert_eq!(diagonals(world).len(), 1);
}

#[when("the user reopen Chamfer in the same session")]
#[when("the user reopen Chamfer")]
fn when_reopen_chamfer(world: &mut ApplicationWorld) {
    open_chamfer(world);
}

#[then("the distance-and-angle method shows Distance 2 mm and Angle 30 degrees")]
fn then_distance_2_angle_30(world: &mut ApplicationWorld) {
    let status = chamfer_status(world);
    assert_eq!(status.method, GuiSketchChamferMethod::DistanceAndAngle);
    assert!(status.distance.contains("2"));
    assert!(status.angle.contains("30"));
}

#[when("the user open Chamfer and press Escape before selection")]
fn when_open_chamfer_escape_before_select(world: &mut ApplicationWorld) {
    open_chamfer(world);
    world.escape();
}

#[then("the dialog closes without a visible corner change")]
fn then_dialog_closes_no_corner_change(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_none());
    assert!(diagonals(world).is_empty());
}

#[when("the user reopen Chamfer and choose two-distance mode")]
fn when_reopen_two_distance(world: &mut ApplicationWorld) {
    open_chamfer(world);
    click_chamfer_button(world, "Two Distances");
}

#[when("the user set Distance1 to 1 with Distance2 at 2 mm")]
fn when_set_d1_1_d2_2(world: &mut ApplicationWorld) {
    replace_chamfer_field(world, "Distance1", "1");
    replace_chamfer_field(world, "Distance2", "2 mm");
}

#[when("the user select only the top edge then press Escape")]
fn when_select_top_then_escape(world: &mut ApplicationWorld) {
    click_edge(world, EdgeSide::Top);
    world.escape();
}

#[then("the corner remains square")]
fn then_corner_remains_square(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_none());
    assert!(diagonals(world).is_empty());
}

#[then("two-distance mode and the values 1 and 2 are retained")]
fn then_two_distance_1_2_retained(world: &mut ApplicationWorld) {
    let status = chamfer_status(world);
    assert_eq!(status.method, GuiSketchChamferMethod::TwoDistances);
    assert!(status.distance1.contains("1"));
    assert!(status.distance2.contains("2"));
}

#[given("Chamfer is open in two-distance mode with values 1 and 2 mm")]
fn given_chamfer_two_distance_1_2(world: &mut ApplicationWorld) {
    open_chamfer(world);
    click_chamfer_button(world, "Two Distances");
    replace_chamfer_field(world, "Distance1", "1");
    replace_chamfer_field(world, "Distance2", "2 mm");
}

#[when("the user select the top edge first and left edge second")]
fn when_select_top_first_left_second(world: &mut ApplicationWorld) {
    click_edge(world, EdgeSide::Top);
    click_edge(world, EdgeSide::Left);
}

#[then("a diagonal replaces the upper-left corner immediately")]
fn then_diagonal_replaces_upper_left(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 1);
}

#[then("the diagonal and distance annotations remain")]
fn then_diagonal_and_distance_annotations_remain(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_none());
    assert_eq!(diagonals(world).len(), 1);
    assert!(annotations(world).len() >= 2);
}

#[when("the user measure the diagonal as a Curve")]
fn when_measure_diagonal(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry("Measure").is_some());
    let (a, b, _) = diagonals(world)[0];
    let pt = [a[0] + 0.25 * (b[0] - a[0]), a[1] + 0.25 * (b[1] - a[1])];
    let pixel = world.sketch_pixel_of(pt);
    hover(world, pixel);
    left_click(world, pixel);
}

#[then("its length is 2.236 mm")]
fn then_diagonal_length_2236(world: &mut ApplicationWorld) {
    world.expect_measure("2.236 mm");
}

#[when("the user also select the adjacent horizontal edge")]
fn when_select_adjacent_horizontal_in_measure(world: &mut ApplicationWorld) {
    click_edge_at(world, EdgeSide::Top, 0.25);
}

#[then("its length is 4.000 mm and the pair angle is 116.57 degrees")]
fn then_top_len_4_angle_11657(world: &mut ApplicationWorld) {
    world.expect_measure("4.000 mm");
    world.expect_measure("Angle 116.57 deg");
}

#[then("minimum distance is 0.000 mm and maximum distance is 5.385 mm")]
fn then_min_0_max_5385(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 0.000 mm");
    world.expect_measure("Maximum distance 5.385 mm");
}

#[when("the user close Measure and undo then redo")]
fn when_close_measure_undo_redo(world: &mut ApplicationWorld) {
    world.escape();
    assert!(diagnostics::window_geometry("Measure").is_none());
    undo(world);
    if !world.edited_geometry().lines().is_empty() {
        assert!(
            diagonals(world).is_empty(),
            "expected square corner on undo"
        );
    }
    redo(world);
}

#[then("the square and diagonal corner outlines appear respectively")]
fn then_diagonal_restored_after_redo(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 1);
}

#[then("the earlier upper-right fillet remains")]
fn then_upper_right_fillet_remains(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    assert_eq!(
        sketch.arcs().len(),
        1,
        "expected pre-existing upper-right arc"
    );
}

#[when("the user open Chamfer and select the distance-and-angle method")]
fn when_open_chamfer_distance_angle(world: &mut ApplicationWorld) {
    open_chamfer(world);
    click_chamfer_button(world, "Distance & Angle");
}

#[when("the user retain Distance 2 mm and enter Angle 30 one character at a time")]
fn when_retain_2mm_enter_angle_30(world: &mut ApplicationWorld) {
    replace_chamfer_field(world, "Distance", "2 mm");
    replace_chamfer_field(world, "Angle", "30");
}

#[when("the user select the top edge followed by the right edge")]
fn when_select_top_then_right(world: &mut ApplicationWorld) {
    click_edge(world, EdgeSide::Top);
    click_edge(world, EdgeSide::Right);
}

#[then("a diagonal replaces the upper-right corner immediately")]
fn then_diagonal_replaces_upper_right(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 1);
}

#[then("the Chamfer dialog remains open with distance and angle annotations visible")]
fn then_chamfer_open_with_distance_and_angle(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_some());
    let anns = annotations(world);
    assert!(anns.len() >= 2, "expected distance and angle annotations");
    assert!(
        anns.iter().any(|a| a.text.contains("30")),
        "expected 30 degree angle annotation in {:?}",
        anns.iter().map(|a| &a.text).collect::<Vec<_>>()
    );
}

#[when("the user press Escape with the point chooser visible")]
fn when_escape_with_point_chooser(world: &mut ApplicationWorld) {
    world.app().owner.show_chamfer_point_chooser();
    world.pump(Vec::new());
    assert!(chamfer_status(world).point_chooser_open);
    world.escape();
}

#[then("the chooser disappears and the Chamfer dialog remains visible")]
fn then_chooser_gone_dialog_visible(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_some());
    assert!(!chamfer_status(world).point_chooser_open);
}

#[then("the square corner is restored and the new annotations disappear")]
fn then_square_corner_and_annotations_gone(world: &mut ApplicationWorld) {
    assert!(diagonals(world).is_empty());
    assert!(annotations(world).is_empty());
}

#[given("Chamfer is open in single-distance mode")]
#[given("Chamfer is open in single-distance mode on the square lower-right corner")]
fn given_chamfer_single_mode(world: &mut ApplicationWorld) {
    open_chamfer(world);
    click_chamfer_button(world, "Equal Distance");
}

#[when("the user replace the distance with 0")]
fn when_replace_distance_0(world: &mut ApplicationWorld) {
    replace_chamfer_field(world, "Distance", "0");
}

#[then("the value is red")]
fn then_value_is_red(world: &mut ApplicationWorld) {
    if let Some(poly) = world.state().sketch_polygon.as_ref() {
        assert!(
            poly.sides_invalid,
            "expected polygon side count to be invalid/red"
        );
        return;
    }
    assert!(
        chamfer_status(world).distance_invalid,
        "expected distance 0 to be invalid/red"
    );
}

#[when("the user select the left and bottom source edges")]
fn when_select_left_and_bottom(world: &mut ApplicationWorld) {
    click_edge(world, EdgeSide::Left);
    click_edge(world, EdgeSide::Bottom);
}

#[then("a warning states The expression evaluates out of the expected range")]
fn then_range_warning_shown(world: &mut ApplicationWorld) {
    let msg = chamfer_status(world).warning.expect("expected warning");
    assert!(msg.contains("The expression evaluates out of the expected range"));
    let text = world.window_text(WARNING_WIN);
    assert!(text.contains("Theexpressionevaluatesoutoftheexpectedrange"));
}

#[then("no new diagonal is visible")]
fn then_no_new_diagonal(world: &mut ApplicationWorld) {
    assert!(diagonals(world).is_empty());
}

#[when("the user dismiss the warning")]
fn when_dismiss_warning(world: &mut ApplicationWorld) {
    let center = world.run_in_window(WARNING_WIN, "OK").center();
    left_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(chamfer_status(world).warning.is_none());
}

#[then("0 is selected in the distance field")]
fn then_zero_selected_in_distance(world: &mut ApplicationWorld) {
    assert_eq!(chamfer_status(world).distance.trim(), "0");
    assert!(world.text_is_selected("0"));
}

#[when("the user type 1 and select the edges again")]
fn when_type_1_and_reselect(world: &mut ApplicationWorld) {
    world.type_text("1");
    world.pump(Vec::new());
    click_edge(world, EdgeSide::Left);
    click_edge(world, EdgeSide::Bottom);
}

#[then("a diagonal replaces the corner")]
fn then_diagonal_replaces_corner(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 1);
}
