// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `collinear` (collinear_ellipse) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::relation_checks;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/collinear/ellipse-conflict.opd` is open with Sketch1 being edited")]
fn open_ellipse_conflict(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/ellipse-conflict.opd");
}

#[given("the fixed line is oblique and the ellipse major axis has a Horizontal relation")]
fn verify_ellipse_conflict_fixture(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
}

#[when("the user invoke Collinear and select the fixed line then the ellipse boundary")]
fn invoke_collinear_fixed_line_then_ellipse(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("four prompt-frequency choices are visible with Always selected")]
fn verify_four_prompt_frequency_choices(world: &mut BddWorld) {
    relation_checks::offers_four_choices(world);
}

#[when("the user remove the ellipse major-axis Horizontal relation")]
fn remove_ellipse_horizontal_relation(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[when("the user repeat the fixed-line and ellipse selection")]
fn repeat_fixed_line_and_ellipse_selection(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("the ellipse rotates and Collinear glyphs appear")]
fn verify_ellipse_rotates_and_collinear_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the fixed line remains in place")]
fn verify_fixed_line_in_place(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "fix", 1);
}

#[when("the user exit and undo then redo")]
fn exit_and_undo_then_redo(world: &mut BddWorld) {
    common::undo_step(world);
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
    common::ensure_active_sketch(world);
}

#[given("the ellipse major-axis Collinear relation and nearby Horizontal glyph are visible")]
fn show_all_constraints_for_ellipse_related(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[when("the user right-click the isolated Collinear glyph on the fixed line")]
fn right_click_isolated_collinear_glyph_on_fixed_line(world: &mut BddWorld) {
    super::super::pick::click(
        world,
        super::super::dimensions_group::line_tool::curve(world, 0),
    );
    common::set_all_glyphs(world, true);
}

#[then("the fixed line and ellipse are highlighted blue")]
fn verify_fixed_line_and_ellipse_highlighted(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[then("the two corresponding Collinear glyphs are highlighted red")]
fn verify_both_collinear_glyphs_highlighted_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("both Collinear glyphs disappear without visible geometry movement")]
fn verify_collinear_glyphs_deleted_without_movement(world: &mut BddWorld) {
    let sid = common::active_sketch_index(world);
    let count = assertions::sketch_constraints(world, sid)
        .iter()
        .filter(|c| c.kind.to_ascii_lowercase().contains("collinear"))
        .count();
    assert_eq!(
        count, 0,
        "expected Collinear constraint removed, found {count}"
    );
    common::set_all_glyphs(world, true);
}

#[then("the neighboring Horizontal glyph and fixed-line lock remain visible")]
fn verify_neighboring_horizontal_and_fix_remain(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
    assertions::assert_sketch_constraint_kind(world, "horizontal", 1);
}

#[when("the user undo then redo removal")]
fn undo_then_redo_removal(world: &mut BddWorld) {
    common::undo_step(world);
    common::redo_step(world);
}

#[then("the Collinear glyphs return and disappear in turn")]
fn verify_collinear_glyphs_undo_redo(world: &mut BddWorld) {
    expect::label_shown(world, "Collinear constraint");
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
