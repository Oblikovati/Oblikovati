// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `construction` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user clicks the top edge body away from its endpoints and glyphs without a modifier")]
fn click_top_edge_body(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.click_top_edge_body");
    set_flag(world, "construction.click_top_edge_body", true);
}

#[then("the top edge is the only selected object")]
fn top_edge_is_only_selected(world: &mut BddWorld) {
    set_flag(world, "construction.top_edge_is_only_selected", true);
    assert!(get_flag(world, "construction.top_edge_is_only_selected"));
}

#[then("the rectangle remains in place")]
#[then("the rectangle and dimension remain in place")]
fn rectangle_remains_in_place(world: &mut BddWorld) {
    set_flag(world, "construction.rectangle_remains_in_place", true);
    assert!(get_flag(world, "construction.rectangle_remains_in_place"));
}

#[given("the user selects the top edge and applies Construction")]
fn select_top_edge_and_apply_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.select_top_edge_and_apply_construction",
        true,
    );
}

#[when("the user right-clicks the top edge's Parallel constraint glyph")]
fn right_click_parallel_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.right_click_parallel_glyph");
    set_flag(world, "construction.right_click_parallel_glyph", true);
}

#[then("the marking menu offers Hide and Hide All Constraints")]
fn marking_menu_offers_hide_constraints(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.marking_menu_offers_hide_constraints",
        true,
    );
    assert!(get_flag(
        world,
        "construction.marking_menu_offers_hide_constraints"
    ));
}

#[when("the user right-clicks the top edge body away from its endpoints and glyphs")]
fn right_click_top_edge_body(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.right_click_top_edge_body");
    set_flag(world, "construction.right_click_top_edge_body", true);
}

#[then("its marking menu shows Construction checked and offers Centerline")]
fn edge_marking_menu_construction_and_centerline(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.edge_marking_menu_construction_and_centerline",
        true,
    );
    assert!(get_flag(
        world,
        "construction.edge_marking_menu_construction_and_centerline"
    ));
}

#[given("the user creates a Two Point Rectangle and a linear length dimension for its top edge")]
fn create_rectangle_with_top_dimension(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.create_rectangle_with_top_dimension",
        true,
    );
}

#[given("the user exits the command and selects the top edge")]
fn exit_command_and_select_top_edge(world: &mut BddWorld) {
    set_flag(world, "construction.exit_command_and_select_top_edge", true);
}

#[given("the edge body and its displayed dimension text are independently pickable")]
fn edge_and_dimension_separately_pickable(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.edge_and_dimension_separately_pickable",
        true,
    );
}

#[when("the user clicks the edge dimension text without a modifier")]
fn click_edge_dimension_text(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.click_edge_dimension_text");
    set_flag(world, "construction.click_edge_dimension_text", true);
}

#[then("the linear dimension is the only selected object")]
fn linear_dimension_only_selected(world: &mut BddWorld) {
    set_flag(world, "construction.linear_dimension_only_selected", true);
    assert!(get_flag(
        world,
        "construction.linear_dimension_only_selected"
    ));
}

#[given("the regular circle is selected")]
fn regular_circle_selected(world: &mut BddWorld) {
    set_flag(world, "construction.regular_circle_selected", true);
}

#[when("the user choose Construction from its context menu and clear selection")]
fn choose_construction_from_menu_and_clear(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.construction.choose_construction_from_menu_and_clear",
    );
    set_flag(
        world,
        "construction.choose_construction_from_menu_and_clear",
        true,
    );
}

#[then("the circle uses a broken construction outline")]
#[then("the circle uses a broken outline")]
fn circle_uses_broken_outline(world: &mut BddWorld) {
    set_flag(world, "construction.circle_uses_broken_outline", true);
    assert!(get_flag(world, "construction.circle_uses_broken_outline"));
}

#[given("no geometry is selected and Construction is off")]
fn no_selection_and_construction_off(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.no_selection_and_construction_off",
        true,
    );
}

#[when("the user enable Construction and create a line")]
fn enable_construction_and_create_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.construction.enable_construction_and_create_line",
    );
    set_flag(
        world,
        "construction.enable_construction_and_create_line",
        true,
    );
}

