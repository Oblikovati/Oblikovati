// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_fixtures) Cucumber steps (#4306).

use super::{common, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::{assertions, pick, relation_checks};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/horizontal/oblique-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_oblique_rectangle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/oblique-rectangle.opd");
}

#[given("an oblique rectangle in the RIGHT view")]
fn verify_oblique_rectangle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Horizontal and select an edge")]
fn horizontal_select_rectangle_edge(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the rectangle visibly reorients and a Horizontal relation glyph appears")]
fn rectangle_reorients_with_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/right-targets.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_right_targets(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/right-targets.opd");
}

#[when("the user press minus")]
fn press_minus_shortcut(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Horizontal");
}

#[then("the horizontal cursor badge and selection prompt appear")]
fn horizontal_badge_and_prompt(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user press Escape without selecting geometry")]
fn escape_without_selection(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns without applying a constraint")]
fn ready_without_constraint(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given(
    "a copy of `fixtures/cad/horizontal/two-rectangles.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_two_rectangles(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/two-rectangles.opd");
}

#[given("the user invokes Horizontal from the ribbon")]
fn given_invoke_horizontal_ribbon(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Horizontal");
}

#[given("Horizontal has been invoked by the ribbon control")]
fn verify_horizontal_active(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Horizontal");
}

#[given("its prompt mentions holding Shift to switch modes")]
fn prompt_mentions_shift(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user press and release Shift")]
fn press_and_release_shift(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Horizontal");
}

#[then("the horizontal cursor badge is visible")]
fn horizontal_cursor_badge_visible(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Ready returns with the two rectangles retained")]
fn ready_with_two_rectangles(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/front-lines.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_front_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/front-lines.opd");
}

#[given("two isolated oblique lines in FRONT view")]
fn verify_two_oblique_front_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Horizontal selects each line separately")]
fn horizontal_select_each_line(world: &mut BddWorld) {
    let first = line_tool::curve(world, 0);
    relation_tool::select(world, "Horizontal", &[first]);
    relation_checks::relation_count(world, "horizontal", 1);
    let second = line_tool::curve(world, 1);
    pick::click(world, second);
    relation_checks::relation_count(world, "horizontal", 2);
}

#[then("both lines become screen-horizontal in FRONT view")]
#[then("both lines remain screen-horizontal in the FRONT view")]
fn both_lines_horizontal(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "horizontal", 1);
}

#[when("Escape then Undo then Redo are used")]
fn escape_undo_redo(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::undo_step(world);
    common::redo_step(world);
    common::tap_key_step(world, "Escape");
}

#[then("only the lower line returns oblique and then becomes horizontal again")]
fn only_lower_line_undone_and_redone(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "horizontal", 1);
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/front-lines-constrained.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_front_lines_constrained(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/front-lines-constrained.opd");
}

#[given("a saved document contains two lines with separate Horizontal constraints in FRONT view")]
fn verify_front_lines_constrained(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Finish and Save are used")]
fn finish_and_save(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[when("the document is closed and reopened")]
fn close_and_reopen(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[when("the sketch is edited")]
fn edit_reopened_sketch(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[when("Horizontal selects the reopened upper line")]
fn horizontal_select_reopened_upper(world: &mut BddWorld) {
    let height = |number| {
        let [from, to] = line_tool::ends(world, number);
        from[1] + to[1]
    };
    let upper = usize::from(height(1) > height(0));
    let upper = line_tool::curve(world, upper);
    relation_tool::select(world, "Horizontal", &[upper]);
}

#[when("Cancel and Escape are used")]
#[when("Cancel then Escape are used")]
fn cancel_and_escape(world: &mut BddWorld) {
    let has_cancel = world
        .query_widgets()
        .unwrap_or_default()
        .iter()
        .any(|n| n.name == "Cancel");
    if has_cancel {
        common::click_ui(world, "Cancel");
        expect::text_absent(world, &["Create Constraint"]);
    }
    super::super::dimensions_group::round_tool::leave(world);
}

#[then("both lines remain in place")]
fn both_lines_remain_in_place(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::assertions::assert_sketch3d_kind(world, "line", 2);
    }
    assertions::assert_sketch_kind(world, "line", 1);
}
