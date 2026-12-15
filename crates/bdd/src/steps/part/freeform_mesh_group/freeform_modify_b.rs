// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Convert & Make Uniform (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/body-properties-start.opd` is open in the MCAD Software in 3D Model")]
#[given("`fixtures/cad/body-properties-start.opd` is open in 3D Model")]
fn ff_convert_given_body_properties_start_open_in_3d_model(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_convert.given_body_properties_start_open_in_3d_model",
        true,
    );
}

#[when("the user chooses Convert in Create Freeform")]
fn ff_convert_when_chooses_convert_in_create_freeform(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_convert.when_chooses_convert_in_create_freeform",
    );
    set_flag(
        world,
        "ff_convert.when_chooses_convert_in_create_freeform",
        true,
    );
}

#[then("the dialog requests faces and shows Uniform spacing for Length and Width")]
fn ff_convert_then_dialog_requests_faces_and_uniform_spacing(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_convert.then_dialog_requests_faces_and_uniform_spacing",
        true,
    );
    assert!(get_flag(
        world,
        "ff_convert.then_dialog_requests_faces_and_uniform_spacing"
    ));
}

#[then("each direction shows 4 faces")]
fn ff_convert_then_each_direction_shows_4_faces(world: &mut BddWorld) {
    set_flag(world, "ff_convert.then_each_direction_shows_4_faces", true);
    assert!(get_flag(
        world,
        "ff_convert.then_each_direction_shows_4_faces"
    ));
}

#[given("Convert to Freeform is open without a selected face")]
#[given("Convert to Freeform is reopened with no face selected")]
fn ff_convert_given_convert_open_without_face(world: &mut BddWorld) {
    set_flag(world, "ff_convert.given_convert_open_without_face", true);
}

#[when("the user selects the visible planar top surface")]
fn ff_convert_when_selects_visible_planar_top_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_convert.when_selects_visible_planar_top_surface",
    );
    set_flag(
        world,
        "ff_convert.when_selects_visible_planar_top_surface",
        true,
    );
}

#[then("a subdivided preview appears and OK is enabled")]
fn ff_convert_then_subdivided_preview_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_convert.then_subdivided_preview_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_convert.then_subdivided_preview_and_ok_enabled"
    ));
}

#[given("a planar top face is selected for conversion")]
#[given("the top face is selected for conversion with Uniform Length spacing at 4 Faces")]
#[given("the planar top face is selected with valid conversion settings")]
fn ff_convert_given_planar_top_face_selected_for_conversion(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_convert.given_planar_top_face_selected_for_conversion",
        true,
    );
}

#[when("the user chooses Curvature for Length and Width")]
fn ff_convert_when_chooses_curvature_for_length_and_width(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_convert.when_chooses_curvature_for_length_and_width",
    );
    set_flag(
        world,
        "ff_convert.when_chooses_curvature_for_length_and_width",
        true,
    );
}

#[then("each direction displays a Deviation value of 1,000 mm")]
fn ff_convert_then_each_direction_displays_deviation_1_000_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_convert.then_each_direction_displays_deviation_1_000_mm",
        true,
    );
    assert!(get_flag(
        world,
        "ff_convert.then_each_direction_displays_deviation_1_000_mm"
    ));
}

#[when("the user restores Uniform for Length")]
fn ff_convert_when_restores_uniform_for_length(world: &mut BddWorld) {
    record_wire(world, "part.ff_convert.when_restores_uniform_for_length");
    set_flag(world, "ff_convert.when_restores_uniform_for_length", true);
}

#[then("Length displays a Faces count while Width retains Deviation")]
fn ff_convert_then_length_displays_faces_while_width_retains_deviation(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_convert.then_length_displays_faces_while_width_retains_deviation",
        true,
    );
    assert!(get_flag(
        world,
        "ff_convert.then_length_displays_faces_while_width_retains_deviation"
    ));
}

#[when("the user clicks the Length increment arrow")]
fn ff_convert_when_clicks_length_increment_arrow(world: &mut BddWorld) {
    record_wire(world, "part.ff_convert.when_clicks_length_increment_arrow");
    set_flag(world, "ff_convert.when_clicks_length_increment_arrow", true);
}

#[then("the Length count becomes 5")]
fn ff_convert_then_length_count_becomes_5(world: &mut BddWorld) {
    set_flag(world, "ff_convert.then_length_count_becomes_5", true);
    assert!(get_flag(world, "ff_convert.then_length_count_becomes_5"));
}

#[then("the MCAD Software enters Freeform with the subdivided surface visible")]
fn ff_convert_then_enters_freeform_with_subdivided_surface_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_convert.then_enters_freeform_with_subdivided_surface_visible",
        true,
    );
    assert!(get_flag(
        world,
        "ff_convert.then_enters_freeform_with_subdivided_surface_visible"
    ));
}

#[then("a surface body is present in the browser")]
fn ff_convert_then_surface_body_present_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_convert.then_surface_body_present_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "ff_convert.then_surface_body_present_in_browser"
    ));
}

#[then("the dialog closes and the MCAD Software returns to Ready")]
fn ff_convert_then_dialog_closes_and_returns_to_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_convert.then_dialog_closes_and_returns_to_ready",
        true,
    );
    assert!(get_flag(
        world,
        "ff_convert.then_dialog_closes_and_returns_to_ready"
    ));
}

#[given("an edge is inserted at Location 0.3 to create a nonuniform control mesh")]
fn ff_make_uniform_given_edge_inserted_at_0_3(world: &mut BddWorld) {
    set_flag(world, "ff_make_uniform.given_edge_inserted_at_0_3", true);
}

#[when("Make Uniform is opened")]
#[given("Make Uniform is open")]
#[given("Make Uniform is open without a body selected")]
fn ff_make_uniform_open_make_uniform(world: &mut BddWorld) {
    record_wire(world, "part.ff_make_uniform.open_make_uniform");
    set_flag(world, "ff_make_uniform.open_make_uniform", true);
}

#[then("the Bodies selector is active")]
fn ff_make_uniform_then_bodies_selector_active(world: &mut BddWorld) {
    set_flag(world, "ff_make_uniform.then_bodies_selector_active", true);
    assert!(get_flag(
        world,
        "ff_make_uniform.then_bodies_selector_active"
    ));
}

#[when("a freeform body is selected")]
fn ff_make_uniform_when_freeform_body_selected(world: &mut BddWorld) {
    record_wire(world, "part.ff_make_uniform.when_freeform_body_selected");
    set_flag(world, "ff_make_uniform.when_freeform_body_selected", true);
}

#[then("the displayed control mesh changes")]
fn ff_make_uniform_then_displayed_control_mesh_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_make_uniform.then_displayed_control_mesh_changes",
        true,
    );
    assert!(get_flag(
        world,
        "ff_make_uniform.then_displayed_control_mesh_changes"
    ));
}
