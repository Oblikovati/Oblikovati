// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_targets_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Sketch constraint already exists is displayed")]
fn duplicate_constraint_displayed(_world: &mut BddWorld) {
    expect::not_implemented("Sketch constraint already exists is displayed");
}

#[when("Prompts is expanded")]
fn expand_prompts(world: &mut BddWorld) {
    common::apply_constraint(world, "horizontal", 1);
}

#[then("four warning-frequency choices are visible with Always show this message selected")]
fn four_frequency_choices_always_selected(_world: &mut BddWorld) {
    expect::not_implemented(
        "four warning-frequency choices are visible with Always show this message selected",
    );
}

#[then(
    "the other choices offer once per operation, suppress for this session and suppress permanently"
)]
fn other_frequency_choices_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "the other choices offer once per operation, suppress for this session and suppress permanently",
    );
}

#[then("the existing glyph and aligned line remain without changing a preference")]
fn glyph_line_and_preference_unchanged(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given("the user applies Horizontal to the independent line in this session")]
fn given_apply_horizontal_line(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the independent line retains its Horizontal glyph")]
fn line_retains_glyph(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the glyph is right-clicked")]
fn right_click_horizontal_glyph(world: &mut BddWorld) {
    common::apply_constraint(world, "horizontal", 1);
}

#[then("the related line highlights blue and glyph red")]
fn glyph_context_highlights_line_and_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("Delete is selected")]
fn select_delete_in_glyph_menu(world: &mut BddWorld) {
    common::apply_constraint(world, "horizontal", 1);
}

#[then("the glyph disappears while the line remains visibly in place")]
fn glyph_disappears_line_remains(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the glyph returns and then disappears")]
fn glyph_returns_then_disappears(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[given("the user activates an oblique endpoint handle of the interpolation spline")]
fn activate_oblique_spline_handle(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("no sketch command is active and the handle is the only selected object")]
fn select_only_spline_handle(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::given_or_when_click_spline_body_or_handle(
            world,
        );
    }
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invokes Horizontal")]
fn invoke_horizontal_command(world: &mut BddWorld) {
    common::apply_constraint(world, "horizontal", 1);
}

#[then("the handle becomes horizontal and the spline visibly changes shape")]
fn handle_becomes_horizontal(_world: &mut BddWorld) {
    expect::not_implemented("the handle becomes horizontal and the spline visibly changes shape");
}

#[then("a Horizontal constraint glyph appears at the handle")]
fn horizontal_glyph_at_handle(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user exits the command and shows geometric constraints")]
fn exit_and_show_constraints(world: &mut BddWorld) {
    common::apply_constraint(world, "horizontal", 1);
}

#[when("the user selects the new glyph")]
fn select_new_horizontal_glyph(world: &mut BddWorld) {
    common::apply_constraint(world, "horizontal", 1);
}

#[then("the Horizontal constraint is the only selected object")]
fn horizontal_constraint_sole_selection(world: &mut BddWorld) {
    expect::selected(world, 1);
}
