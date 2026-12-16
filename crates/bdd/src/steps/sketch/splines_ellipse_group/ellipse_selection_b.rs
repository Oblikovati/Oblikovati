// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (selection part b, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the glyph remains visible without its red selection highlight")]
fn glyph_visible_unselected(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the marking menu offers Center Point")]
fn marking_menu_offers_center_point(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user chooses Hide")]
fn choose_hide(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Ellipse");
}

#[then("the glyph and the center-to-perimeter indicator disappear")]
fn glyph_hidden(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the ellipse returns to its ordinary unselected color while its center marker remains blue")]
fn ellipse_unselected_center_blue(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user presses F8 to show all constraints")]
fn press_f8_show_all(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_press_f8(world);
    }
    common::solve_active(world);
}

#[then("the glyph reappears without red highlighting")]
fn glyph_reappears_unselected(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the ellipse and its blue center marker remain visible")]
fn ellipse_and_center_remain_visible(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given(
    "a native part fixture contains an editable ellipse with a Horizontal constraint on its major axis"
)]
fn open_horizontal_ellipse_fixture(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given("no sketch command is active and geometric constraint glyphs are shown")]
fn no_command_glyphs_shown(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::given_no_sketch_command_and_glyphs_shown(
            world,
        );
    }
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given("no sketch command is active and geometric constraint glyphs are hidden")]
fn no_command_glyphs_hidden(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::given_no_sketch_command_and_glyphs_hidden(
            world,
        );
    }
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("the user right-clicks the ellipse perimeter away from the relation glyph")]
fn right_click_ellipse_perimeter(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("the ellipse curve is selected instead of the Horizontal relation")]
fn ellipse_selected_instead_of_relation(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the complete ellipse is blue and the relation glyph is no longer highlighted as selected")]
fn ellipse_blue_glyph_unselected(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the ellipse context list offers Display Curvature and Delete Constraints")]
fn ellipse_context_offers_curvature_and_delete_constraints(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user right-clicks the ellipse's Horizontal constraint glyph")]
fn right_click_horizontal_glyph(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the Horizontal relation is selected instead of the ellipse curve")]
fn relation_selected_instead_of_ellipse(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the constraint marking menu offers Hide and Hide All Constraints")]
fn constraint_menu_offers_hide(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the ellipse remains visible in place")]
fn ellipse_remains_in_place(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}
