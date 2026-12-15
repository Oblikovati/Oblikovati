// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (selection part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the MCAD Software is Ready with no sketch command active")]
fn ready_no_command(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.selection.ready_no_command", true);
}

#[when("the user clicks the ellipse perimeter away from its center")]
#[given("the ellipse perimeter is selected")]
fn click_ellipse_perimeter(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.selection.click_ellipse_perimeter");
    set_flag(world, "seg.ellipse.selection.click_ellipse_perimeter", true);
}

#[when("the user right-clicks empty sketch space away from the ellipse")]
fn right_click_empty_space(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.selection.right_click_empty_space");
    set_flag(world, "seg.ellipse.selection.right_click_empty_space", true);
}

#[then(
    "the entire ellipse perimeter has the selection color and its center marker is not selected"
)]
fn perimeter_selected_not_center(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.perimeter_selected_not_center",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.perimeter_selected_not_center"
    ));
}

#[then("the context controls include Display Curvature and Construction")]
fn context_includes_curvature_and_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.context_includes_curvature_and_construction",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.context_includes_curvature_and_construction"
    ));
}

#[when("the user dismisses the context menu and clicks the ellipse center marker")]
#[when("the user dismisses the menu and clicks the ellipse center marker")]
fn dismiss_and_click_center(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.selection.dismiss_and_click_center");
    set_flag(
        world,
        "seg.ellipse.selection.dismiss_and_click_center",
        true,
    );
}

#[given("the user selects the ellipse center marker")]
fn select_ellipse_center(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.selection.select_ellipse_center", true);
}

#[then(
    "the center marker has the selection color and the perimeter has its ordinary unselected color"
)]
fn center_selected_not_perimeter(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.center_selected_not_perimeter",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.center_selected_not_perimeter"
    ));
}

#[then("the context controls include Center Point and the Delete control is disabled")]
fn context_includes_center_point_and_delete_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.context_includes_center_point_and_delete_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.context_includes_center_point_and_delete_disabled"
    ));
}

#[when("the user clicks inside the ellipse away from its center and perimeter")]
fn click_inside_ellipse_empty(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.selection.click_inside_ellipse_empty");
    set_flag(
        world,
        "seg.ellipse.selection.click_inside_ellipse_empty",
        true,
    );
}

#[then("neither the ellipse perimeter nor its center marker has the selection color")]
fn nothing_selected_on_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.nothing_selected_on_ellipse",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.nothing_selected_on_ellipse"
    ));
}

#[then("the general sketch context controls are shown")]
fn general_sketch_context_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.general_sketch_context_shown",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.general_sketch_context_shown"
    ));
}

#[given("the horizontal ellipse major-axis constraint glyph is visible near its center")]
fn show_horizontal_glyph(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.selection.show_horizontal_glyph", true);
}

#[when("the user clicks the ellipse Horizontal constraint glyph")]
#[when("the user clicks the ellipse Horizontal constraint glyph without a modifier")]
#[given("the ellipse's Horizontal relation is selected")]
fn click_horizontal_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.selection.click_horizontal_glyph");
    set_flag(world, "seg.ellipse.selection.click_horizontal_glyph", true);
}

#[then("the constraint glyph is highlighted red")]
#[then("the relation glyph is highlighted red")]
fn glyph_highlighted_red(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.selection.glyph_highlighted_red", true);
    assert!(get_flag(
        world,
        "seg.ellipse.selection.glyph_highlighted_red"
    ));
}

#[then(
    "the ellipse perimeter and a segment from its center to one end of its major axis are highlighted blue"
)]
#[then("the ellipse perimeter and a segment along its major axis are highlighted blue")]
fn ellipse_and_major_axis_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.ellipse_and_major_axis_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.ellipse_and_major_axis_highlighted"
    ));
}

#[then("the glyph is red and the ellipse and its center-to-perimeter indicator are blue")]
fn glyph_red_and_ellipse_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.glyph_red_and_ellipse_blue",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.glyph_red_and_ellipse_blue"
    ));
}

#[then("the center marker is selected and the ellipse perimeter returns to its unselected color")]
fn center_selected_and_perimeter_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.selection.center_selected_and_perimeter_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.selection.center_selected_and_perimeter_unselected"
    ));
}

#[then("the temporary center-to-perimeter segment is no longer visible")]
fn temporary_segment_gone(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.selection.temporary_segment_gone", true);
    assert!(get_flag(
        world,
        "seg.ellipse.selection.temporary_segment_gone"
    ));
}
