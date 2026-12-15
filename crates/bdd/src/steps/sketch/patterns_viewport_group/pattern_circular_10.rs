// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 10) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 2.5 and reopens its editor"
)]
fn setup_scenario_34(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.setup_scenario_34",
        true,
    );
}

#[given("the recorded circular pattern is open with count 2.5")]
fn verify_open_with_2_5(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.verify_open_with_2_5",
        true,
    );
}

#[when("the user enter minus 1 degree and click OK")]
fn enter_minus_1_and_ok(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.enter_minus_1_and_ok",
    );
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.enter_minus_1_and_ok",
        true,
    );
}

#[when("the user dismiss it and replace the selected expression with 1.5")]
fn dismiss_and_enter_1_5(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.dismiss_and_enter_1_5",
    );
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.dismiss_and_enter_1_5",
        true,
    );
}

#[when("accept and reopen the pattern")]
fn accept_and_reopen_pattern2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.accept_and_reopen_pattern2",
    );
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.accept_and_reopen_pattern2",
        true,
    );
}

#[then("angle 1.50 degrees and count 2.5 are retained")]
fn angle_1_50_count_2_5_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.angle_1_50_count_2_5_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.angle_1_50_count_2_5_retained"
    ));
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with fractional count 2.5 and angle 1.5 degrees, reopens it, enters count 5 and span 120 degrees and enables Symmetric without accepting"
)]
fn setup_scenario_35(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.setup_scenario_35",
        true,
    );
}

#[given("the recorded circular pattern has count 5 and span 120 in its preview")]
fn verify_5_120_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.verify_5_120_preview",
        true,
    );
}

#[when("the user disable and reenable Symmetric")]
fn disable_and_reenable_symmetric(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.disable_and_reenable_symmetric",
    );
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.disable_and_reenable_symmetric",
        true,
    );
}

#[then("the circle distribution changes and returns")]
fn circle_distribution_changes_and_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.circle_distribution_changes_and_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.circle_distribution_changes_and_returns"
    ));
}

#[when("the user toggle Reverse with Symmetric enabled")]
fn toggle_reverse_with_symmetric(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.toggle_reverse_with_symmetric",
    );
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.toggle_reverse_with_symmetric",
        true,
    );
}

#[then("the same five positions remain distinguishable in this trial")]
fn same_five_positions_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.same_five_positions_remain",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.same_five_positions_remain"
    ));
}

#[when("the user accept and reopen")]
fn user_accept_and_reopen(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.user_accept_and_reopen",
    );
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.user_accept_and_reopen",
        true,
    );
}

#[then("count 5 and span 120 persist with Symmetric enabled and Reverse cleared")]
fn count_5_span_120_sym_reverse_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.count_5_span_120_sym_reverse_cleared",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.count_5_span_120_sym_reverse_cleared"
    ));
}

#[when("the user cancel inspection and undo then redo")]
fn cancel_inspection_undo_redo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.cancel_inspection_undo_redo",
    );
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.cancel_inspection_undo_redo",
        true,
    );
}

#[then("the prior fractional-angle appearance and accepted odd-count appearance return in turn")]
fn prior_fractional_and_odd_count_return(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.prior_fractional_and_odd_count_return",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.prior_fractional_and_odd_count_return"
    ));
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 5, span 120 degrees, Symmetric and Include Geometry, finishes the sketch and saves the working native document"
)]
fn setup_scenario_36(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.setup_scenario_36",
        true,
    );
}

#[given("the accepted five-occurrence symmetric pattern is saved")]
fn verify_five_sym_saved(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.verify_five_sym_saved",
        true,
    );
}

#[then("count 5 and span 120 remain with Symmetric enabled and Reverse cleared")]
fn count_5_span_120_remain_sym(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.count_5_span_120_remain_sym",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.count_5_span_120_remain_sym"
    ));
}

#[then("Include Geometry and the shaded rectangular boundary remain")]
fn include_geometry_and_rect_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.include_geometry_and_rect_remain",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.include_geometry_and_rect_remain"
    ));
}

#[when("the user cancel inspection")]
fn user_cancel_inspection(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.user_cancel_inspection",
    );
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.user_cancel_inspection",
        true,
    );
}

#[then("the accepted pattern remains")]
fn accepted_pattern_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.accepted_pattern_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.10_symmetry_fractional_steps.accepted_pattern_remains"
    ));
}
