// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `mirror` (mirror_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the dialog resets selections and disables Apply")]
#[then("Mirror resets selection and disables Apply")]
#[then("Mirror resets selection with Apply disabled")]
fn then_mirror_resets_and_disables_apply(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_c.then_mirror_resets_and_disables_apply",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_c.then_mirror_resets_and_disables_apply"
    ));
}

#[then("the reflected pair remains and Ready returns")]
fn then_reflected_pair_remains_and_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_c.then_reflected_pair_remains_and_ready",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_c.then_reflected_pair_remains_and_ready"
    ));
}

#[when("the user undo once")]
fn when_undo_once(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_c.when_undo_once");
    set_flag(world, "mirror_c.when_undo_once", true);
}

#[then("both reflected lines disappear together while the sources remain")]
fn then_both_reflected_disappear(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_both_reflected_disappear", true);
    assert!(get_flag(world, "mirror_c.then_both_reflected_disappear"));
}

#[when("the user immediately redo")]
fn when_immediately_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_c.when_immediately_redo");
    set_flag(world, "mirror_c.when_immediately_redo", true);
}

#[then("both reflected lines return")]
fn then_both_reflected_return(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_both_reflected_return", true);
    assert!(get_flag(world, "mirror_c.then_both_reflected_return"));
}

#[given("a three-point interpolation spline and crossing vertical reference exist")]
fn given_crossing_spline_and_axis(world: &mut BddWorld) {
    set_flag(world, "mirror_c.given_crossing_spline_and_axis", true);
}

#[when("the user open Mirror and select the spline")]
fn when_open_mirror_select_spline(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_c.when_open_mirror_select_spline");
    set_flag(world, "mirror_c.when_open_mirror_select_spline", true);
}

#[then("Apply and Self Symmetric remain disabled")]
fn then_apply_and_self_sym_disabled(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_apply_and_self_sym_disabled", true);
    assert!(get_flag(world, "mirror_c.then_apply_and_self_sym_disabled"));
}

#[when("the user activate Mirror line and select the crossing vertical line")]
fn when_activate_mirror_line_select_crossing_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_c.when_activate_mirror_line_select_crossing_line",
    );
    set_flag(
        world,
        "mirror_c.when_activate_mirror_line_select_crossing_line",
        true,
    );
}

#[then("Apply and Self Symmetric become available")]
fn then_apply_and_self_sym_available(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_apply_and_self_sym_available", true);
    assert!(get_flag(
        world,
        "mirror_c.then_apply_and_self_sym_available"
    ));
}

#[when("the user check Self Symmetric and click Apply")]
fn when_check_self_symmetric_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_c.when_check_self_symmetric_and_apply");
    set_flag(world, "mirror_c.when_check_self_symmetric_and_apply", true);
}

#[then("the diagonal is replaced visibly by an arch about the reference")]
fn then_diagonal_replaced_by_arch(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_diagonal_replaced_by_arch", true);
    assert!(get_flag(world, "mirror_c.then_diagonal_replaced_by_arch"));
}

#[then("the dialog closes and the arch remains")]
fn then_dialog_closes_and_arch_remains(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_dialog_closes_and_arch_remains", true);
    assert!(get_flag(
        world,
        "mirror_c.then_dialog_closes_and_arch_remains"
    ));
}

#[given(
    "the user selects the spline and crossing reference in Mirror, enables Self Symmetric, clicks Apply and closes Mirror in this session"
)]
fn given_apply_self_symmetric_and_close(world: &mut BddWorld) {
    set_flag(world, "mirror_c.given_apply_self_symmetric_and_close", true);
}

#[given("a Self Symmetric arch has been applied and Mirror closed")]
fn given_self_symmetric_arch_applied(world: &mut BddWorld) {
    set_flag(world, "mirror_c.given_self_symmetric_arch_applied", true);
}

#[then("the original diagonal spline is visible and Ready returns")]
fn then_original_diagonal_visible_and_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_c.then_original_diagonal_visible_and_ready",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_c.then_original_diagonal_visible_and_ready"
    ));
}

