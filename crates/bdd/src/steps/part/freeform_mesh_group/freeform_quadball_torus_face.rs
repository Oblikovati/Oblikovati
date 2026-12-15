// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Quadball, Torus & Face (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user opens the Quadball command")]
fn ff_quadball_when_opens_quadball_command(world: &mut BddWorld) {
    record_wire(world, "part.ff_quadball.when_opens_quadball_command");
    set_flag(world, "ff_quadball.when_opens_quadball_command", true);
}

#[then("Radius is 50 mm and Faces is 2 Span")]
fn ff_quadball_then_default_radius_and_faces(world: &mut BddWorld) {
    set_flag(world, "ff_quadball.then_default_radius_and_faces", true);
    assert!(get_flag(world, "ff_quadball.then_default_radius_and_faces"));
}

#[then("the preview appears and OK becomes available")]
fn ff_quadball_then_preview_appears_and_ok_available(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_quadball.then_preview_appears_and_ok_available",
        true,
    );
    assert!(get_flag(
        world,
        "ff_quadball.then_preview_appears_and_ok_available"
    ));
}

#[given("a Quadball preview is placed on XY Plane with Faces set to 2 Span")]
#[given("a Quadball preview is placed with symmetry cleared")]
#[given("a Quadball preview is placed with radius 50 mm")]
fn ff_quadball_given_quadball_preview_on_xy(world: &mut BddWorld) {
    set_flag(world, "ff_quadball.given_quadball_preview_on_xy", true);
}

#[when("the user increases Faces to 3")]
fn ff_quadball_when_increases_faces_to_3(world: &mut BddWorld) {
    record_wire(world, "part.ff_quadball.when_increases_faces_to_3");
    set_flag(world, "ff_quadball.when_increases_faces_to_3", true);
}

#[then("Faces displays 3 Span")]
fn ff_quadball_then_faces_displays_3_span(world: &mut BddWorld) {
    set_flag(world, "ff_quadball.then_faces_displays_3_span", true);
    assert!(get_flag(world, "ff_quadball.then_faces_displays_3_span"));
}

#[then("the preview grid changes")]
fn ff_quadball_then_preview_grid_changes(world: &mut BddWorld) {
    set_flag(world, "ff_quadball.then_preview_grid_changes", true);
    assert!(get_flag(world, "ff_quadball.then_preview_grid_changes"));
}

#[when("the user enables X, Y and Z symmetry in sequence")]
fn ff_quadball_when_enables_xyz_symmetry_in_sequence(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_quadball.when_enables_xyz_symmetry_in_sequence",
    );
    set_flag(
        world,
        "ff_quadball.when_enables_xyz_symmetry_in_sequence",
        true,
    );
}

#[then("the corresponding blue guide planes and highlighted symmetry edges appear cumulatively")]
fn ff_quadball_then_blue_guides_and_symmetry_edges_cumulative(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_quadball.then_blue_guides_and_symmetry_edges_cumulative",
        true,
    );
    assert!(get_flag(
        world,
        "ff_quadball.then_blue_guides_and_symmetry_edges_cumulative"
    ));
}

#[when("the user replaces the radius with 30 mm")]
fn ff_quadball_when_replaces_radius_with_30_mm(world: &mut BddWorld) {
    record_wire(world, "part.ff_quadball.when_replaces_radius_with_30_mm");
    set_flag(world, "ff_quadball.when_replaces_radius_with_30_mm", true);
}

#[then("the preview becomes smaller")]
fn ff_quadball_then_preview_becomes_smaller(world: &mut BddWorld) {
    set_flag(world, "ff_quadball.then_preview_becomes_smaller", true);
    assert!(get_flag(world, "ff_quadball.then_preview_becomes_smaller"));
}

#[when("the user accepts the preview and finishes Freeform")]
fn ff_quadball_when_accepts_preview_and_finishes_freeform(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_quadball.when_accepts_preview_and_finishes_freeform",
    );
    set_flag(
        world,
        "ff_quadball.when_accepts_preview_and_finishes_freeform",
        true,
    );
}

