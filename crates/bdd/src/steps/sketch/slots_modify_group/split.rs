// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `split` (split) Cucumber steps (#4306).

use super::{common, split_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{angle_tool, line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::distance;
use crate::steps::sketch::{curve_format, measure_tool, trace, view_colors, widget_state};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^the user opens `fixtures/cad/split/(crossing-arc|short-line-target-candidate|circle|circle-diameter-line|upper-semicircle)\.opd` and edits Sketch1$"
)]
fn open_named_split_fixture(world: &mut BddWorld, name: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/split/{}.opd", name));
}

#[given(
    "the user opens `fixtures/cad/split/long-line-right-candidate.opd` and edits Sketch1 in RIGHT view"
)]
fn open_long_line_right_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/split/long-line-right-candidate.opd");
}

#[given("a fixed point marks the line interior 2.623 mm from its left endpoint")]
fn verify_fixed_point_marks_line_interior(world: &mut BddWorld) {
    let points = line_tool::free_points(world);
    let ends = line_tool::ends(world, 0);
    let at = |point: &Target| match point {
        Target::At(at) => *at,
        other => panic!("point: expected a place, got {other:?}"),
    };
    let gaps: Vec<f64> = points
        .iter()
        .map(|it| distance(ends[0], at(it)) * 10.0)
        .collect();
    assert!(
        gaps.iter().any(|gap| (gap - 2.623).abs() < 5.0e-4),
        "point: expected 2.623 mm from the left end {ends:?}, got {gaps:?}"
    );
}

#[given("the circle has radius 2.553 mm and center X 14.568 Y -4.085 Z 0.000 mm")]
fn verify_circle_radius_and_center(world: &mut BddWorld) {
    round_tool::has_radius(world, "circle", 2.553);
    let Target::At(top) = split_tool::round_side(world, 0.0) else {
        panic!("circle: expected a place for its center");
    };
    let center = top.map(|part| part * 10.0);
    let is_there = distance(center, [14.568, -4.085]) < 1.0e-3; // tol:test
    assert!(
        is_there,
        "center: expected (14.568, -4.085) mm, got {center:?}"
    );
}

#[given("the horizontal line passes through its center")]
fn verify_horizontal_line_through_center(world: &mut BddWorld) {
    let Target::At(center) = split_tool::round_side(world, 0.0) else {
        panic!("circle: expected a place for its center");
    };
    let [from, to] = line_tool::ends(world, 0);
    let is_level = [from, to]
        .iter()
        .all(|end| (end[1] - center[1]).abs() < 1.0e-6); // tol:test
    let is_across = (from[0] - center[0]) * (to[0] - center[0]) < 0.0;
    assert!(
        is_level && is_across,
        "line: expected it level through {center:?}, got {from:?} to {to:?}"
    );
}

#[given(
    "the user invokes Split, selects the upper circular portion and exits Split in this session"
)]
fn invoke_split_upper_circle_and_exit(world: &mut BddWorld) {
    let upper = split_tool::round_side(world, 1.0);
    split_tool::select(world, upper);
    round_tool::leave(world);
}

#[given("the circle is divided into two semicircular curves")]
fn verify_circle_divided_into_two_semicircles(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 2);
    expect::sketch_has(world, "circle", 0);
}

#[when("the user invokes Split and selects the line portion between the arc intersections")]
fn invoke_split_and_select_line_between_arc(world: &mut BddWorld) {
    let ends = line_tool::ends(world, 0);
    let middle = [0, 1].map(|axis| (ends[0][axis] + ends[1][axis]) / 2.0);
    split_tool::select(world, Target::At(middle));
}

#[when("the user invokes Split and opens the sketch context menu")]
fn invoke_split_and_open_menu(world: &mut BddWorld) {
    split_tool::open(world);
    let place = pick::clear_place(world, view_colors::middle(world));
    world.right_click_at(place).expect("right-click the view");
    expect::menu_open(world, true);
}

#[when("the user chooses Cancel [ESC] before selecting a curve")]
fn choose_cancel_esc_from_split_menu(world: &mut BddWorld) {
    curve_format::choose_row(world, "Cancel");
}

