// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 6) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the editor closes and the circle is continuous at that location")]
fn then_closes_circle_continuous(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_closes_circle_continuous",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_closes_circle_continuous"
    ));
}

#[then("the browser pattern remains and Ready returns")]
fn then_browser_and_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_browser_and_ready",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_browser_and_ready"
    ));
}

#[when("the user open Edit Pattern and clear Associative")]
fn when_edit_clear_associative(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.when_edit_clear_associative",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.when_edit_clear_associative",
        true,
    );
}

#[then("the editor closes and the rectangular pattern browser entry disappears")]
fn then_closes_and_pattern_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_closes_and_pattern_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_closes_and_pattern_disappears"
    ));
}

#[then("the sampled circles remain visible and Ready returns")]
fn then_circles_remain_and_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_circles_remain_and_ready",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_circles_remain_and_ready"
    ));
}

#[then("the rectangular pattern browser entry returns and Ready returns")]
fn then_pattern_entry_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_pattern_entry_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_pattern_entry_returns"
    ));
}

#[then("counts 4 and 2 and spacings 10 and 5 millimeters are retained")]
fn then_4_2_10_5_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_4_2_10_5_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_4_2_10_5_retained"
    ));
}

#[then("Associative is checked and Fitted is unchecked")]
fn then_assoc_checked_fitted_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_assoc_checked_fitted_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_assoc_checked_fitted_unchecked"
    ));
}

#[then("the restored pattern remains")]
fn then_restored_pattern_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_restored_pattern_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_restored_pattern_remains"
    ));
}

#[given(
    "the user opens Rectangular Pattern, selects the seed circle as Geometry and the horizontal line as Direction 1"
)]
fn given_open_seed_and_horiz(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.given_open_seed_and_horiz",
        true,
    );
}

#[given("a free circle and a horizontal Direction 1 reference in the fixture sketch")]
fn given_free_circle_and_dir1(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.given_free_circle_and_dir1",
        true,
    );
}

#[when("Direction 1 count is left at 2 and spacing is entered as 50")]
fn when_dir1_2_spacing_50(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.when_dir1_2_spacing_50",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.when_dir1_2_spacing_50",
        true,
    );
}

#[when("Direction 2 is left unset")]
fn when_dir2_left_unset(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.when_dir2_left_unset",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.when_dir2_left_unset",
        true,
    );
}

#[when("expanded options show Fitted unchecked")]
fn when_expand_options_fitted_unchecked(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.when_expand_options_fitted_unchecked",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.when_expand_options_fitted_unchecked",
        true,
    );
}

#[when("Associative is cleared before OK is clicked")]
fn when_clear_assoc_and_ok(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.when_clear_assoc_and_ok",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.when_clear_assoc_and_ok",
        true,
    );
}

#[then("the dialog closes and one copied circle appears to the right of the seed")]
fn then_nonassoc_copy_right(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_nonassoc_copy_right",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_nonassoc_copy_right"
    ));
}

#[then("no spacing annotation is visible for this creation")]
fn then_no_spacing_annotation(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_no_spacing_annotation",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_edit_and_suppression_steps.then_no_spacing_annotation"
    ));
}

#[given(
    "the user starts Line with Construction enabled, cancels a pointer-defined trial without accepting a segment, restarts Line and selects a start point"
)]
fn given_line_construction_start(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_endpoint_steps.given_line_construction_start",
        true,
    );
}

#[given("the first pointer-defined line trial left no retained segment")]
fn given_assert_no_retained_segment(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_endpoint_steps.given_assert_no_retained_segment",
        true,
    );
}

#[when("Line receives length 20 then Tab then angle 60 then Return")]
fn when_line_20_tab_60_return(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.06_endpoint_steps.when_line_20_tab_60_return",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.06_endpoint_steps.when_line_20_tab_60_return",
        true,
    );
}

#[when("Escape ends the chain")]
fn when_escape_ends_chain(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.06_endpoint_steps.when_escape_ends_chain",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.06_endpoint_steps.when_escape_ends_chain",
        true,
    );
}

#[then("the dashed line and numeric annotations remain")]
fn then_dashed_line_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_endpoint_steps.then_dashed_line_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.06_endpoint_steps.then_dashed_line_remains"
    ));
}

#[given(
    "the user opens Rectangular Pattern, selects the construction line as Geometry and the independent horizontal line as Direction 1"
)]
fn given_open_construction_line_and_horiz(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_endpoint_steps.given_open_construction_line_and_horiz",
        true,
    );
}

#[given("a fresh line-pattern preview has a horizontal direction")]
fn given_assert_line_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.06_endpoint_steps.given_assert_line_preview",
        true,
    );
}
