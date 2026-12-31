// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (selection part b, #4306, #4430).

use super::common;
use super::ellipse_pick;
use crate::steps::{expect, sketch::dimensions_group::annotation};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the glyph remains visible without its red selection highlight")]
fn glyph_visible_unselected(world: &mut BddWorld) {
    ellipse_pick::glyph_is_plain(world);
}

#[then("the marking menu offers Center Point")]
fn marking_menu_offers_center_point(world: &mut BddWorld) {
    expect::text_shown(world, &["Center Point"]);
}

#[when("the user chooses Hide")]
fn choose_hide(world: &mut BddWorld) {
    annotation::choose_row(world, "Hide");
}

#[then("the glyph and the center-to-perimeter indicator disappear")]
fn glyph_hidden(world: &mut BddWorld) {
    ellipse_pick::glyph_is_away(world);
    ellipse_pick::indicator_is_shown(world, false);
}

#[then("the ellipse returns to its ordinary unselected color while its center marker remains blue")]
fn ellipse_unselected_center_blue(world: &mut BddWorld) {
    ellipse_pick::curve_is_blue(world, false);
    ellipse_pick::center_is_blue(world, true);
}

#[when("the user presses F8 to show all constraints")]
fn press_f8_show_all(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_press_f8(world);
    }
    common::tap_key_step(world, "F8");
}

#[then("the glyph reappears without red highlighting")]
fn glyph_reappears_unselected(world: &mut BddWorld) {
    ellipse_pick::glyph_is_plain(world);
}

#[then("the ellipse and its blue center marker remain visible")]
fn ellipse_and_center_remain_visible(world: &mut BddWorld) {
    ellipse_pick::center_is_blue(world, true);
    ellipse_pick::remains(world);
}

#[given(
    "a native part fixture contains an editable ellipse with a Horizontal constraint on its major axis"
)]
fn open_horizontal_ellipse_fixture(world: &mut BddWorld) {
    super::ellipse_fixture::open(world, "horizontal-selection-candidate");
    ellipse_pick::ready(world);
}

#[given("no sketch command is active and geometric constraint glyphs are shown")]
fn no_command_glyphs_shown(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::given_no_sketch_command_and_glyphs_shown(
            world,
        );
    }
    show_glyphs(world, "F8", true);
}

#[given("no sketch command is active and geometric constraint glyphs are hidden")]
fn no_command_glyphs_hidden(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::given_no_sketch_command_and_glyphs_hidden(
            world,
        );
    }
    show_glyphs(world, "F9", false);
}

/// Show or hide all marks with a key, as a user does it, and make sure that it worked.
pub(super) fn show_glyphs(world: &mut BddWorld, key: &str, shown: bool) {
    expect::status(world, &["Ready"]);
    common::tap_key_step(world, key);
    expect::constraint_glyphs(world, shown);
}

#[when("the user right-clicks the ellipse perimeter away from the relation glyph")]
fn right_click_ellipse_perimeter(world: &mut BddWorld) {
    ellipse_pick::right_click_near_curve(world);
}

#[then("the ellipse curve is selected instead of the Horizontal relation")]
#[then("the complete ellipse is blue and the relation glyph is no longer highlighted as selected")]
fn ellipse_selected_instead_of_relation(world: &mut BddWorld) {
    expect::selected(world, 1);
    ellipse_pick::curve_is_blue(world, true);
    ellipse_pick::glyph_is_plain(world);
    ellipse_pick::indicator_is_shown(world, false);
}

#[then("the ellipse context list offers Display Curvature and Delete Constraints")]
fn ellipse_context_offers_curvature_and_delete_constraints(world: &mut BddWorld) {
    expect::text_shown(world, &["Display Curvature", "Delete Constraints"]);
}

#[when("the user right-clicks the ellipse's Horizontal constraint glyph")]
fn right_click_horizontal_glyph(world: &mut BddWorld) {
    ellipse_pick::right_click_glyph(world);
}

#[then("the Horizontal relation is selected instead of the ellipse curve")]
fn relation_selected_instead_of_ellipse(world: &mut BddWorld) {
    expect::selected(world, 1);
    ellipse_pick::glyph_is_red(world);
}

#[then("the constraint marking menu offers Hide and Hide All Constraints")]
fn constraint_menu_offers_hide(world: &mut BddWorld) {
    expect::text_shown(world, &["Hide", "Hide All Constraints"]);
}

#[then("the ellipse remains visible in place")]
#[then("the ellipse remains in place")]
#[then("the construction ellipse remains in place")]
fn ellipse_remains_in_place(world: &mut BddWorld) {
    if world.sketch.kv.contains_key(super::ellipse_draw::FIXTURE) {
        ellipse_pick::remains(world);
    } else {
        crate::steps::sketch::assertions::assert_sketch_kind(world, "ellipse", 1);
    }
}
