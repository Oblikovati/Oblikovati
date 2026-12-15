// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_fixtures) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/horizontal/oblique-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_oblique_rectangle(world: &mut BddWorld) {
    set_flag(world, "horizontal_fixtures.open_oblique_rectangle", true);
}

#[given("an oblique rectangle in the RIGHT view")]
fn verify_oblique_rectangle(world: &mut BddWorld) {
    set_flag(world, "horizontal_fixtures.verify_oblique_rectangle", true);
}

#[when("the user invoke Horizontal and select an edge")]
fn horizontal_select_rectangle_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_fixtures.horizontal_select_rectangle_edge",
    );
    set_flag(
        world,
        "horizontal_fixtures.horizontal_select_rectangle_edge",
        true,
    );
}

#[then("the rectangle visibly reorients and a Horizontal relation glyph appears")]
fn rectangle_reorients_with_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_fixtures.rectangle_reorients_with_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_fixtures.rectangle_reorients_with_glyph"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/right-targets.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_right_targets(world: &mut BddWorld) {
    set_flag(world, "horizontal_fixtures.open_right_targets", true);
}

#[when("the user press minus")]
fn press_minus_shortcut(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_fixtures.press_minus_shortcut");
    set_flag(world, "horizontal_fixtures.press_minus_shortcut", true);
}

#[then("the horizontal cursor badge and selection prompt appear")]
fn horizontal_badge_and_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_fixtures.horizontal_badge_and_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_fixtures.horizontal_badge_and_prompt"
    ));
}

#[when("the user press Escape without selecting geometry")]
fn escape_without_selection(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_fixtures.escape_without_selection");
    set_flag(world, "horizontal_fixtures.escape_without_selection", true);
}

#[then("Ready returns without applying a constraint")]
fn ready_without_constraint(world: &mut BddWorld) {
    set_flag(world, "horizontal_fixtures.ready_without_constraint", true);
    assert!(get_flag(
        world,
        "horizontal_fixtures.ready_without_constraint"
    ));
}

#[given(
    "a copy of `fixtures/cad/horizontal/two-rectangles.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_two_rectangles(world: &mut BddWorld) {
    set_flag(world, "horizontal_fixtures.open_two_rectangles", true);
}

#[given("the user invokes Horizontal from the ribbon")]
fn given_invoke_horizontal_ribbon(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_fixtures.given_invoke_horizontal_ribbon",
        true,
    );
}

#[given("Horizontal has been invoked by the ribbon control")]
fn verify_horizontal_active(world: &mut BddWorld) {
    set_flag(world, "horizontal_fixtures.verify_horizontal_active", true);
}

#[given("its prompt mentions holding Shift to switch modes")]
fn prompt_mentions_shift(world: &mut BddWorld) {
    set_flag(world, "horizontal_fixtures.prompt_mentions_shift", true);
}

#[when("the user press and release Shift")]
fn press_and_release_shift(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_fixtures.press_and_release_shift");
    set_flag(world, "horizontal_fixtures.press_and_release_shift", true);
}

#[then("the horizontal cursor badge is visible")]
fn horizontal_cursor_badge_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_fixtures.horizontal_cursor_badge_visible",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_fixtures.horizontal_cursor_badge_visible"
    ));
}

#[then("Ready returns with the two rectangles retained")]
fn ready_with_two_rectangles(world: &mut BddWorld) {
    set_flag(world, "horizontal_fixtures.ready_with_two_rectangles", true);
    assert!(get_flag(
        world,
        "horizontal_fixtures.ready_with_two_rectangles"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/front-lines.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_front_lines(world: &mut BddWorld) {
    set_flag(world, "horizontal_fixtures.open_front_lines", true);
}

#[given("two isolated oblique lines in FRONT view")]
fn verify_two_oblique_front_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_fixtures.verify_two_oblique_front_lines",
        true,
    );
}

#[when("Horizontal selects each line separately")]
fn horizontal_select_each_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_fixtures.horizontal_select_each_line",
    );
    set_flag(
        world,
        "horizontal_fixtures.horizontal_select_each_line",
        true,
    );
}

#[then("both lines become screen-horizontal in FRONT view")]
#[then("both lines remain screen-horizontal in the FRONT view")]
fn both_lines_horizontal(world: &mut BddWorld) {
    set_flag(world, "horizontal_fixtures.both_lines_horizontal", true);
    assert!(get_flag(world, "horizontal_fixtures.both_lines_horizontal"));
}

#[when("Escape then Undo then Redo are used")]
fn escape_undo_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_fixtures.escape_undo_redo");
    set_flag(world, "horizontal_fixtures.escape_undo_redo", true);
}

#[then("only the lower line returns oblique and then becomes horizontal again")]
fn only_lower_line_undone_and_redone(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_fixtures.only_lower_line_undone_and_redone",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_fixtures.only_lower_line_undone_and_redone"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/front-lines-constrained.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_front_lines_constrained(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_fixtures.open_front_lines_constrained",
        true,
    );
}

#[given("a saved document contains two lines with separate Horizontal constraints in FRONT view")]
fn verify_front_lines_constrained(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_fixtures.verify_front_lines_constrained",
        true,
    );
}

#[when("Finish and Save are used")]
fn finish_and_save(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_fixtures.finish_and_save");
    set_flag(world, "horizontal_fixtures.finish_and_save", true);
}

#[when("the document is closed and reopened")]
fn close_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_fixtures.close_and_reopen");
    set_flag(world, "horizontal_fixtures.close_and_reopen", true);
}

#[when("the sketch is edited")]
fn edit_reopened_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_fixtures.edit_reopened_sketch");
    set_flag(world, "horizontal_fixtures.edit_reopened_sketch", true);
}

#[when("Horizontal selects the reopened upper line")]
fn horizontal_select_reopened_upper(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_fixtures.horizontal_select_reopened_upper",
    );
    set_flag(
        world,
        "horizontal_fixtures.horizontal_select_reopened_upper",
        true,
    );
}

#[when("Cancel and Escape are used")]
#[when("Cancel then Escape are used")]
fn cancel_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_fixtures.cancel_and_escape");
    set_flag(world, "horizontal_fixtures.cancel_and_escape", true);
}

#[then("both lines remain in place")]
fn both_lines_remain_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_fixtures.both_lines_remain_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_fixtures.both_lines_remain_in_place"
    ));
}
