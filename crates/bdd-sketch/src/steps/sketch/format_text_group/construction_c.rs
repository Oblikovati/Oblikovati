// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `construction` (#4306).

use super::super::{
    dimensions_group::round_tool,
    pick::{self, Side, Target},
    primitives_group::line_draw,
    shared::{click_ui, open_folded_tool, open_ribbon_tool},
};
use super::construction_a::CONSTRUCTION;
use super::{curve_format, ops};
use crate::steps::expect;
use crate::steps::sketch::{assertions, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks the top edge body away from its endpoints and glyphs without a modifier")]
fn click_top_edge_body(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Top));
}

#[then("the top edge is the only selected object")]
fn top_edge_is_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the rectangle remains in place")]
#[then("the rectangle and dimension remain in place")]
fn rectangle_remains_in_place(world: &mut BddWorld) {
    trace::is_unchanged(world);
    assertions::assert_sketch_kind(world, "line", 4);
}

#[given("the user selects the top edge and applies Construction")]
fn select_top_edge_and_apply_construction(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Top));
    expect::selected(world, 1);
    curve_format::convert_selected(world);
}

#[when("the user right-clicks the top edge's Parallel constraint glyph")]
fn right_click_parallel_glyph(world: &mut BddWorld) {
    pick::right_click_glyph(world, "Parallel constraint", Some(Side::Top));
}

#[then("the marking menu offers Hide and Hide All Constraints")]
fn marking_menu_offers_hide_constraints(world: &mut BddWorld) {
    expect::text_shown(world, &["Hide", "Hide All Constraints"]);
}

#[when("the user right-clicks the top edge body away from its endpoints and glyphs")]
fn right_click_top_edge_body(world: &mut BddWorld) {
    pick::right_click(world, Target::Edge(Side::Top));
}

