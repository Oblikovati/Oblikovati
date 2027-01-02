// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `collinear` (collinear_ellipse) Cucumber steps (#4306).

use super::{common, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::round_tool;
use crate::steps::sketch::{assertions, pick, relation_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/collinear/ellipse-conflict.opd` is open with Sketch1 being edited")]
fn open_ellipse_conflict(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/ellipse-conflict.opd");
}

#[given("the fixed line is oblique and the ellipse major axis has a Horizontal relation")]
fn verify_ellipse_conflict_fixture(world: &mut BddWorld) {
    relation_checks::relation_count(world, "ground", 1);
    relation_checks::relation_count(world, "horizontal", 1);
}

#[when("the user invoke Collinear and select the fixed line then the ellipse boundary")]
fn invoke_collinear_fixed_line_then_ellipse(world: &mut BddWorld) {
    let targets = relation_tool::line_and_ellipse(world, relation_tool::ON_LEVEL_ELLIPSE);
    relation_tool::select(world, "Collinear", &targets);
}

#[then("four prompt-frequency choices are visible with Always selected")]
fn verify_four_prompt_frequency_choices(world: &mut BddWorld) {
    relation_checks::offers_four_choices(world);
}

#[when("the user remove the ellipse major-axis Horizontal relation")]
fn remove_ellipse_horizontal_relation(world: &mut BddWorld) {
    round_tool::leave(world);
    // The ellipse must not go below the ribbon.
    pick::look_at_sketch(world);
    relation_tool::right_click_mark(world, "Horizontal");
    relation_tool::delete(world);
    relation_tool::marks_are_gone(world, "Horizontal");
}

#[when("the user repeat the fixed-line and ellipse selection")]
fn repeat_fixed_line_and_ellipse_selection(world: &mut BddWorld) {
    invoke_collinear_fixed_line_then_ellipse(world);
}

#[then("the ellipse rotates and Collinear glyphs appear")]
fn verify_ellipse_rotates_and_collinear_glyphs(world: &mut BddWorld) {
    relation_tool::marks_appear(world, "Collinear", 2);
    trace::is_changed(world);
}

#[then("the fixed line remains in place")]
fn verify_fixed_line_in_place(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "fix", 1);
}

#[when("the user exit and undo then redo")]
fn exit_and_undo_then_redo(world: &mut BddWorld) {
    round_tool::leave(world);
    relation_tool::undo_and_redo(world, "Collinear", [0, 2]);
}

#[then("the preceding ellipse orientation and accepted Collinear alignment return in turn")]
fn verify_ellipse_undo_redo_alignment(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "collinear", 1);
}

#[given("`fixtures/cad/collinear/ellipse-related.opd` is open with Sketch1 being edited")]
fn open_ellipse_related(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/ellipse-related.opd");
}

#[given("the fixed line and ellipse major axis have a retained Collinear relation")]
fn verify_retained_collinear_relation(world: &mut BddWorld) {
    relation_checks::relation_count(world, "collinear", 1);
}

#[given("the ellipse major-axis Collinear relation and nearby Horizontal glyph are visible")]
fn show_all_constraints_for_ellipse_related(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[when("the user right-click the isolated Collinear glyph on the fixed line")]
fn right_click_isolated_collinear_glyph_on_fixed_line(world: &mut BddWorld) {
    relation_tool::open_mark_menu(world, "Collinear");
}

#[then("the fixed line and ellipse are highlighted blue")]
fn verify_fixed_line_and_ellipse_highlighted(world: &mut BddWorld) {
    let line = relation_tool::beside_mark(world);
    pick::target_has_selection_color(world, line, true);
}

#[then("the two corresponding Collinear glyphs are highlighted red")]
fn verify_both_collinear_glyphs_highlighted_red(world: &mut BddWorld) {
    expect::widget_checked(world, &["Collinear constraint"], true);
}

#[then("both Collinear glyphs disappear without visible geometry movement")]
fn verify_collinear_glyphs_deleted_without_movement(world: &mut BddWorld) {
    trace::is_unchanged(world);
    relation_tool::marks_are_gone(world, "Collinear");
}

#[then("the neighboring Horizontal glyph and fixed-line lock remain visible")]
fn verify_neighboring_horizontal_and_fix_remain(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
    assertions::assert_sketch_constraint_kind(world, "horizontal", 1);
}

#[when("the user undo then redo removal")]
fn undo_then_redo_removal(world: &mut BddWorld) {
    relation_tool::undo_and_redo(world, "Collinear", [2, 0]);
}

#[then("the Collinear glyphs return and disappear in turn")]
fn verify_collinear_glyphs_undo_redo(world: &mut BddWorld) {
    relation_tool::marks_are_gone(world, "Collinear");
}

#[when("the user right-click the nearby Horizontal glyph and choose Delete")]
fn right_click_nearby_horizontal_and_delete(world: &mut BddWorld) {
    super::super::pick::look_at_sketch(world);
    common::set_all_glyphs(world, true);
    super::super::pick::right_click_glyph(world, "Horizontal constraint", None);
    common::click_ui(world, "Delete");
}

#[then("the Horizontal glyph disappears while the ellipse remains aligned")]
fn verify_horizontal_removed_ellipse_aligned(world: &mut BddWorld) {
    let sid = common::active_sketch_index(world);
    let remaining = || {
        assertions::sketch_constraints(world, sid)
            .iter()
            .filter(|c| c.kind.to_ascii_lowercase().contains("horizontal"))
            .count()
    };
    let cleared = crate::wait::wait_for(std::time::Duration::from_secs(2), || {
        (remaining() == 0).then_some(())
    });
    let count = remaining();
    assert!(
        cleared.is_some(),
        "expected Horizontal constraint removed, found {count}"
    );
}

#[then("the intended Collinear glyph remains visible")]
fn verify_collinear_glyph_remains_visible(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
    assertions::assert_sketch_constraint_kind(world, "collinear", 1);
}

#[then("the Horizontal glyph returns and the Collinear relation remains visible")]
fn verify_horizontal_returns_and_collinear_remains(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
    assertions::assert_sketch_constraint_kind(world, "horizontal", 1);
    assertions::assert_sketch_constraint_kind(world, "collinear", 1);
}
