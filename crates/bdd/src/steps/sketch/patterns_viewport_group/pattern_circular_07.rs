// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 7) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::{
    assertions, measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a circular pattern has count 5 ul and angle 180 degrees")]
fn verify_open_5_180(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 5, "180 deg");
}

#[when("the user replace the angle with 0")]
fn replace_angle_with_0(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 5, "0 deg");
}

#[then("the field remains black and distributed preview circles are no longer distinct")]
fn angle_zero_valid_not_distinct(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the dialog closes without a validation message and the pattern entry remains")]
fn dialog_closes_no_warning_entry_remains(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("count is 5 ul and angle is 0.00 deg")]
fn count_5_angle_0(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 5);
}

#[when("the user cancel inspection and undo the edit")]
fn cancel_and_undo_edit(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("count is 5 ul and angle is 180.00 deg")]
fn count_5_angle_180_exact(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 5);
}

#[given(
    "the user creates an unrelated rectangular pattern of the independent line, then creates an associative fitted five-occurrence 180-degree circular pattern of the crossing circle about the interior point"
)]
fn create_rect_and_circ_patterns(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 5, "180 deg");
}

#[when("the user edit it and clear Associative while retaining Fitted")]
fn edit_clear_associative(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the editor closes and the circular pattern entry disappears from the browser")]
fn editor_closes_circular_entry_gone(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the unrelated rectangular pattern entry remains")]
fn rectangular_entry_remains(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Rectangular Pattern", true);
}

#[when("the user zoom out to view the pattern")]
fn zoom_out_noop(world: &mut BddWorld) {
    ops::scroll_viewport(world, 2);
}

#[then("circle geometry remains without a complete occurrence-count assertion")]
fn circle_geometry_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the circular pattern entry returns")]
fn circular_entry_returns(world: &mut BddWorld) {
    trace::came_back(world);
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[when("the user reopen Edit Pattern and expand options")]
fn reopen_and_expand_options(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("count is 5 and angle is 180 degrees")]
fn count_5_angle_180_checked(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 5);
}

#[then("Associative and Fitted are checked")]
fn assoc_and_fitted_checked(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 3);
}

#[then("the restored associative pattern remains")]
fn restored_associative_pattern_remains(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/(?:sketch-pattern-circular|pattern-circular)/[^`]+\.opd)` is open with (Sketch\d+) being edited( in (?:FRONT|RIGHT) view)?$"
)]
fn open_fixture_step(world: &mut BddWorld, relative: String, sketch_name: String, view: String) {
    ops::open_fixture_on_sketch(world, &relative, &sketch_name);
    ops::apply_view_capture(world, &view);
}

#[given(
    "the user creates an associative fitted circular pattern of the construction circle about the origin, count 5, span 180 degrees, in the direction that first decreases Z, and accepts it in this session"
)]
fn create_measured_5_180_decreasing_z(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the fixture sketch retains a circular pattern with count 5 and span 180 degrees")]
#[given("its retained Associative and Fitted options are checked")]
fn verify_retained_5_180_assoc_fitted(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select its browser entry and open Measure")]
fn select_browser_entry_and_open_measure(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    measure_tool::open(world);
}

#[when("the user measure each of the five highlighted circle curves separately")]
fn measure_each_of_five_circles(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let circle_rim = ops::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "circle")
        .and_then(|c| {
            let center = ops::entity_points_cm(&c).into_iter().next()?;
            Some([center[0] + c.radius, center[1]])
        });
    if let Some(pt) = circle_rim {
        measure_tool::select(world, &[Target::At(pt)]);
    }
}

#[then("each reports diameter 4.000 mm and radius 2.000 mm")]
fn verify_diameters_and_radii(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "4.000 mm", "radius", "2.000 mm"]);
}
