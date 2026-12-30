// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Convert to Freeform and Make Uniform (#4305).

use super::{form_shape, select_on_form};
use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::work_surface_count,
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            execute_part_command, open_part_fixture, tap_part_key,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/body-properties-start.opd` is open in the MCAD Software in 3D Model")]
#[given("`fixtures/cad/body-properties-start.opd` is open in 3D Model")]
fn ff_convert_given_body_properties_start_open_in_3d_model(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/body-properties-start.opd");
}

#[when("the user chooses Convert in Create Freeform")]
fn ff_convert_when_chooses_convert_in_create_freeform(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Convert");
}

#[then("the dialog requests faces and shows Uniform spacing for Length and Width")]
fn ff_convert_then_dialog_requests_faces_and_uniform_spacing(world: &mut BddWorld) {
    assert_widget_visible(world, "Face");
    panel::choice_is(world, "Length Spacing", "Uniform");
    panel::choice_is(world, "Width Spacing", "Uniform");
}

#[then("each direction shows 4 faces")]
fn ff_convert_then_each_direction_shows_4_faces(world: &mut BddWorld) {
    panel::field_holds(world, "Length Faces", "4");
    panel::field_holds(world, "Width Faces", "4");
}

#[given("Convert to Freeform is open without a selected face")]
#[given("Convert to Freeform is reopened with no face selected")]
fn ff_convert_given_convert_open_without_face(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Convert");
    assert_widget_visible(world, "Convert");
}

#[when("the user selects the visible planar top surface")]
fn ff_convert_when_selects_visible_planar_top_surface(world: &mut BddWorld) {
    let top = panel::top_face(world);
    panel::pick_faces(world, "Face", &[top]);
}

#[then("a subdivided preview appears and OK is enabled")]
fn ff_convert_then_subdivided_preview_and_ok_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given("a planar top face is selected for conversion")]
#[given("the top face is selected for conversion with Uniform Length spacing at 4 Faces")]
#[given("the planar top face is selected with valid conversion settings")]
fn ff_convert_given_planar_top_face_selected_for_conversion(world: &mut BddWorld) {
    ff_convert_given_convert_open_without_face(world);
    ff_convert_when_selects_visible_planar_top_surface(world);
}

#[when("the user chooses Curvature for Length and Width")]
fn ff_convert_when_chooses_curvature_for_length_and_width(world: &mut BddWorld) {
    panel::choose(world, "Length Spacing", "Curvature");
    panel::choose(world, "Width Spacing", "Curvature");
}

#[then("each direction displays a Deviation value of 1,000 mm")]
fn ff_convert_then_each_direction_displays_deviation_1_000_mm(world: &mut BddWorld) {
    panel::field_holds(world, "Length Deviation", "1.000 mm");
    panel::field_holds(world, "Width Deviation", "1.000 mm");
}

#[when("the user restores Uniform for Length")]
fn ff_convert_when_restores_uniform_for_length(world: &mut BddWorld) {
    panel::choose(world, "Length Spacing", "Uniform");
}

#[then("Length displays a Faces count while Width retains Deviation")]
fn ff_convert_then_length_displays_faces_while_width_retains_deviation(world: &mut BddWorld) {
    panel::field_holds(world, "Length Faces", "4");
    panel::field_holds(world, "Width Deviation", "1.000 mm");
}

#[when("the user clicks the Length increment arrow")]
fn ff_convert_when_clicks_length_increment_arrow(world: &mut BddWorld) {
    click_part_widget(world, "Length Faces");
    tap_part_key(world, "Up");
}

#[then("the Length count becomes 5")]
fn ff_convert_then_length_count_becomes_5(world: &mut BddWorld) {
    panel::field_holds(world, "Length Faces", "5");
}

#[then("the MCAD Software enters Freeform with the subdivided surface visible")]
fn ff_convert_then_enters_freeform_with_subdivided_surface_visible(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}

#[then("a surface body is present in the browser")]
fn ff_convert_then_surface_body_present_in_browser(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected surface body");
}

#[then("the dialog closes and the MCAD Software returns to Ready")]
fn ff_convert_then_dialog_closes_and_returns_to_ready(world: &mut BddWorld) {
    assert_panel_closed(world, "Convert");
    assert_text_visible(world, "Ready");
}

#[given("an edge is inserted at Location 0.3 to create a nonuniform control mesh")]
fn ff_make_uniform_given_edge_inserted_at_0_3(world: &mut BddWorld) {
    click_part_widget(world, "Insert Edge");
    select_on_form(world, &["edge/0"]);
    panel::enter(world, "Location", "0.3");
    click_part_widget(world, "OK");
    form_shape::becomes(world, "more faces", |old, new| new.faces() > old.faces());
}

#[when("Make Uniform is opened")]
#[given("Make Uniform is open")]
#[given("Make Uniform is open without a body selected")]
fn ff_make_uniform_open_make_uniform(world: &mut BddWorld) {
    click_part_widget(world, "Make Uniform");
}

#[then("the Bodies selector is active")]
fn ff_make_uniform_then_bodies_selector_active(world: &mut BddWorld) {
    assert_text_visible(world, "Bodies");
}

#[when("a freeform body is selected")]
fn ff_make_uniform_when_freeform_body_selected(world: &mut BddWorld) {
    select_on_form(world, &[""]);
}

#[then("the displayed control mesh changes")]
fn ff_make_uniform_then_displayed_control_mesh_changes(world: &mut BddWorld) {
    form_shape::changed(world);
}
