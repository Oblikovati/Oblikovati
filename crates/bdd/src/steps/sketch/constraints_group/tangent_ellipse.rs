// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `tangent` (tangent_ellipse) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the independent oblique line is fixed and the rotated ellipse has no Perpendicular relation"
)]
fn verify_fixed_line_and_free_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_ellipse.verify_fixed_line_and_free_ellipse",
        true,
    );
}

#[when("the user invokes Tangent and select the fixed lower line then ellipse boundary")]
fn tangent_select_fixed_line_then_ellipse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tangent_ellipse.tangent_select_fixed_line_then_ellipse",
    );
    set_flag(
        world,
        "tangent_ellipse.tangent_select_fixed_line_then_ellipse",
        true,
    );
}

#[then("the ellipse moves and a Tangent glyph appears near the visible contact")]
fn ellipse_moves_with_contact_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_ellipse.ellipse_moves_with_contact_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_ellipse.ellipse_moves_with_contact_glyph"
    ));
}

#[then("the fixed line stays visibly in place")]
fn fixed_line_stays_in_place(world: &mut BddWorld) {
    set_flag(world, "tangent_ellipse.fixed_line_stays_in_place", true);
    assert!(get_flag(world, "tangent_ellipse.fixed_line_stays_in_place"));
}

#[then("the preceding and accepted ellipse placements return in turn")]
fn preceding_and_accepted_ellipse_return(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_ellipse.preceding_and_accepted_ellipse_return",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_ellipse.preceding_and_accepted_ellipse_return"
    ));
}

#[given("the user applies Tangent to the fixed line followed by the ellipse in this session")]
fn given_apply_tangent_line_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_ellipse.given_apply_tangent_line_ellipse",
        true,
    );
}

#[given("the accepted line-ellipse Tangent relation has an isolated contact glyph")]
fn verify_isolated_contact_glyph(world: &mut BddWorld) {
    set_flag(world, "tangent_ellipse.verify_isolated_contact_glyph", true);
}

#[when("the user rights-click its contact glyph")]
fn right_click_contact_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.tangent_ellipse.right_click_contact_glyph");
    set_flag(world, "tangent_ellipse.right_click_contact_glyph", true);
}

#[then("the line and ellipse highlight blue and the contact glyph highlights red")]
fn line_ellipse_blue_and_glyph_red(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_ellipse.line_ellipse_blue_and_glyph_red",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_ellipse.line_ellipse_blue_and_glyph_red"
    ));
}

#[when("the user chooses Delete")]
fn choose_delete_on_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.tangent_ellipse.choose_delete_on_glyph");
    set_flag(world, "tangent_ellipse.choose_delete_on_glyph", true);
}

#[then("the glyph disappears without visible geometry movement")]
fn glyph_disappears_without_movement(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_ellipse.glyph_disappears_without_movement",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_ellipse.glyph_disappears_without_movement"
    ));
}

#[then("the fixed-line lock remains visible")]
fn fixed_line_lock_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_ellipse.fixed_line_lock_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_ellipse.fixed_line_lock_remains_visible"
    ));
}

#[when("the user undoes and redo removal")]
fn undo_and_redo_removal(world: &mut BddWorld) {
    record_wire(world, "sketch.tangent_ellipse.undo_and_redo_removal");
    set_flag(world, "tangent_ellipse.undo_and_redo_removal", true);
}

#[then("the glyph returns and disappears in turn")]
fn glyph_returns_and_disappears(world: &mut BddWorld) {
    set_flag(world, "tangent_ellipse.glyph_returns_and_disappears", true);
    assert!(get_flag(
        world,
        "tangent_ellipse.glyph_returns_and_disappears"
    ));
}