#[when("the user invokes Split and selects the line interior at the marked point")]
fn invoke_split_and_select_at_marked_point(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let entities = common::active_sketch_entities(world);
    let before = entities.iter().filter(|e| e.kind == "line").count();
    let marked = entities
        .iter()
        .find(|e| e.kind == "point")
        .and_then(|e| common::entity_points_cm(e).into_iter().next())
        .expect("expected marked point in split fixture");
    let line_pts = entities
        .iter()
        .find(|e| e.kind == "line")
        .map(common::entity_points_cm)
        .expect("expected line in split fixture");
    let target = [
        (line_pts[0][0] + marked[0]) * 0.5,
        (line_pts[0][1] + marked[1]) * 0.5,
    ];
    common::invoke_tool(world, "Sketch.Split");
    pick::click(world, Target::At(target));
    let _ = crate::wait::wait_for(std::time::Duration::from_secs(2), || {
        let now = common::active_sketch_entities(world)
            .iter()
            .filter(|e| e.kind == "line")
            .count();
        (now > before).then_some(())
    });
}

#[when("the user presses Escape and measures the two selectable portions")]
fn escape_and_measure_two_portions(world: &mut BddWorld) {
    crate::steps::sketch::dimensions_group::round_tool::leave(world);
    pick::look_at_sketch(world);
    let lines = crate::steps::sketch::dimensions_group::angle_tool::both_lines(world);
    measure_tool::select(world, &lines);
}

#[when("the user closes Measure, undoes Split and measures the line again")]
fn close_measure_undo_and_measure_line(world: &mut BddWorld) {
    split_tool::step_history(world, false);
    let line = line_tool::curve(world, 0);
    measure_tool::select(world, &[line]);
}

#[when("the user closes Measure, redoes Split and measures both portions again")]
fn close_measure_redo_and_measure_both(world: &mut BddWorld) {
    split_tool::step_history(world, true);
    let lines = angle_tool::both_lines(world);
    measure_tool::select(world, &lines);
}

#[when("the user invokes Split and selects the circle's upper edge")]
#[when("the user invokes Split and selects the upper circular portion")]
fn invoke_split_and_select_upper_circle(world: &mut BddWorld) {
    let upper = split_tool::round_side(world, 1.0);
    split_tool::select(world, upper);
}

#[when("the user presses Escape and measures the upper and lower curved portions separately")]
fn escape_and_measure_upper_and_lower_arcs(world: &mut BddWorld) {
    let lower = split_tool::round_side(world, -1.0);
    split_tool::leave_and_measure(world, lower);
    each_semicircle_measures_radius_length_sweep(world);
    both_centers_match(world);
    let upper = split_tool::round_side(world, 1.0);
    measure_tool::select(world, &[upper]);
}

#[when("the user undoes Split and measures the circle")]
fn undo_split_and_measure_circle(world: &mut BddWorld) {
    split_tool::step_history(world, false);
    let upper = split_tool::round_side(world, 1.0);
    measure_tool::select(world, &[upper]);
}

#[when("the user closes Measure, redoes Split and measures the upper semicircle")]
fn close_measure_redo_and_measure_upper_semicircle(world: &mut BddWorld) {
    split_tool::step_history(world, true);
    let upper = split_tool::round_side(world, 1.0);
    measure_tool::select(world, &[upper]);
}

#[when("the user invokes Split and selects near the curve's midpoint")]
fn invoke_split_and_select_semicircle_midpoint(world: &mut BddWorld) {
    let middle = split_tool::round_side(world, 1.0);
    split_tool::select(world, middle);
}

#[when("the user presses Escape and measures the upper-left curved edge")]
fn escape_and_measure_upper_left_arc(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    pick::look_at_sketch(world);
    let arc = common::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "arc")
        .expect("expected an arc in the active sketch");
    let pts = common::entity_points_cm(&arc);
    let center = pts[0];
    let pt = [
        center[0] - arc.radius * std::f64::consts::FRAC_1_SQRT_2,
        center[1] + arc.radius * std::f64::consts::FRAC_1_SQRT_2,
    ];
    measure_tool::select(world, &[Target::At(pt)]);
}

#[when("the user invokes Split and targets its right endpoint")]
fn invoke_split_and_target_right_endpoint(world: &mut BddWorld) {
    let ends = line_tool::ends(world, 0).into_iter();
    let right = ends.max_by(|a, b| a[0].total_cmp(&b[0]));
    split_tool::select(world, Target::At(right.expect("an end of the line")));
}

