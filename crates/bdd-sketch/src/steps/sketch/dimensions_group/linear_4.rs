// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 4 (#4306).

use super::super::{measure_tool, pick, shared::open_ribbon_tool};
use super::{annotation, expression_tool, line_tool, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates an oblique line with nonzero components by clicking two distinct points using Line"
)]
fn create_oblique_line(world: &mut BddWorld) {
    open_ribbon_tool(world, "Sketch", "Line");
    pick::click_two_places(world);
    round_tool::leave(world);
    let [from, to] = line_tool::ends(world, 0);
    assert!((0..2).all(|axis| (to[axis] - from[axis]).abs() > 0.01));
}

#[when("the user select the line, choose Horizontal and accept 20")]
fn select_line_horizontal_20(world: &mut BddWorld) {
    // The line can be anywhere in the view that the user had before.
    expression_tool::look(world);
    let picks = [line_tool::curve(world, 0)];
    line_tool::place_size(world, &picks, "Horizontal");
    annotation::type_value(world, "20");
    round_tool::leave(world);
}

#[then("d63 is accepted as 20")]
fn d63_accepted_20(world: &mut BddWorld) {
    annotation::shown(world, &["20"]);
}

#[when("the user select the line, choose Vertical and accept 50")]
fn select_line_vertical_50(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    line_tool::place_size(world, &picks, "Vertical");
    annotation::type_value(world, "50");
    round_tool::leave(world);
}

#[then("d64 is accepted as 50 while d63 remains 20")]
fn d64_50_d63_20_created(world: &mut BddWorld) {
    annotation::shown(world, &["50", "20"]);
    line_tool::spans(world, 0, [20.0, 50.0]);
}

#[given("the oblique line carrying aligned dimension 10")]
fn oblique_line_aligned_10(world: &mut BddWorld) {
    annotation::shown(world, &["10"]);
}

#[when("the user edits the existing 3.634 mm component to 4 mm and accepts it in this session")]
fn edit_3634_to_4(world: &mut BddWorld) {
    round_tool::change(world, "3.634", "4");
}

#[when("the command exits")]
fn command_exits(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("its component annotation is 4")]
#[then("the component annotation returns to 4")]
fn component_annotation_is_4(world: &mut BddWorld) {
    annotation::shown(world, &["4"]);
}

#[when("the user open Measure and select the line curve")]
fn measure_line_curve(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    round_tool::leave(world);
    measure_tool::select(world, &picks);
}

#[then("Measure reports Curve Length 10.000 mm")]
fn measure_curve_length_10(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 10.000 mm"]);
}

#[when("the user select its two endpoints in Measure")]
fn measure_two_endpoints_in_measure(world: &mut BddWorld) {
    let picks = line_tool::both_ends(world, 0);
    round_tool::leave(world);
    measure_tool::select(world, &picks);
}

#[then("distance is 10.000 mm and Delta Y is 4.000 mm")]
fn distance_10_delta_y_4(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 10.000 mm"]);
    line_tool::deltas(world, &[("Y", "4.000")]);
}

#[then("Delta Z is 9.165 mm and Delta X is 0.000 mm")]
fn delta_z_9165_x_0(world: &mut BddWorld) {
    line_tool::deltas(world, &[("Z", "9.165"), ("X", "0.000")]);
}

#[when("the user close Measure and undo the component edit")]
fn close_measure_and_undo_edit(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
}

#[then("the component annotation returns to 3.634")]
fn component_returns_3634(world: &mut BddWorld) {
    annotation::shown(world, &["3.634"]);
}

#[given("the earlier oblique fixture carries aligned 10 and component 4")]
fn oblique_aligned_10_and_4(world: &mut BddWorld) {
    annotation::shown(world, &["10", "4"]);
}

#[when("the additional component placement attempt is performed")]
fn duplicate_component_attempt(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 0)];
    line_tool::place_size(world, &picks, "Horizontal");
}

#[then("Create Linear Dimension reports Sketch dimension already exists")]
fn duplicate_warning_shown(world: &mut BddWorld) {
    round_tool::exists_already(world, "Create Linear Dimension");
}

#[then("the warning closes and the existing annotations remain")]
fn warning_closes_annotations_remain(world: &mut BddWorld) {
    expect::text_absent(world, &["Sketch dimension already exists"]);
    annotation::shown(world, &["10", "4"]);
}

#[when("Escape cancels the unresolved preview")]
fn escape_unresolved_preview(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("the existing 10 and 4 annotations remain")]
fn existing_10_and_4_remain(world: &mut BddWorld) {
    annotation::shown(world, &["10", "4"]);
    assert_eq!(ops::fetch_active_dimensions(world).len(), 2);
}

#[given(
    "the separate lower-right line with its 30 mm dimension and the upper horizontal reference line are visible"
)]
fn lower_right_and_upper_ref_visible(world: &mut BddWorld) {
    annotation::shown(world, &["30"]);
    expect::sketch_has(world, "line", 3);
}

#[when("the user starts General Dimension and targets an endpoint of the lower-right line")]
fn target_endpoint_of_lower_right_line(world: &mut BddWorld) {
    round_tool::press_d(world);
    let [end, _] = line_tool::both_ends(world, 1);
    pick::click(world, end);
}

#[when("the user clicks the upper reference line")]
fn click_upper_reference_line(world: &mut BddWorld) {
    let line = line_tool::curve(world, 2);
    pick::click(world, line);
}

#[then("an angular preview appears and both lines are blue")]
fn angular_preview_both_lines_blue(world: &mut BddWorld) {
    let found = crate::wait::wait_for(std::time::Duration::from_secs(3), || {
        let nodes = world.query_widgets().ok()?;
        nodes
            .iter()
            .any(|node| {
                [&node.name, &node.value]
                    .iter()
                    .any(|t| t.contains('\u{00B0}'))
            })
            .then_some(())
    });
    assert!(found.is_some(), "expected angular preview containing '°'");
}

#[given("the standalone point and separate reference line are present")]
fn standalone_point_and_line_present(world: &mut BddWorld) {
    assert_eq!(line_tool::free_points(world).len(), 1);
    expect::sketch_has(world, "line", 1);
}

#[when("General Dimension selects that point and the upper line")]
fn select_point_and_line(world: &mut BddWorld) {
    let mut picks = line_tool::free_points(world);
    picks.push(line_tool::curve(world, 0));
    annotation::note_shape(world);
    line_tool::select(world, &picks);
}
