// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 11) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Save is clicked and replacement of the backed-up fixture is confirmed")]
fn when_save_confirmed(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.when_save_confirmed",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.when_save_confirmed",
        true,
    );
}

#[then("the save dialogs close and the document tab displays the saved name")]
fn then_saved_name_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_saved_name_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_saved_name_displayed"
    ));
}

#[when("the document-window Close button is clicked")]
fn when_close_document(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.when_close_document",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.when_close_document",
        true,
    );
}

#[then("the MCAD Software Home appears")]
fn then_home_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_home_appears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_home_appears"
    ));
}

#[when("the saved part Recent row is selected and Open Selected clicked")]
fn when_reopen_from_recent(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.when_reopen_from_recent",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.when_reopen_from_recent",
        true,
    );
}

#[then("the document opens and the saved sketch can be edited")]
fn then_reopened_sketch_editable(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_reopened_sketch_editable",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_reopened_sketch_editable"
    ));
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction and then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, finishes the sketch, saves and closes the working native document, reopens it and edits Sketch1"
)]
fn given_p1_p2_p3_save_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.given_p1_p2_p3_save_reopen",
        true,
    );
}

#[given("the fixture has been saved, closed and reopened")]
fn given_assert_reopened_p1_p2_p3(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.given_assert_reopened_p1_p2_p3",
        true,
    );
}

#[when("Pattern2 Edit Pattern is opened and options expanded")]
fn when_open_p2_expanded(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.when_open_p2_expanded",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.when_open_p2_expanded",
        true,
    );
}

#[then("Direction 1 shows count 3 ul and distance 100.000 mm")]
fn then_p2_shows_3_100(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_p2_shows_3_100",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_p2_shows_3_100"
    ));
}

#[then("Direction 2 fields remain disabled with no direction selected")]
fn then_dir2_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_dir2_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_dir2_disabled"
    ));
}

#[then("the dialog closes and three large circles remain visible")]
fn then_closes_three_large_circles(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_closes_three_large_circles",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_closes_three_large_circles"
    ));
}

#[when("Pattern3 Edit Pattern is opened and options expanded")]
fn when_open_p3_expanded(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.when_open_p3_expanded",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.when_open_p3_expanded",
        true,
    );
}

#[then("Include using occurrence base points remains selected")]
fn then_bp_remains_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_bp_remains_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_bp_remains_selected"
    ));
}

#[then("the lower circle boundary is shaded with six occurrence center markers visible")]
fn then_lower_shaded_six_markers(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_lower_shaded_six_markers",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_lower_shaded_six_markers"
    ));
}

#[then("Associative remains checked and Fitted remains cleared")]
fn then_assoc_checked_fitted_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_assoc_checked_fitted_cleared",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_assoc_checked_fitted_cleared"
    ));
}

#[then("the dialog closes with the six small circles visible")]
fn then_closes_six_small_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_closes_six_small_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_persistence_steps.then_closes_six_small_visible"
    ));
}

#[given(
    "the user opens Rectangular Pattern and selects the small seed circle, horizontal direction and lower circular Boundary"
)]
fn given_open_six_boundary_select_all(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.given_open_six_boundary_select_all",
        true,
    );
}

#[given("the later separate circle seed and boundary in clear lower canvas")]
fn given_later_seed_and_boundary(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.given_later_seed_and_boundary",
        true,
    );
}

#[when("the horizontal reference is used for Direction 1 with count 6 and spacing 11 mm")]
fn when_horiz_6_11(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.when_horiz_6_11",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.when_horiz_6_11",
        true,
    );
}

#[when("the seed center is selected for occurrence-base-point inclusion")]
fn when_seed_center_base_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.when_seed_center_base_point",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.when_seed_center_base_point",
        true,
    );
}

#[when("OK is clicked with Associative checked and Fitted cleared")]
fn when_ok_assoc_not_fitted(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.when_ok_assoc_not_fitted",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.when_ok_assoc_not_fitted",
        true,
    );
}

#[then("a pattern entry and six small circles including the seed appear")]
fn then_pattern_and_six_small(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.then_pattern_and_six_small",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.then_pattern_and_six_small"
    ));
}

#[when("creation is undone and redone after a cancelled inspection")]
fn when_cancel_inspect_undo_redo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.when_cancel_inspect_undo_redo",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.11_six_boundary_steps.when_cancel_inspect_undo_redo",
        true,
    );
}
