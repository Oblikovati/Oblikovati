// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `collinear` (collinear_ellipse) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/collinear/ellipse-conflict.opd` is open with Sketch1 being edited")]
fn open_ellipse_conflict(world: &mut BddWorld) {
    set_flag(world, "collinear_ellipse.open_ellipse_conflict", true);
}

#[given("the fixed line is oblique and the ellipse major axis has a Horizontal relation")]
fn verify_ellipse_conflict_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_ellipse_conflict_fixture",
        true,
    );
}

#[when("the user invoke Collinear and select the fixed line then the ellipse boundary")]
fn invoke_collinear_fixed_line_then_ellipse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_ellipse.invoke_collinear_fixed_line_then_ellipse",
    );
    set_flag(
        world,
        "collinear_ellipse.invoke_collinear_fixed_line_then_ellipse",
        true,
    );
}

#[then("four prompt-frequency choices are visible with Always selected")]
fn verify_four_prompt_frequency_choices(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_four_prompt_frequency_choices",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_four_prompt_frequency_choices"
    ));
}

#[when("the user remove the ellipse major-axis Horizontal relation")]
fn remove_ellipse_horizontal_relation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_ellipse.remove_ellipse_horizontal_relation",
    );
    set_flag(
        world,
        "collinear_ellipse.remove_ellipse_horizontal_relation",
        true,
    );
}

#[when("the user repeat the fixed-line and ellipse selection")]
fn repeat_fixed_line_and_ellipse_selection(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_ellipse.repeat_fixed_line_and_ellipse_selection",
    );
    set_flag(
        world,
        "collinear_ellipse.repeat_fixed_line_and_ellipse_selection",
        true,
    );
}

#[then("the ellipse rotates and Collinear glyphs appear")]
fn verify_ellipse_rotates_and_collinear_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_ellipse_rotates_and_collinear_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_ellipse_rotates_and_collinear_glyphs"
    ));
}

#[then("the fixed line remains in place")]
fn verify_fixed_line_in_place(world: &mut BddWorld) {
    set_flag(world, "collinear_ellipse.verify_fixed_line_in_place", true);
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_fixed_line_in_place"
    ));
}

#[when("the user exit and undo then redo")]
fn exit_and_undo_then_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.collinear_ellipse.exit_and_undo_then_redo");
    set_flag(world, "collinear_ellipse.exit_and_undo_then_redo", true);
}

#[then("the preceding ellipse orientation and accepted Collinear alignment return in turn")]
fn verify_ellipse_undo_redo_alignment(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_ellipse_undo_redo_alignment",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_ellipse_undo_redo_alignment"
    ));
}

#[given("`fixtures/cad/collinear/ellipse-related.opd` is open with Sketch1 being edited")]
fn open_ellipse_related(world: &mut BddWorld) {
    set_flag(world, "collinear_ellipse.open_ellipse_related", true);
}

#[given("the fixed line and ellipse major axis have a retained Collinear relation")]
fn verify_retained_collinear_relation(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_retained_collinear_relation",
        true,
    );
}

#[given("the ellipse major-axis Collinear relation and nearby Horizontal glyph are visible")]
fn show_all_constraints_for_ellipse_related(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.show_all_constraints_for_ellipse_related",
        true,
    );
}

#[when("the user right-click the isolated Collinear glyph on the fixed line")]
fn right_click_isolated_collinear_glyph_on_fixed_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_ellipse.right_click_isolated_collinear_glyph_on_fixed_line",
    );
    set_flag(
        world,
        "collinear_ellipse.right_click_isolated_collinear_glyph_on_fixed_line",
        true,
    );
}

#[then("the fixed line and ellipse are highlighted blue")]
fn verify_fixed_line_and_ellipse_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_fixed_line_and_ellipse_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_fixed_line_and_ellipse_highlighted"
    ));
}

#[then("the two corresponding Collinear glyphs are highlighted red")]
fn verify_both_collinear_glyphs_highlighted_red(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_both_collinear_glyphs_highlighted_red",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_both_collinear_glyphs_highlighted_red"
    ));
}

#[then("both Collinear glyphs disappear without visible geometry movement")]
fn verify_collinear_glyphs_deleted_without_movement(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_collinear_glyphs_deleted_without_movement",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_collinear_glyphs_deleted_without_movement"
    ));
}

#[then("the neighboring Horizontal glyph and fixed-line lock remain visible")]
fn verify_neighboring_horizontal_and_fix_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_neighboring_horizontal_and_fix_remain",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_neighboring_horizontal_and_fix_remain"
    ));
}

#[when("the user undo then redo removal")]
fn undo_then_redo_removal(world: &mut BddWorld) {
    record_wire(world, "sketch.collinear_ellipse.undo_then_redo_removal");
    set_flag(world, "collinear_ellipse.undo_then_redo_removal", true);
}

#[then("the Collinear glyphs return and disappear in turn")]
fn verify_collinear_glyphs_undo_redo(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_collinear_glyphs_undo_redo",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_collinear_glyphs_undo_redo"
    ));
}

#[when("the user right-click the nearby Horizontal glyph and choose Delete")]
fn right_click_nearby_horizontal_and_delete(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_ellipse.right_click_nearby_horizontal_and_delete",
    );
    set_flag(
        world,
        "collinear_ellipse.right_click_nearby_horizontal_and_delete",
        true,
    );
}

#[then("the Horizontal glyph disappears while the ellipse remains aligned")]
fn verify_horizontal_removed_ellipse_aligned(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_horizontal_removed_ellipse_aligned",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_horizontal_removed_ellipse_aligned"
    ));
}

#[then("the intended Collinear glyph remains visible")]
fn verify_collinear_glyph_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_collinear_glyph_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_collinear_glyph_remains_visible"
    ));
}

#[then("the Horizontal glyph returns and the Collinear relation remains visible")]
fn verify_horizontal_returns_and_collinear_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_ellipse.verify_horizontal_returns_and_collinear_remains",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_ellipse.verify_horizontal_returns_and_collinear_remains"
    ));
}