#[when("the user exits Split and measures the left curve portion")]
fn exit_split_and_measure_left_portion(world: &mut BddWorld) {
    round_tool::leave(world);
    let left = split_tool::left_line(world);
    measure_tool::select(world, &[left]);
}

#[then("intersection markers appear and the overall line outline remains visible")]
fn intersection_markers_appear_and_line_visible(world: &mut BddWorld) {
    widget_state::label_count(world, "Intersection", 2);
}

#[then("the command continues to request a curve to split")]
#[then("the Split selection prompt remains active")]
fn split_prompt_remains_active(world: &mut BddWorld) {
    expect::panel_open(world, &["Split"], true);
    expect::status(world, &["Split"]);
}

#[then("Split is checked and Cancel [ESC] is available")]
fn split_checked_and_cancel_available(world: &mut BddWorld) {
    expect::widget_checked(world, &["Split"], true);
    expect::menu_open(world, true);
    curve_format::row_is_offered(world, "Cancel");
}

#[then("Split continues to request a curve and no error dialog appears")]
fn split_continues_without_error(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Split"]);
}

#[then("their lengths are 2.623 mm and 3.344 mm")]
fn line_portions_measure_2_623_and_3_344(world: &mut BddWorld) {
    expect::text_shown(world, &["2.623 mm", "3.344 mm"]);
}

#[then("their minimum distance is 0.000 mm and their angle is 0.00 degrees")]
fn line_portions_distance_and_angle(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000 mm"]);
    expect::text_shown(world, &["angle", "0.00"]);
}

#[then("one curve spans the former portions and measures 5.967 mm")]
fn one_curve_measures_5_967(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["5.967 mm"]);
    trace::is_reverted(world);
}

#[then("no visible shape change or error dialog appears")]
fn no_shape_change_or_error(world: &mut BddWorld) {
    trace::is_unchanged(world);
    expect::no_dialog_except(world, &["Split"]);
}

#[then("the circle outline remains visible")]
fn circle_outline_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[then("two intersection markers appear")]
fn two_intersection_markers_appear(world: &mut BddWorld) {
    expect::status(world, &["Split"]);
    widget_state::label_count(world, "Intersection", 2);
}

#[then("the full circular outline remains visible")]
fn full_circular_outline_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 2);
}

#[then("each curve has radius 2.553 mm, length 8.021 mm and sweep 180 degrees")]
fn each_semicircle_measures_radius_length_sweep(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["2.553 mm", "8.021 mm", "180.00"]);
}

#[then("both centers are X 14.568 Y -4.085 Z 0.000 mm")]
fn both_centers_match(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["14.568, -4.085, 0.000"]);
}

#[then("one full-circle curve measures 16.043 mm and 360 degrees")]
fn full_circle_measures_16_043_and_360(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
    measure_tool::reports_parts(world, &["16.043 mm", "360.00"]);
}

#[then("the upper semicircle highlights separately and measures 8.021 mm and 180 degrees")]
fn upper_semicircle_measures_8_021_and_180(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["8.021 mm", "180.00"]);
}

#[then("its displayed radius and center match the full circle")]
fn displayed_radius_and_center_match(world: &mut BddWorld) {
    each_semicircle_measures_radius_length_sweep(world);
    both_centers_match(world);
}

#[then("the entire semicircle highlights as one curve")]
fn entire_semicircle_is_one_curve(world: &mut BddWorld) {
    expect::selected(world, 1);
    expect::sketch_has(world, "arc", 1);
}

#[then("Measure reports length 8.021 mm and sweep 180 degrees")]
fn measure_reports_8_021_and_180(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["8.021 mm", "180.00"]);
}

#[then("an interior marker appears while the line outline remains visible")]
fn interior_marker_appears_and_line_visible(world: &mut BddWorld) {
    widget_state::label_count(world, "Intersection", 1);
    expect::sketch_has(world, "line", 2);
}

#[then("only that portion highlights and measures 103.602 mm")]
fn left_portion_measures_103_602(world: &mut BddWorld) {
    expect::selected(world, 1);
    measure_tool::reports_parts(world, &["103.602 mm"]);
}

#[then("the entire line highlights and measures 206.514 mm")]
fn entire_line_measures_206_514(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
    measure_tool::reports_parts(world, &["206.514 mm"]);
}
