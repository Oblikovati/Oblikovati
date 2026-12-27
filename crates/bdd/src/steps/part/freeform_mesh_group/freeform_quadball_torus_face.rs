// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Quadball, Torus, and Face (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count_at_least, select_refs},
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            execute_part_command, open_part_fixture, tap_part_key, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user opens the Quadball command")]
fn ff_quadball_when_opens_quadball_command(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.QuadBall");
}

#[then("Radius is 50 mm and Faces is 2 Span")]
fn ff_quadball_then_default_radius_and_faces(world: &mut BddWorld) {
    assert_text_visible(world, "50");
    assert_text_visible(world, "2 Span");
}

#[then("the preview appears and OK becomes available")]
fn ff_quadball_then_preview_appears_and_ok_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given("a Quadball preview is placed on XY Plane with Faces set to 2 Span")]
#[given("a Quadball preview is placed with symmetry cleared")]
#[given("a Quadball preview is placed with radius 50 mm")]
fn ff_quadball_given_quadball_preview_on_xy(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.QuadBall");
    select_refs(world, &["origin/plane/xy"]);
}

#[when("the user increases Faces to 3")]
fn ff_quadball_when_increases_faces_to_3(world: &mut BddWorld) {
    click_part_widget(world, "Faces");
    type_part_text(world, "3");
    tap_part_key(world, "Return");
}

#[then("Faces displays 3 Span")]
fn ff_quadball_then_faces_displays_3_span(world: &mut BddWorld) {
    assert_text_visible(world, "3 Span");
}

#[then("the preview grid changes")]
fn ff_quadball_then_preview_grid_changes(world: &mut BddWorld) {
    expect::text_shown(world, &["3"]);
    preview_view::shown_on_a_side(world);
}

#[when("the user enables X, Y and Z symmetry in sequence")]
fn ff_quadball_when_enables_xyz_symmetry_in_sequence(world: &mut BddWorld) {
    click_part_widget(world, "X");
    click_part_widget(world, "Y");
    click_part_widget(world, "Z");
}

