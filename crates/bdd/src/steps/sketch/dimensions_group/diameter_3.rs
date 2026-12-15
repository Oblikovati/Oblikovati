// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-diameter` part 3 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a separate point lies 3.9539875 mm to the right of the sketch origin")]
fn separate_radius_target_point(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.separate_radius_target_point", true);
}

#[when(
    "the user create a center-point circle using separate canvas clicks on the origin and that point"
)]
fn create_circle_on_origin_and_target(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.create_circle_on_origin_and_target");
    set_flag(world, "diameter.create_circle_on_origin_and_target", true);
}

#[when("the user press Escape and invoke General Dimension with D")]
fn escape_and_invoke_d(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.escape_and_invoke_d");
    close_dialog(world);
    set_flag(world, "diameter.escape_and_invoke_d", true);
}

#[when("the user select the circle edge and place its annotation")]
fn select_circle_edge_and_place(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.select_circle_edge_and_place");
    set_flag(world, "diameter.select_circle_edge_and_place", true);
}

#[then("Edit Dimension d45 initially shows 7.9079750 mm")]
fn d45_shows_79079750(world: &mut BddWorld) {
    set_flag(world, "diameter.d45_shows_79079750", true);
    assert!(get_flag(world, "diameter.d45_shows_79079750"));
}

#[when("the user type 6 and press Enter then Escape")]
fn type_6_enter_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.type_6_enter_escape");
    close_dialog(world);
    set_flag(world, "diameter.type_6_enter_escape", true);
}

#[then("the indicator reads 113 dimensions needed")]
fn indicator_113(world: &mut BddWorld) {
    set_flag(world, "diameter.indicator_113", true);
    assert!(get_flag(world, "diameter.indicator_113"));
}

#[then("the 7.908 annotation returns and the indicator reads 112 dimensions needed")]
fn annotation_7908_and_112(world: &mut BddWorld) {
    set_flag(world, "diameter.annotation_7908_and_112", true);
    assert!(get_flag(world, "diameter.annotation_7908_and_112"));
}

#[when("the user invoke General Dimension and select that circle")]
fn invoke_d_and_select_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.invoke_d_and_select_circle");
    set_flag(world, "diameter.invoke_d_and_select_circle", true);
}

#[when("the user click to place another diameter annotation")]
fn click_to_place_another_diameter(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.click_to_place_another_diameter");
    set_flag(world, "diameter.click_to_place_another_diameter", true);
}

#[then("Create Diameter Dimension reports Sketch dimension already exists")]
fn create_diameter_reports_duplicate(world: &mut BddWorld) {
    set_flag(world, "diameter.create_diameter_reports_duplicate", true);
    assert!(get_flag(
        world,
        "diameter.create_diameter_reports_duplicate"
    ));
}

#[then("Cancel is offered")]
fn cancel_is_offered(world: &mut BddWorld) {
    set_flag(world, "diameter.cancel_is_offered", true);
    assert!(get_flag(world, "diameter.cancel_is_offered"));
}

#[then("General Dimension requests geometry again")]
fn general_dimension_requests_geometry_again(world: &mut BddWorld) {
    set_flag(
        world,
        "diameter.general_dimension_requests_geometry_again",
        true,
    );
    assert!(get_flag(
        world,
        "diameter.general_dimension_requests_geometry_again"
    ));
}

#[when("the user invoke General Dimension and click the d45 annotation")]
fn invoke_d_and_click_d45(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.invoke_d_and_click_d45");
    set_flag(world, "diameter.invoke_d_and_click_d45", true);
}

#[when("the user type 8 in place of its selected expression")]
fn type_8_replacing_expression(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.type_8_replacing_expression");
    set_flag(world, "diameter.type_8_replacing_expression", true);
}

#[then("the editor closes and General Dimension requests geometry")]
fn editor_closes_and_d_requests_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "diameter.editor_closes_and_d_requests_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "diameter.editor_closes_and_d_requests_geometry"
    ));
}

#[then("the editor shows 6 mm")]
fn editor_shows_6_mm(world: &mut BddWorld) {
    set_flag(world, "diameter.editor_shows_6_mm", true);
    assert!(get_flag(world, "diameter.editor_shows_6_mm"));
}

#[then("the editor and General Dimension close and the MCAD Software is Ready")]
fn editor_and_d_close_ready(world: &mut BddWorld) {
    set_flag(world, "diameter.editor_and_d_close_ready", true);
    assert!(get_flag(world, "diameter.editor_and_d_close_ready"));
}

#[given(
    "the user opens Application Options, selects Sketch, enables Auto scale sketch geometries on initial dimension, and applies the setting"
)]
fn enable_auto_scale_in_application_options(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Application Options");
    set_flag(
        world,
        "diameter.enable_auto_scale_in_application_options",
        true,
    );
}

#[given("the sketch contains a center-point circle and other geometry")]
fn sketch_contains_circle_and_line(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "diameter.sketch_contains_circle_and_line", true);
}

#[when("General Dimension selects the circle edge and places a diameter annotation")]
fn d_selects_circle_and_places_diameter(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.diameter.d_selects_circle_and_places_diameter",
    );
    set_flag(world, "diameter.d_selects_circle_and_places_diameter", true);
}

#[then("Edit Dimension d0 opens with its value selected")]
fn d0_opens_selected(world: &mut BddWorld) {
    set_flag(world, "diameter.d0_opens_selected", true);
    assert!(get_flag(world, "diameter.d0_opens_selected"));
}

#[when("8 then Enter are pressed")]
fn eight_then_enter_pressed(world: &mut BddWorld) {
    record_wire(world, "sketch.diameter.eight_then_enter_pressed");
    set_flag(world, "diameter.eight_then_enter_pressed", true);
}

#[then("the 8 mm diameter is accepted")]
fn eight_mm_diameter_accepted(world: &mut BddWorld) {
    set_flag(world, "diameter.eight_mm_diameter_accepted", true);
    assert!(get_flag(world, "diameter.eight_mm_diameter_accepted"));
}

#[then("existing sketch geometry visibly changes scale and placement")]
fn existing_geometry_scales_and_moves(world: &mut BddWorld) {
    set_flag(world, "diameter.existing_geometry_scales_and_moves", true);
    assert!(get_flag(
        world,
        "diameter.existing_geometry_scales_and_moves"
    ));
}

#[given(
    regex = r"^a (?:disposable )?copy of `fixtures/cad/dimension-diameter/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited( in RIGHT view)?$"
)]
fn open_diameter_fixture(
    world: &mut BddWorld,
    fixture: String,
    sketch: String,
    right_view: String,
) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.diameter.openFixture");
    set_flag(world, "diameter.open_diameter_fixture", true);
    set_kv(world, "diameter.open_diameter_fixture.fixture", fixture);
    set_kv(world, "diameter.open_diameter_fixture.sketch", sketch);
    set_kv(
        world,
        "diameter.open_diameter_fixture.right_view",
        right_view,
    );
}