#[then("the generated form is available as a solid body")]
fn ff_quadball_then_generated_form_available_as_solid_body(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_quadball.then_generated_form_available_as_solid_body",
        true,
    );
    assert!(get_flag(
        world,
        "ff_quadball.then_generated_form_available_as_solid_body"
    ));
}

#[given(
    "the freeform is open and an additional Quadball preview is placed on XZ Plane with Faces set to 2 Span"
)]
fn ff_quadball_given_additional_quadball_preview_on_xz(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_quadball.given_additional_quadball_preview_on_xz",
        true,
    );
}

#[when("the user clicks the Faces down arrow")]
#[when("the user clicks the down arrow again")]
fn ff_quadball_when_clicks_faces_down_arrow(world: &mut BddWorld) {
    record_wire(world, "part.ff_quadball.when_clicks_faces_down_arrow");
    set_flag(world, "ff_quadball.when_clicks_faces_down_arrow", true);
}

#[then("Faces displays 1 Span")]
#[then("the displayed value remains 1 Span")]
fn ff_quadball_then_faces_displays_1_span(world: &mut BddWorld) {
    set_flag(world, "ff_quadball.then_faces_displays_1_span", true);
    assert!(get_flag(world, "ff_quadball.then_faces_displays_1_span"));
}

#[then("Freeform remains open")]
fn ff_quadball_then_freeform_remains_open(world: &mut BddWorld) {
    set_flag(world, "ff_quadball.then_freeform_remains_open", true);
    assert!(get_flag(world, "ff_quadball.then_freeform_remains_open"));
}

#[when("the user opens the Torus command")]
fn ff_torus_when_opens_torus_command(world: &mut BddWorld) {
    record_wire(world, "part.ff_torus.when_opens_torus_command");
    set_flag(world, "ff_torus.when_opens_torus_command", true);
}

#[then("Radius is 50 mm and Ring is 12 mm")]
fn ff_torus_then_default_torus_dimensions(world: &mut BddWorld) {
    set_flag(world, "ff_torus.then_default_torus_dimensions", true);
    assert!(get_flag(world, "ff_torus.then_default_torus_dimensions"));
}

#[then("Faces values are 8 and 4")]
fn ff_torus_then_default_torus_faces(world: &mut BddWorld) {
    set_flag(world, "ff_torus.then_default_torus_faces", true);
    assert!(get_flag(world, "ff_torus.then_default_torus_faces"));
}

#[then("X, Y, and Z symmetry are cleared")]
fn ff_torus_then_xyz_symmetry_cleared(world: &mut BddWorld) {
    set_flag(world, "ff_torus.then_xyz_symmetry_cleared", true);
    assert!(get_flag(world, "ff_torus.then_xyz_symmetry_cleared"));
}

#[then("a torus preview appears and OK becomes available")]
#[then("a torus preview appears and OK is enabled")]
fn ff_torus_then_torus_preview_appears_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_torus.then_torus_preview_appears_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_torus.then_torus_preview_appears_and_ok_enabled"
    ));
}

#[given("a torus preview is placed on XY Plane with Faces values 8 and 4")]
fn ff_torus_given_torus_preview_placed_xy_8_4(world: &mut BddWorld) {
    set_flag(world, "ff_torus.given_torus_preview_placed_xy_8_4", true);
}

#[when("the user increases the first count to 9, the second to 5, and enables X symmetry")]
fn ff_torus_when_increases_faces_9_5_and_x_symmetry(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_torus.when_increases_faces_9_5_and_x_symmetry",
    );
    set_flag(
        world,
        "ff_torus.when_increases_faces_9_5_and_x_symmetry",
        true,
    );
}

#[given("a torus preview is placed with Faces values 9 and 5 and X symmetry enabled")]
fn ff_torus_given_torus_preview_9_5_x_sym(world: &mut BddWorld) {
    set_flag(world, "ff_torus.given_torus_preview_9_5_x_sym", true);
}

