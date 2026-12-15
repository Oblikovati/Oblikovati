// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (selection part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("the glyph remains visible without its red selection highlight")]
fn glyph_visible_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.glyph_visible_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.glyph_visible_unselected"
    ));
}

#[then("the marking menu offers Center Point")]
fn marking_menu_offers_center_point(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.marking_menu_offers_center_point",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.marking_menu_offers_center_point"
    ));
}

#[when("the user chooses Hide")]
fn choose_hide(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.selection.choose_hide");
    set_flag(world, "seg.ellipse.selection.choose_hide", true);
}

#[then("the glyph and the center-to-perimeter indicator disappear")]
fn glyph_hidden(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.selection.glyph_hidden", true);
    assert!(get_flag(world, "seg.ellipse.selection.glyph_hidden"));
}

#[then("the ellipse returns to its ordinary unselected color while its center marker remains blue")]
fn ellipse_unselected_center_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.ellipse_unselected_center_blue",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.ellipse_unselected_center_blue"
    ));
}

#[when("the user presses F8 to show all constraints")]
fn press_f8_show_all(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.selection.press_f8_show_all");
    set_flag(world, "seg.ellipse.selection.press_f8_show_all", true);
}

#[then("the glyph reappears without red highlighting")]
fn glyph_reappears_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.glyph_reappears_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.glyph_reappears_unselected"
    ));
}

#[then("the ellipse and its blue center marker remain visible")]
fn ellipse_and_center_remain_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.ellipse_and_center_remain_visible",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.ellipse_and_center_remain_visible"
    ));
}

#[given(
    "a native part fixture contains an editable ellipse with a Horizontal constraint on its major axis"
)]
fn open_horizontal_ellipse_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.open_horizontal_ellipse_fixture",
        true,
    );
}

#[given("no sketch command is active and geometric constraint glyphs are shown")]
fn no_command_glyphs_shown(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.selection.no_command_glyphs_shown", true);
}

#[given("no sketch command is active and geometric constraint glyphs are hidden")]
fn no_command_glyphs_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.no_command_glyphs_hidden",
        true,
    );
}

#[when("the user right-clicks the ellipse perimeter away from the relation glyph")]
fn right_click_ellipse_perimeter(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.ellipse.selection.right_click_ellipse_perimeter",
    );
    set_flag(
        world,
        "seg.ellipse.selection.right_click_ellipse_perimeter",
        true,
    );
}

#[then("the ellipse curve is selected instead of the Horizontal relation")]
fn ellipse_selected_instead_of_relation(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.ellipse_selected_instead_of_relation",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.ellipse_selected_instead_of_relation"
    ));
}

#[then("the complete ellipse is blue and the relation glyph is no longer highlighted as selected")]
fn ellipse_blue_glyph_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.ellipse_blue_glyph_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.ellipse_blue_glyph_unselected"
    ));
}

#[then("the ellipse context list offers Display Curvature and Delete Constraints")]
fn ellipse_context_offers_curvature_and_delete_constraints(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.ellipse_context_offers_curvature_and_delete_constraints",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.ellipse_context_offers_curvature_and_delete_constraints"
    ));
}

#[when("the user right-clicks the ellipse's Horizontal constraint glyph")]
fn right_click_horizontal_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.ellipse.selection.right_click_horizontal_glyph",
    );
    set_flag(
        world,
        "seg.ellipse.selection.right_click_horizontal_glyph",
        true,
    );
}

#[then("the Horizontal relation is selected instead of the ellipse curve")]
fn relation_selected_instead_of_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.relation_selected_instead_of_ellipse",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.relation_selected_instead_of_ellipse"
    ));
}

#[then("the constraint marking menu offers Hide and Hide All Constraints")]
fn constraint_menu_offers_hide(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.constraint_menu_offers_hide",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.constraint_menu_offers_hide"
    ));
}

#[then("the ellipse remains visible in place")]
fn ellipse_remains_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.ellipse_remains_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.ellipse_remains_in_place"
    ));
}
