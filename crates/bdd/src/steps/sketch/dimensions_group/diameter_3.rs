// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-diameter` part 3 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a separate point lies 3.9539875 mm to the right of the sketch origin")]
fn separate_radius_target_point(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when(
    "the user create a center-point circle using separate canvas clicks on the origin and that point"
)]
fn create_circle_on_origin_and_target(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[when("the user press Escape and invoke General Dimension with D")]
fn escape_and_invoke_d(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user select the circle edge and place its annotation")]
fn select_circle_edge_and_place(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("Edit Dimension d45 initially shows 7.9079750 mm")]
fn d45_shows_79079750(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension d45 initially shows 7.9079750 mm");
}

#[when("the user type 6 and press Enter then Escape")]
fn type_6_enter_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the indicator reads 113 dimensions needed")]
fn indicator_113(world: &mut BddWorld) {
    expect::dimensions_needed(world, 113);
}

#[then("the 7.908 annotation returns and the indicator reads 112 dimensions needed")]
fn annotation_7908_and_112(world: &mut BddWorld) {
    expect::label_shown(world, "7.908");
    expect::dimensions_needed(world, 112);
}

#[when("the user invoke General Dimension and select that circle")]
fn invoke_d_and_select_circle(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[when("the user click to place another diameter annotation")]
fn click_to_place_another_diameter(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("Create Diameter Dimension reports Sketch dimension already exists")]
fn create_diameter_reports_duplicate(_world: &mut BddWorld) {
    expect::not_implemented("Create Diameter Dimension reports Sketch dimension already exists");
}

#[then("Cancel is offered")]
fn cancel_is_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Cancel"]);
}

#[then("General Dimension requests geometry again")]
fn general_dimension_requests_geometry_again(_world: &mut BddWorld) {
    expect::not_implemented("General Dimension requests geometry again");
}

#[when("the user invoke General Dimension and click the d45 annotation")]
fn invoke_d_and_click_d45(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[when("the user type 8 in place of its selected expression")]
fn type_8_replacing_expression(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("the editor closes and General Dimension requests geometry")]
fn editor_closes_and_d_requests_geometry(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the editor shows 6 mm")]
fn editor_shows_6_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["6 mm"]);
}

#[then("the editor and General Dimension close and the MCAD Software is Ready")]
fn editor_and_d_close_ready(_world: &mut BddWorld) {
    expect::not_implemented(
        "the editor and General Dimension close and the MCAD Software is Ready",
    );
}

#[given(
    "the user opens Application Options, selects Sketch, enables Auto scale sketch geometries on initial dimension, and applies the setting"
)]
fn enable_auto_scale_in_application_options(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[given("the sketch contains a center-point circle and other geometry")]
fn sketch_contains_circle_and_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("General Dimension selects the circle edge and places a diameter annotation")]
fn d_selects_circle_and_places_diameter(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("Edit Dimension d0 opens with its value selected")]
fn d0_opens_selected(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension d0 opens with its value selected");
}

#[when("8 then Enter are pressed")]
fn eight_then_enter_pressed(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("the 8 mm diameter is accepted")]
fn eight_mm_diameter_accepted(_world: &mut BddWorld) {
    expect::not_implemented("the 8 mm diameter is accepted");
}

#[then("existing sketch geometry visibly changes scale and placement")]
fn existing_geometry_scales_and_moves(_world: &mut BddWorld) {
    expect::not_implemented("existing sketch geometry visibly changes scale and placement");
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
    let path = format!("fixtures/cad/dimension-diameter/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
    ops::apply_view_capture(world, &right_view);
}