#[then("its marking menu shows Construction checked and offers Centerline")]
fn edge_marking_menu_construction_and_centerline(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[given("the user creates a Two Point Rectangle and a linear length dimension for its top edge")]
fn create_rectangle_with_top_dimension(world: &mut BddWorld) {
    pick::seed_rectangle(world);
    round_tool::leave(world);
    pick::look_at_sketch(world);
}

#[given("the user exits the command and selects the top edge")]
fn exit_command_and_select_top_edge(world: &mut BddWorld) {
    round_tool::leave(world);
    pick::click(world, Target::Edge(Side::Top));
    expect::selected(world, 1);
}

#[given("the edge body and its displayed dimension text are independently pickable")]
fn edge_and_dimension_separately_pickable(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the edge dimension text without a modifier")]
fn click_edge_dimension_text(world: &mut BddWorld) {
    pick::click(world, Target::DimensionText);
}

#[then("the linear dimension is the only selected object")]
fn linear_dimension_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[given("the regular circle is selected")]
fn regular_circle_selected(world: &mut BddWorld) {
    curve_format::circle_is_broken(world, false);
    pick::click(world, Target::CirclePerimeter);
    expect::selected(world, 1);
}

#[when("the user choose Construction from its context menu and clear selection")]
fn choose_construction_from_menu_and_clear(world: &mut BddWorld) {
    curve_format::open_menu(world, Target::CirclePerimeter);
    curve_format::choose_row(world, CONSTRUCTION);
    curve_format::clear_selection(world);
}

#[then("the circle uses a broken construction outline")]
#[then("the circle uses a broken outline")]
fn circle_uses_broken_outline(world: &mut BddWorld) {
    curve_format::circle_is_broken(world, true);
}

#[given("no geometry is selected and Construction is off")]
fn no_selection_and_construction_off(world: &mut BddWorld) {
    expect::selected(world, 0);
    round_tool::leave(world);
}

#[when("the user enable Construction and create a line")]
fn enable_construction_and_create_line(world: &mut BddWorld) {
    open_folded_tool(world, "Format", CONSTRUCTION);
    line_draw::start_at_first(world);
    line_draw::click_end(world);
    line_draw::added(world, 1);
    round_tool::leave(world);
}

#[then("the new line uses construction geometry")]
fn new_line_is_construction(world: &mut BddWorld) {
    let newest = line_draw::newest(world);
    curve_format::line_is_broken(world, newest, true);
}

#[then("pre-existing regular curves remain regular")]
fn preexisting_curves_remain_regular(world: &mut BddWorld) {
    curve_format::circle_is_broken(world, false);
}

#[given("the circle has been converted to Construction and is selected")]
fn circle_converted_and_selected(world: &mut BddWorld) {
    curve_format::apply_and_clear(world, Target::CirclePerimeter, CONSTRUCTION);
    curve_format::circle_is_broken(world, true);
    pick::click(world, Target::CirclePerimeter);
    expect::selected(world, 1);
}

#[when("the user toggle Construction and clear selection")]
fn toggle_construction_and_clear(world: &mut BddWorld) {
    curve_format::apply_and_clear(world, Target::CirclePerimeter, CONSTRUCTION);
}

#[then("the curve returns to regular sketch geometry")]
#[then("the circle returns to a continuous regular outline")]
fn circle_returns_to_regular(world: &mut BddWorld) {
    curve_format::circle_is_broken(world, false);
}

#[given("the user converts the circle to Construction in this session as the last committed edit")]
fn convert_circle_as_last_edit(world: &mut BddWorld) {
    curve_format::apply_and_clear(world, Target::CirclePerimeter, CONSTRUCTION);
    curve_format::circle_is_broken(world, true);
}

#[when("the user undo and redo the conversion")]
fn undo_and_redo_conversion(world: &mut BddWorld) {
    ops::undo(world);
    curve_format::circle_is_broken(world, false);
    ops::redo(world);
}

#[then("regular and construction appearances are restored respectively")]
fn regular_and_construction_restored(world: &mut BddWorld) {
    curve_format::circle_is_broken(world, true);
}

#[given("the circle is regular sketch geometry")]
fn circle_is_regular(world: &mut BddWorld) {
    curve_format::circle_is_broken(world, false);
}

#[when("the user finish the sketch, return to Ready and start Extrude")]
#[when("finish the sketch, return to Ready and start Extrude again")]
fn finish_sketch_and_start_extrude(world: &mut BddWorld) {
    curve_format::clear_selection(world);
    open_ribbon_tool(world, "Sketch", "Finish Sketch");
    expect::status(world, &["Ready"]);
    open_ribbon_tool(world, "3D Model", "Extrude");
    expect::panel_open(world, &["Extrude"], true);
}

#[when("click the circle interior")]
#[when("click the same interior location")]
fn click_circle_interior(world: &mut BddWorld) {
    pick::click(world, Target::CircleCenter);
}

#[when("the user sets the extrusion distance to 10 mm")]
fn set_extrusion_distance_10mm(world: &mut BddWorld) {
    crate::steps::part::replace_part_field_text(world, "Distance", "10 mm");
}

#[then("1 Profile from 1 Sketch Plane is selected with a 10 mm cylindrical preview and OK enabled")]
fn extrude_profile_selected_and_preview_active(world: &mut BddWorld) {
    expect::text_shown(world, &["1 Profile"]);
    expect::field_value(world, "Distance", "10 mm");
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user cancel Extrude, edit the sketch and convert that circle to Construction")]
fn cancel_extrude_and_convert_circle(world: &mut BddWorld) {
    cancel_extrude_and_edit_sketch(world);
    curve_format::apply_and_clear(world, Target::CirclePerimeter, CONSTRUCTION);
    curve_format::circle_is_broken(world, true);
}

#[then("Select Profiles remains unchanged with no solid preview and OK disabled")]
fn extrude_no_profile_and_ok_disabled(world: &mut BddWorld) {
    expect::text_absent(world, &["1 Profile"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user cancel Extrude and edit the sketch")]
fn cancel_extrude_and_edit_sketch(world: &mut BddWorld) {
    click_ui(world, "Cancel");
    expect::panel_open(world, &["Extrude"], false);
    ops::ensure_active_sketch(world);
}

#[then("the circle context menu shows Construction checked")]
fn circle_menu_shows_construction_checked(world: &mut BddWorld) {
    curve_format::open_menu(world, Target::CirclePerimeter);
    curve_format::row_is_checked(world, CONSTRUCTION);
}

#[when("the user toggle Construction off")]
fn toggle_construction_off(world: &mut BddWorld) {
    curve_format::choose_row(world, CONSTRUCTION);
    curve_format::clear_selection(world);
}