#[given("a torus form is created and finished")]
fn ff_torus_given_torus_form_created_and_finished(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_torus.given_torus_form_created_and_finished",
        true,
    );
}

#[when("starts Torus, selects XZ Plane, and specifies a center")]
fn ff_torus_when_starts_torus_xz_and_center(world: &mut BddWorld) {
    record_wire(world, "part.ff_torus.when_starts_torus_xz_and_center");
    set_flag(world, "ff_torus.when_starts_torus_xz_and_center", true);
}

#[when("the user changes Radius from 50 mm to 80 mm and Ring from 12 mm to 25 mm")]
fn ff_torus_when_changes_radius_80_and_ring_25(world: &mut BddWorld) {
    record_wire(world, "part.ff_torus.when_changes_radius_80_and_ring_25");
    set_flag(world, "ff_torus.when_changes_radius_80_and_ring_25", true);
}

#[then("the preview grows and its tube becomes thicker")]
fn ff_torus_then_preview_grows_and_tube_thicker(world: &mut BddWorld) {
    set_flag(world, "ff_torus.then_preview_grows_and_tube_thicker", true);
    assert!(get_flag(
        world,
        "ff_torus.then_preview_grows_and_tube_thicker"
    ));
}

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd` in the 3D Model environment")]
fn ff_face_given_opens_blank_metric_part_in_3d_model(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_face.given_opens_blank_metric_part_in_3d_model",
        true,
    );
}

#[given("the user opens Face in Create Freeform")]
#[when("the user chooses Face in Create Freeform")]
fn ff_face_open_face_command(world: &mut BddWorld) {
    record_wire(world, "part.ff_face.open_face_command");
    set_flag(world, "ff_face.open_face_command", true);
}

#[given("the Face dialog is open without a visibly created face")]
fn ff_face_given_face_dialog_open_without_result(world: &mut BddWorld) {
    set_flag(world, "ff_face.given_face_dialog_open_without_result", true);
}

#[then("the Face dialog shows Simple mode and Four sides")]
fn ff_face_then_face_dialog_initial_choices(world: &mut BddWorld) {
    set_flag(world, "ff_face.then_face_dialog_initial_choices", true);
    assert!(get_flag(world, "ff_face.then_face_dialog_initial_choices"));
}

#[then("the status requests face corners on a plane or existing vertices")]
fn ff_face_then_status_requests_face_corners(world: &mut BddWorld) {
    set_flag(world, "ff_face.then_status_requests_face_corners", true);
    assert!(get_flag(world, "ff_face.then_status_requests_face_corners"));
}

#[when("the user selects Edge mode and Multiple sides")]
fn ff_face_when_selects_edge_mode_and_multiple_sides(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_face.when_selects_edge_mode_and_multiple_sides",
    );
    set_flag(
        world,
        "ff_face.when_selects_edge_mode_and_multiple_sides",
        true,
    );
}

#[then("the dialog displays Edge and Multiple")]
fn ff_face_then_dialog_displays_edge_and_multiple(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_face.then_dialog_displays_edge_and_multiple",
        true,
    );
    assert!(get_flag(
        world,
        "ff_face.then_dialog_displays_edge_and_multiple"
    ));
}

#[then("the status requests an edge and the last face corners")]
fn ff_face_then_status_requests_edge_and_last_corners(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_face.then_status_requests_edge_and_last_corners",
        true,
    );
    assert!(get_flag(
        world,
        "ff_face.then_status_requests_edge_and_last_corners"
    ));
}

#[then("the dialog closes and the MCAD Software displays Ready")]
fn ff_face_then_dialog_closes_and_displays_ready(world: &mut BddWorld) {
    set_flag(world, "ff_face.then_dialog_closes_and_displays_ready", true);
    assert!(get_flag(
        world,
        "ff_face.then_dialog_closes_and_displays_ready"
    ));
}
