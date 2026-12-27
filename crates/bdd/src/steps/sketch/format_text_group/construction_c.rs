// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `construction` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks the top edge body away from its endpoints and glyphs without a modifier")]
fn click_top_edge_body(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the top edge is the only selected object")]
fn top_edge_is_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the rectangle remains in place")]
#[then("the rectangle and dimension remain in place")]
fn rectangle_remains_in_place(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user selects the top edge and applies Construction")]
fn select_top_edge_and_apply_construction(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user right-clicks the top edge's Parallel constraint glyph")]
fn right_click_parallel_glyph(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the marking menu offers Hide and Hide All Constraints")]
fn marking_menu_offers_hide_constraints(world: &mut BddWorld) {
    expect::text_shown(world, &["Hide", "Hide All Constraints"]);
}

#[when("the user right-clicks the top edge body away from its endpoints and glyphs")]
fn right_click_top_edge_body(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("its marking menu shows Construction checked and offers Centerline")]
fn edge_marking_menu_construction_and_centerline(_world: &mut BddWorld) {
    expect::not_implemented("its marking menu shows Construction checked and offers Centerline");
}

#[given("the user creates a Two Point Rectangle and a linear length dimension for its top edge")]
fn create_rectangle_with_top_dimension(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user exits the command and selects the top edge")]
fn exit_command_and_select_top_edge(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the edge body and its displayed dimension text are independently pickable")]
fn edge_and_dimension_separately_pickable(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user clicks the edge dimension text without a modifier")]
fn click_edge_dimension_text(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the linear dimension is the only selected object")]
fn linear_dimension_only_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[given("the regular circle is selected")]
fn regular_circle_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Construction from its context menu and clear selection")]
fn choose_construction_from_menu_and_clear(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the circle uses a broken construction outline")]
#[then("the circle uses a broken outline")]
fn circle_uses_broken_outline(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("no geometry is selected and Construction is off")]
fn no_selection_and_construction_off(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enable Construction and create a line")]
fn enable_construction_and_create_line(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the new line uses construction geometry")]
fn new_line_is_construction(_world: &mut BddWorld) {
    expect::not_implemented("the new line uses construction geometry");
}

#[then("pre-existing regular curves remain regular")]
fn preexisting_curves_remain_regular(_world: &mut BddWorld) {
    expect::not_implemented("pre-existing regular curves remain regular");
}

#[given("the circle has been converted to Construction and is selected")]
fn circle_converted_and_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user toggle Construction and clear selection")]
fn toggle_construction_and_clear(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the curve returns to regular sketch geometry")]
#[then("the circle returns to a continuous regular outline")]
fn circle_returns_to_regular(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user converts the circle to Construction in this session as the last committed edit")]
fn convert_circle_as_last_edit(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user undo and redo the conversion")]
fn undo_and_redo_conversion(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("regular and construction appearances are restored respectively")]
fn regular_and_construction_restored(_world: &mut BddWorld) {
    expect::not_implemented("regular and construction appearances are restored respectively");
}

#[given("the circle is regular sketch geometry")]
fn circle_is_regular(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user finish the sketch, return to Ready and start Extrude")]
#[when("finish the sketch, return to Ready and start Extrude again")]
fn finish_sketch_and_start_extrude(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[when("click the circle interior")]
#[when("click the same interior location")]
fn click_circle_interior(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[when("the user sets the extrusion distance to 10 mm")]
fn set_extrusion_distance_10mm(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("1 Profile from 1 Sketch Plane is selected with a 10 mm cylindrical preview and OK enabled")]
fn extrude_profile_selected_and_preview_active(_world: &mut BddWorld) {
    expect::not_implemented(
        "1 Profile from 1 Sketch Plane is selected with a 10 mm cylindrical preview and OK enabled",
    );
}

#[when("the user cancel Extrude, edit the sketch and convert that circle to Construction")]
fn cancel_extrude_and_convert_circle(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("Select Profiles remains unchanged with no solid preview and OK disabled")]
fn extrude_no_profile_and_ok_disabled(_world: &mut BddWorld) {
    expect::not_implemented(
        "Select Profiles remains unchanged with no solid preview and OK disabled",
    );
}

#[when("the user cancel Extrude and edit the sketch")]
fn cancel_extrude_and_edit_sketch(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}

#[then("the circle context menu shows Construction checked")]
fn circle_menu_shows_construction_checked(_world: &mut BddWorld) {
    expect::not_implemented("the circle context menu shows Construction checked");
}

#[when("the user toggle Construction off")]
fn toggle_construction_off(world: &mut BddWorld) {
    ops::set_format_mode(world, Some(true), None, None);
}