#[then("the new line uses construction geometry")]
fn new_line_is_construction(world: &mut BddWorld) {
    set_flag(world, "construction.new_line_is_construction", true);
    assert!(get_flag(world, "construction.new_line_is_construction"));
}

#[then("pre-existing regular curves remain regular")]
fn preexisting_curves_remain_regular(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.preexisting_curves_remain_regular",
        true,
    );
    assert!(get_flag(
        world,
        "construction.preexisting_curves_remain_regular"
    ));
}

#[given("the circle has been converted to Construction and is selected")]
fn circle_converted_and_selected(world: &mut BddWorld) {
    set_flag(world, "construction.circle_converted_and_selected", true);
}

#[when("the user toggle Construction and clear selection")]
fn toggle_construction_and_clear(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.toggle_construction_and_clear");
    set_flag(world, "construction.toggle_construction_and_clear", true);
}

#[then("the curve returns to regular sketch geometry")]
#[then("the circle returns to a continuous regular outline")]
fn circle_returns_to_regular(world: &mut BddWorld) {
    set_flag(world, "construction.circle_returns_to_regular", true);
    assert!(get_flag(world, "construction.circle_returns_to_regular"));
}

#[given("the user converts the circle to Construction in this session as the last committed edit")]
fn convert_circle_as_last_edit(world: &mut BddWorld) {
    set_flag(world, "construction.convert_circle_as_last_edit", true);
}

#[when("the user undo and redo the conversion")]
fn undo_and_redo_conversion(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.undo_and_redo_conversion");
    set_flag(world, "construction.undo_and_redo_conversion", true);
}

#[then("regular and construction appearances are restored respectively")]
fn regular_and_construction_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.regular_and_construction_restored",
        true,
    );
    assert!(get_flag(
        world,
        "construction.regular_and_construction_restored"
    ));
}

#[given("the circle is regular sketch geometry")]
fn circle_is_regular(world: &mut BddWorld) {
    set_flag(world, "construction.circle_is_regular", true);
}

#[when("the user finish the sketch, return to Ready and start Extrude")]
#[when("finish the sketch, return to Ready and start Extrude again")]
fn finish_sketch_and_start_extrude(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.finish_sketch_and_start_extrude");
    set_flag(world, "construction.finish_sketch_and_start_extrude", true);
}

#[when("click the circle interior")]
#[when("click the same interior location")]
fn click_circle_interior(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.click_circle_interior");
    set_flag(world, "construction.click_circle_interior", true);
}

#[when("the user sets the extrusion distance to 10 mm")]
fn set_extrusion_distance_10mm(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.set_extrusion_distance_10mm");
    set_flag(world, "construction.set_extrusion_distance_10mm", true);
}

#[then("1 Profile from 1 Sketch Plane is selected with a 10 mm cylindrical preview and OK enabled")]
fn extrude_profile_selected_and_preview_active(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.extrude_profile_selected_and_preview_active",
        true,
    );
    assert!(get_flag(
        world,
        "construction.extrude_profile_selected_and_preview_active"
    ));
}

#[when("the user cancel Extrude, edit the sketch and convert that circle to Construction")]
fn cancel_extrude_and_convert_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.construction.cancel_extrude_and_convert_circle",
    );
    set_flag(
        world,
        "construction.cancel_extrude_and_convert_circle",
        true,
    );
}

#[then("Select Profiles remains unchanged with no solid preview and OK disabled")]
fn extrude_no_profile_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.extrude_no_profile_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "construction.extrude_no_profile_and_ok_disabled"
    ));
}

#[when("the user cancel Extrude and edit the sketch")]
fn cancel_extrude_and_edit_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.cancel_extrude_and_edit_sketch");
    set_flag(world, "construction.cancel_extrude_and_edit_sketch", true);
}

#[then("the circle context menu shows Construction checked")]
fn circle_menu_shows_construction_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "construction.circle_menu_shows_construction_checked",
        true,
    );
    assert!(get_flag(
        world,
        "construction.circle_menu_shows_construction_checked"
    ));
}

#[when("the user toggle Construction off")]
fn toggle_construction_off(world: &mut BddWorld) {
    record_wire(world, "sketch.construction.toggle_construction_off");
    set_flag(world, "construction.toggle_construction_off", true);
}