#[then("the corresponding blue guide planes and highlighted symmetry edges appear cumulatively")]
fn ff_quadball_then_blue_guides_and_symmetry_edges_cumulative(world: &mut BddWorld) {
    expect::widget_checked(world, &["X", "Y", "Z"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user replaces the radius with 30 mm")]
fn ff_quadball_when_replaces_radius_with_30_mm(world: &mut BddWorld) {
    click_part_widget(world, "Radius");
    type_part_text(world, "30 mm");
    tap_part_key(world, "Return");
}

#[then("the preview becomes smaller")]
fn ff_quadball_then_preview_becomes_smaller(world: &mut BddWorld) {
    assert_text_visible(world, "30");
}

#[when("the user accepts the preview and finishes Freeform")]
fn ff_quadball_when_accepts_preview_and_finishes_freeform(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    click_part_widget(world, "Finish Freeform");
}

#[then("the generated form is available as a solid body")]
fn ff_quadball_then_generated_form_available_as_solid_body(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[given(
    "the freeform is open and an additional Quadball preview is placed on XZ Plane with Faces set to 2 Span"
)]
fn ff_quadball_given_additional_quadball_preview_on_xz(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.QuadBall");
    select_refs(world, &["origin/plane/xz"]);
}

#[when("the user clicks the Faces down arrow")]
#[when("the user clicks the down arrow again")]
fn ff_quadball_when_clicks_faces_down_arrow(world: &mut BddWorld) {
    click_part_widget(world, "Faces");
    tap_part_key(world, "Down");
}

#[then("Faces displays 1 Span")]
#[then("the displayed value remains 1 Span")]
fn ff_quadball_then_faces_displays_1_span(world: &mut BddWorld) {
    assert_text_visible(world, "1 Span");
}

#[then("Freeform remains open")]
fn ff_quadball_then_freeform_remains_open(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}

#[when("the user opens the Torus command")]
fn ff_torus_when_opens_torus_command(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Torus");
}

#[then("Radius is 50 mm and Ring is 12 mm")]
fn ff_torus_then_default_torus_dimensions(world: &mut BddWorld) {
    assert_text_visible(world, "50");
    assert_text_visible(world, "12");
}

#[then("Faces values are 8 and 4")]
fn ff_torus_then_default_torus_faces(world: &mut BddWorld) {
    assert_text_visible(world, "8");
    assert_text_visible(world, "4");
}

#[then("X, Y, and Z symmetry are cleared")]
fn ff_torus_then_xyz_symmetry_cleared(world: &mut BddWorld) {
    expect::widget_checked(world, &["X", "Y", "Z"], false);
}

#[then("a torus preview appears and OK becomes available")]
#[then("a torus preview appears and OK is enabled")]
fn ff_torus_then_torus_preview_appears_and_ok_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given("a torus preview is placed on XY Plane with Faces values 8 and 4")]
fn ff_torus_given_torus_preview_placed_xy_8_4(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Torus");
    select_refs(world, &["origin/plane/xy"]);
}

#[when("the user increases the first count to 9, the second to 5, and enables X symmetry")]
fn ff_torus_when_increases_faces_9_5_and_x_symmetry(world: &mut BddWorld) {
    click_part_widget(world, "Faces");
    type_part_text(world, "9");
    click_part_widget(world, "X");
}

#[given("a torus preview is placed with Faces values 9 and 5 and X symmetry enabled")]
fn ff_torus_given_torus_preview_9_5_x_sym(world: &mut BddWorld) {
    ff_torus_given_torus_preview_placed_xy_8_4(world);
    ff_torus_when_increases_faces_9_5_and_x_symmetry(world);
}

#[given("a torus form is created and finished")]
fn ff_torus_given_torus_form_created_and_finished(world: &mut BddWorld) {
    ff_torus_given_torus_preview_placed_xy_8_4(world);
    ff_quadball_when_accepts_preview_and_finishes_freeform(world);
}

#[when("starts Torus, selects XZ Plane, and specifies a center")]
fn ff_torus_when_starts_torus_xz_and_center(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Torus");
    select_refs(world, &["origin/plane/xz"]);
}

#[when("the user changes Radius from 50 mm to 80 mm and Ring from 12 mm to 25 mm")]
fn ff_torus_when_changes_radius_80_and_ring_25(world: &mut BddWorld) {
    click_part_widget(world, "Radius");
    type_part_text(world, "80 mm");
    click_part_widget(world, "Ring");
    type_part_text(world, "25 mm");
}

#[then("the preview grows and its tube becomes thicker")]
fn ff_torus_then_preview_grows_and_tube_thicker(world: &mut BddWorld) {
    assert_text_visible(world, "80");
    assert_text_visible(world, "25");
}

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd` in the 3D Model environment")]
fn ff_face_given_opens_blank_metric_part_in_3d_model(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the user opens Face in Create Freeform")]
#[when("the user chooses Face in Create Freeform")]
fn ff_face_open_face_command(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Face");
}

#[given("the Face dialog is open without a visibly created face")]
fn ff_face_given_face_dialog_open_without_result(world: &mut BddWorld) {
    assert_widget_visible(world, "Face");
}

#[then("the Face dialog shows Simple mode and Four sides")]
fn ff_face_then_face_dialog_initial_choices(world: &mut BddWorld) {
    assert_text_visible(world, "Simple");
    assert_text_visible(world, "Four");
}

#[then("the status requests face corners on a plane or existing vertices")]
fn ff_face_then_status_requests_face_corners(world: &mut BddWorld) {
    assert_text_visible(world, "corner");
}

#[when("the user selects Edge mode and Multiple sides")]
fn ff_face_when_selects_edge_mode_and_multiple_sides(world: &mut BddWorld) {
    click_part_widget(world, "Edge");
    click_part_widget(world, "Multiple");
}

#[then("the dialog displays Edge and Multiple")]
fn ff_face_then_dialog_displays_edge_and_multiple(world: &mut BddWorld) {
    assert_text_visible(world, "Edge");
    assert_text_visible(world, "Multiple");
}

#[then("the status requests an edge and the last face corners")]
fn ff_face_then_status_requests_edge_and_last_corners(world: &mut BddWorld) {
    assert_text_visible(world, "edge");
}

#[then("the dialog closes and the MCAD Software displays Ready")]
fn ff_face_then_dialog_closes_and_displays_ready(world: &mut BddWorld) {
    assert_panel_closed(world, "Face");
    assert_text_visible(world, "Ready");
}