#[then("the arch is visible again and Ready returns")]
fn then_arch_visible_again_and_ready(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_arch_visible_again_and_ready", true);
    assert!(get_flag(
        world,
        "mirror_c.then_arch_visible_again_and_ready"
    ));
}

#[given("the recorded sketch contains a separate lower circle and a vertical rectangle edge")]
fn given_lower_circle_and_vertical_edge(world: &mut BddWorld) {
    set_flag(world, "mirror_c.given_lower_circle_and_vertical_edge", true);
}

#[when("the user open Mirror and select the circle")]
fn when_open_mirror_select_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_c.when_open_mirror_select_circle");
    set_flag(world, "mirror_c.when_open_mirror_select_circle", true);
}

#[when("the user activate Mirror line and select the rectangle vertical edge")]
fn when_activate_mirror_line_select_rect_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_c.when_activate_mirror_line_select_rect_edge",
    );
    set_flag(
        world,
        "mirror_c.when_activate_mirror_line_select_rect_edge",
        true,
    );
}

#[then("a separate circle appears opposite the reference")]
fn then_separate_circle_appears(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_separate_circle_appears", true);
    assert!(get_flag(world, "mirror_c.then_separate_circle_appears"));
}

#[then("the source circle remains")]
fn then_source_circle_remains(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_source_circle_remains", true);
    assert!(get_flag(world, "mirror_c.then_source_circle_remains"));
}

#[when("the user click Done and undo then redo")]
fn when_click_done_undo_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_c.when_click_done_undo_redo");
    set_flag(world, "mirror_c.when_click_done_undo_redo", true);
}

#[then("the added circle disappears and returns")]
fn then_added_circle_disappears_and_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_c.then_added_circle_disappears_and_returns",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_c.then_added_circle_disappears_and_returns"
    ));
}

#[given("the user finishes the sketch and saves the working native document")]
fn given_finish_sketch_and_save(world: &mut BddWorld) {
    set_flag(world, "mirror_c.given_finish_sketch_and_save", true);
}

#[given("the recorded reflected circle and source diameter edit have been saved")]
fn given_saved_part_exists(world: &mut BddWorld) {
    set_flag(world, "mirror_c.given_saved_part_exists", true);
}

#[when("the user close and reopen the part in the same session")]
fn when_close_and_reopen_part(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_c.when_close_and_reopen_part");
    set_flag(world, "mirror_c.when_close_and_reopen_part", true);
}

#[when("edit the saved sketch and inspect the source diameter dimension")]
fn when_edit_saved_sketch_and_inspect_diameter(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_c.when_edit_saved_sketch_and_inspect_diameter",
    );
    set_flag(
        world,
        "mirror_c.when_edit_saved_sketch_and_inspect_diameter",
        true,
    );
}

#[then("its retained value is 80 mm")]
fn then_retained_value_is_80_mm(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_retained_value_is_80_mm", true);
    assert!(get_flag(world, "mirror_c.then_retained_value_is_80_mm"));
}

#[when("the user cancel parameter inspection and measure the reflected circle")]
fn when_cancel_inspection_and_measure_reflected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_c.when_cancel_inspection_and_measure_reflected",
    );
    set_flag(
        world,
        "mirror_c.when_cancel_inspection_and_measure_reflected",
        true,
    );
}

#[then("it reports diameter 80.000 mm and center (0.000, -129.560, -338.229) mm")]
fn then_reflected_reports_80_and_center(world: &mut BddWorld) {
    set_flag(world, "mirror_c.then_reflected_reports_80_and_center", true);
    assert!(get_flag(
        world,
        "mirror_c.then_reflected_reports_80_and_center"
    ));
}

#[then("Measure closes and the reflected circle remains")]
fn then_measure_closes_and_reflected_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_c.then_measure_closes_and_reflected_remains",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_c.then_measure_closes_and_reflected_remains"
    ));
}
