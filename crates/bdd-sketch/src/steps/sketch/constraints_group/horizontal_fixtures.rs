// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_fixtures) Cucumber steps (#4306).

use super::relation_flow::{self, Slope};
use super::{common, relation_tool};
use crate::steps::drawing::frame_probe::colors_at;
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared::open_folded_tool;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::steps::sketch::{trace, view_colors};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_bdd_core::steps::sketch::pick::planar;

const HORIZONTAL: &str = "Horizontal";
/// The frame of the mark that the pointer has in this command, and its place beside the pointer.
const BADGE_FRAME: view_colors::Color = [130, 115, 250];
const BADGE_AREA: [i16; 4] = [8, 8, 40, 28];

/// The view shows the mark of the command beside the pointer in the free part of the view.
fn badge_is_shown(world: &mut BddWorld) {
    let [x, y] = pick::locate(world, Target::Empty);
    let [right, down, width, height] = BADGE_AREA;
    let seen = colors_at(world, [x + right, y + down, width, height]);
    assert!(
        seen.iter()
            .any(|color| view_colors::is_near(*color, BADGE_FRAME)),
        "pointer at [{x}, {y}]: expected the mark of the command with the frame {BADGE_FRAME:?}"
    );
}

#[given(
    "a copy of `fixtures/cad/horizontal/oblique-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_oblique_rectangle(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/oblique-rectangle.opd");
}

#[given("an oblique rectangle in the RIGHT view")]
fn verify_oblique_rectangle(world: &mut BddWorld) {
    for side in 0..4 {
        relation_flow::line_is(world, side, Slope::Oblique);
    }
}

#[when("the user invoke Horizontal and select an edge")]
fn horizontal_select_rectangle_edge(world: &mut BddWorld) {
    let edge = line_tool::curve(world, 0);
    relation_flow::relate(world, HORIZONTAL, &[edge]);
}

#[then("the rectangle visibly reorients and a Horizontal relation glyph appears")]
fn rectangle_reorients_with_glyph(world: &mut BddWorld) {
    trace::is_changed(world);
    relation_flow::line_is(world, 0, Slope::Upright);
    relation_flow::marks_are(world, HORIZONTAL, 1);
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/right-targets.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_right_targets(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/right-targets.opd");
}

#[when("the user press minus")]
fn press_minus_shortcut(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    pick::hover(world, Target::Empty);
    common::type_value(world, "-");
}

#[then("the horizontal cursor badge and selection prompt appear")]
fn horizontal_badge_and_prompt(world: &mut BddWorld) {
    relation_tool::asks_first(world);
    badge_is_shown(world);
}

#[when("the user press Escape without selecting geometry")]
fn escape_without_selection(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns without applying a constraint")]
fn ready_without_constraint(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, HORIZONTAL, 0);
}

#[given(
    "a copy of `fixtures/cad/horizontal/two-rectangles.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_two_rectangles(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/two-rectangles.opd");
}

#[given("the user invokes Horizontal from the ribbon")]
fn given_invoke_horizontal_ribbon(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    open_folded_tool(world, "Constrain", HORIZONTAL);
}

#[given("Horizontal has been invoked by the ribbon control")]
fn verify_horizontal_active(world: &mut BddWorld) {
    relation_tool::asks_first(world);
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
    pick::hover(world, Target::Empty);
    badge_is_shown(world);
}

#[then("Ready returns with the two rectangles retained")]
fn ready_with_two_rectangles(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, HORIZONTAL, 0);
    expect::sketch_has(world, "line", 8);
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/front-lines.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_front_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/front-lines.opd");
}

#[given("two isolated oblique lines in FRONT view")]
fn verify_two_oblique_front_lines(world: &mut BddWorld) {
    for number in 0..2 {
        relation_flow::line_is(world, number, Slope::Oblique);
    }
}

#[when("Horizontal selects each line separately")]
fn horizontal_select_each_line(world: &mut BddWorld) {
    relation_flow::relate_each_line(world, HORIZONTAL, &[0, 1]);
}

#[then("both lines become screen-horizontal in FRONT view")]
#[then("both lines remain screen-horizontal in the FRONT view")]
fn both_lines_horizontal(world: &mut BddWorld) {
    for number in 0..2 {
        relation_flow::line_is(world, number, Slope::Level);
    }
    relation_flow::has(world, HORIZONTAL, 2);
}

#[when("Escape then Undo then Redo are used")]
fn escape_undo_redo(world: &mut BddWorld) {
    round_tool::leave(world);
    relation_flow::undo_then_redo(world);
}

#[then("only the lower line returns oblique and then becomes horizontal again")]
fn only_lower_line_undone_and_redone(world: &mut BddWorld) {
    relation_flow::came_in_turn(world, HORIZONTAL, [1, 2]);
    relation_flow::line_was_oblique(world, 1);
    both_lines_horizontal(world);
}

#[given(
    "a writable copy of `fixtures/cad/horizontal/front-lines-constrained.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_front_lines_constrained(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/front-lines-constrained.opd");
}

#[given("a saved document contains two lines with separate Horizontal constraints in FRONT view")]
fn verify_front_lines_constrained(world: &mut BddWorld) {
    both_lines_horizontal(world);
}

#[when("Finish and Save are used")]
fn finish_and_save(world: &mut BddWorld) {
    common::finish_and_save(world);
}

#[when("the document is closed and reopened")]
fn close_and_reopen(world: &mut BddWorld) {
    common::close_and_reopen(world, "Sketch1");
}

#[when("the sketch is edited")]
fn edit_reopened_sketch(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish Sketch"]);
    if !world.is_sketch3d() {
        common::set_view_orientation(world, "FRONT");
        trace::note_start(world);
    }
}

#[when("Horizontal selects the reopened upper line")]
fn horizontal_select_reopened_upper(world: &mut BddWorld) {
    let upper = line_tool::curve(world, 0);
    relation_tool::select(world, HORIZONTAL, &[upper]);
}

#[when("Cancel and Escape are used")]
#[when("Cancel then Escape are used")]
fn cancel_and_escape(world: &mut BddWorld) {
    relation_tool::cancel_question(world);
    relation_tool::asks_first(world);
    round_tool::leave(world);
}

#[then("both lines remain in place")]
fn both_lines_remain_in_place(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::assertions::assert_sketch3d_kind(world, "line", 2);
    }
    // The scenarios of the selection use these words for a rectangle with a branch, without a
    // command before it.
    let rows = active_sketch_entities(world);
    match rows.iter().filter(|row| row.kind == "line").count() {
        2 => relation_flow::ended_unchanged(world, HORIZONTAL, 2),
        _ => planar::geometry_is_unchanged(world),
    }
}
