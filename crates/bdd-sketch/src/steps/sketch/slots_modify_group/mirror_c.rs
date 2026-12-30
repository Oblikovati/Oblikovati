// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `mirror` (mirror_c) Cucumber steps (#4306).

use super::{common, mirror_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::{measure_tool, shared_asserts, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the dialog resets selections and disables Apply")]
#[then("Mirror resets selection and disables Apply")]
#[then("Mirror resets selection with Apply disabled")]
fn then_mirror_resets_and_disables_apply(world: &mut BddWorld) {
    mirror_tool::is_reset(world);
}

#[then("the reflected pair remains and Ready returns")]
fn then_reflected_pair_remains_and_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::has_new(world, "line", 2);
}

#[when("the user undo once")]
fn when_undo_once(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("both reflected lines disappear together while the sources remain")]
fn then_both_reflected_disappear(world: &mut BddWorld) {
    trace::went_away(world);
    expect::sketch_has(world, "line", 6);
}

#[when("the user immediately redo")]
fn when_immediately_redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("both reflected lines return")]
fn then_both_reflected_return(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given("a three-point interpolation spline and crossing vertical reference exist")]
fn given_crossing_spline_and_axis(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
    let _ = mirror_tool::spline_and_axis(world);
}

#[when("the user open Mirror and select the spline")]
fn when_open_mirror_select_spline(world: &mut BddWorld) {
    let [spline, _] = mirror_tool::spline_and_axis(world);
    mirror_tool::select(world, &[spline]);
}

#[then("Apply and Self Symmetric remain disabled")]
fn then_apply_and_self_sym_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply", "Self Symmetric"], false);
}

#[when("the user activate Mirror line and select the crossing vertical line")]
fn when_activate_mirror_line_select_crossing_line(world: &mut BddWorld) {
    let [_, axis] = mirror_tool::spline_and_axis(world);
    pick::click(world, axis);
}

#[then("Apply and Self Symmetric become available")]
fn then_apply_and_self_sym_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply", "Self Symmetric"], true);
}

#[when("the user check Self Symmetric and click Apply")]
fn when_check_self_symmetric_and_apply(world: &mut BddWorld) {
    common::click_ui(world, "Self Symmetric");
    expect::widget_checked(world, &["Self Symmetric"], true);
    common::click_ui(world, "Apply");
}

#[then("the diagonal is replaced visibly by an arch about the reference")]
fn then_diagonal_replaced_by_arch(world: &mut BddWorld) {
    trace::is_changed(world);
    shared_asserts::assert_open_spline_present(world);
}

#[then("the dialog closes and the arch remains")]
fn then_dialog_closes_and_arch_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror"], false);
    trace::is_changed(world);
}

#[given(
    "the user selects the spline and crossing reference in Mirror, enables Self Symmetric, clicks Apply and closes Mirror in this session"
)]
fn given_apply_self_symmetric_and_close(world: &mut BddWorld) {
    let targets = mirror_tool::spline_and_axis(world);
    mirror_tool::select(world, &targets);
    common::click_ui(world, "Self Symmetric");
    mirror_tool::apply_and_close(world);
}

#[given("a Self Symmetric arch has been applied and Mirror closed")]
fn given_self_symmetric_arch_applied(world: &mut BddWorld) {
    trace::is_changed(world);
    expect::panel_open(world, &["Mirror"], false);
}

#[then("the original diagonal spline is visible and Ready returns")]
fn then_original_diagonal_visible_and_ready(world: &mut BddWorld) {
    trace::is_reverted(world);
    expect::status(world, &["Ready"]);
}

#[then("the arch is visible again and Ready returns")]
fn then_arch_visible_again_and_ready(world: &mut BddWorld) {
    trace::came_back(world);
    expect::status(world, &["Ready"]);
}

#[given("the recorded sketch contains a separate lower circle and a vertical rectangle edge")]
fn given_lower_circle_and_vertical_edge(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
    expect::sketch_has(world, "line", 5);
}

#[when("the user open Mirror and select the circle")]
fn when_open_mirror_select_circle(world: &mut BddWorld) {
    mirror_tool::select(world, &[Target::CirclePerimeter]);
}

#[when("the user activate Mirror line and select the rectangle vertical edge")]
fn when_activate_mirror_line_select_rect_edge(world: &mut BddWorld) {
    let edge = mirror_tool::edge(world);
    pick::click(world, edge);
}

#[then("a separate circle appears opposite the reference")]
fn then_separate_circle_appears(world: &mut BddWorld) {
    trace::has_new(world, "circle", 1);
    let [source, copy] = [0, 1].map(|number| mirror_tool::center(world, number)[1]);
    let [[_, edge], _] = line_tool::ends(world, 1);
    assert!(
        (source + copy - 2.0 * edge).abs() < 1.0e-3, // tol:test
        "circle: expected it opposite the edge at {edge} cm, got {copy} cm for {source} cm"
    );
}

#[then("the source circle remains")]
fn then_source_circle_remains(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 2);
    trace::has_new(world, "circle", 1);
}

#[when("the user click Done and undo then redo")]
fn when_click_done_undo_redo(world: &mut BddWorld) {
    round_tool::leave(world);
    common::undo_step(world);
    trace::went_away(world);
    common::redo_step(world);
}

#[then("the added circle disappears and returns")]
fn then_added_circle_disappears_and_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given("the user finishes the sketch and saves the working native document")]
fn given_finish_sketch_and_save(world: &mut BddWorld) {
    common::finish_and_save(world);
}

#[given("the recorded reflected circle and source diameter edit have been saved")]
fn given_saved_part_exists(world: &mut BddWorld) {
    // The save itself waits until no document has an unsaved change.
    expect::text_absent(world, &["Finish Sketch"]);
}

#[when("the user close and reopen the part in the same session")]
fn when_close_and_reopen_part(world: &mut BddWorld) {
    common::close_and_reopen(world, "Sketch1");
}

#[when("edit the saved sketch and inspect the source diameter dimension")]
fn when_edit_saved_sketch_and_inspect_diameter(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    round_tool::reopen(world, "80");
}

#[then("its retained value is 80 mm")]
fn then_retained_value_is_80_mm(world: &mut BddWorld) {
    expect::field_value(world, "Value", "80 mm");
    mirror_tool::circles_are(world, "80", 80.0);
}

#[when("the user cancel parameter inspection and measure the reflected circle")]
fn when_cancel_inspection_and_measure_reflected(world: &mut BddWorld) {
    round_tool::leave(world);
    pick::look_at_sketch(world);
    let rim = mirror_tool::rim(world, 1);
    measure_tool::select(world, &[rim]);
}

#[then("it reports diameter 80.000 mm and center (0.000, -129.560, -338.229) mm")]
fn then_reflected_reports_80_and_center(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 80.000 mm"]);
    measure_tool::reports_parts(world, &["0.000, -129.560, -338.229"]);
}

#[then("Measure closes and the reflected circle remains")]
fn then_measure_closes_and_reflected_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Measure"], false);
    expect::sketch_has(world, "circle", 2);
}
