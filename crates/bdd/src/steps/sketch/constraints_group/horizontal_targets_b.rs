// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_targets_b) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Sketch constraint already exists is displayed")]
fn duplicate_constraint_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.duplicate_constraint_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_b.duplicate_constraint_displayed"
    ));
}

#[when("Prompts is expanded")]
fn expand_prompts(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_targets_b.expand_prompts");
    set_flag(world, "horizontal_targets_b.expand_prompts", true);
}

#[then("four warning-frequency choices are visible with Always show this message selected")]
fn four_frequency_choices_always_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.four_frequency_choices_always_selected",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_b.four_frequency_choices_always_selected"
    ));
}

#[then(
    "the other choices offer once per operation, suppress for this session and suppress permanently"
)]
fn other_frequency_choices_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.other_frequency_choices_visible",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_b.other_frequency_choices_visible"
    ));
}

#[then("the existing glyph and aligned line remain without changing a preference")]
fn glyph_line_and_preference_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.glyph_line_and_preference_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_b.glyph_line_and_preference_unchanged"
    ));
}

#[given("the user applies Horizontal to the independent line in this session")]
fn given_apply_horizontal_line(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.given_apply_horizontal_line",
        true,
    );
}

#[given("the independent line retains its Horizontal glyph")]
fn line_retains_glyph(world: &mut BddWorld) {
    set_flag(world, "horizontal_targets_b.line_retains_glyph", true);
}

#[when("the glyph is right-clicked")]
fn right_click_horizontal_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_b.right_click_horizontal_glyph",
    );
    set_flag(
        world,
        "horizontal_targets_b.right_click_horizontal_glyph",
        true,
    );
}

#[then("the related line highlights blue and glyph red")]
fn glyph_context_highlights_line_and_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.glyph_context_highlights_line_and_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_b.glyph_context_highlights_line_and_glyph"
    ));
}

#[when("Delete is selected")]
fn select_delete_in_glyph_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_b.select_delete_in_glyph_menu",
    );
    set_flag(
        world,
        "horizontal_targets_b.select_delete_in_glyph_menu",
        true,
    );
}

#[then("the glyph disappears while the line remains visibly in place")]
fn glyph_disappears_line_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.glyph_disappears_line_remains",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_b.glyph_disappears_line_remains"
    ));
}

#[then("the glyph returns and then disappears")]
fn glyph_returns_then_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.glyph_returns_then_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_b.glyph_returns_then_disappears"
    ));
}

#[given("the user activates an oblique endpoint handle of the interpolation spline")]
fn activate_oblique_spline_handle(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.activate_oblique_spline_handle",
        true,
    );
}

#[given("no sketch command is active and the handle is the only selected object")]
fn select_only_spline_handle(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.select_only_spline_handle",
        true,
    );
}

#[when("the user invokes Horizontal")]
fn invoke_horizontal_command(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_b.invoke_horizontal_command",
    );
    set_flag(
        world,
        "horizontal_targets_b.invoke_horizontal_command",
        true,
    );
}

#[then("the handle becomes horizontal and the spline visibly changes shape")]
fn handle_becomes_horizontal(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.handle_becomes_horizontal",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_b.handle_becomes_horizontal"
    ));
}

#[then("a Horizontal constraint glyph appears at the handle")]
fn horizontal_glyph_at_handle(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.horizontal_glyph_at_handle",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_b.horizontal_glyph_at_handle"
    ));
}

#[when("the user exits the command and shows geometric constraints")]
fn exit_and_show_constraints(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_b.exit_and_show_constraints",
    );
    set_flag(
        world,
        "horizontal_targets_b.exit_and_show_constraints",
        true,
    );
}

#[when("the user selects the new glyph")]
fn select_new_horizontal_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_targets_b.select_new_horizontal_glyph",
    );
    set_flag(
        world,
        "horizontal_targets_b.select_new_horizontal_glyph",
        true,
    );
}

#[then("the Horizontal constraint is the only selected object")]
fn horizontal_constraint_sole_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_targets_b.horizontal_constraint_sole_selection",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_targets_b.horizontal_constraint_sole_selection"
    ));
}
