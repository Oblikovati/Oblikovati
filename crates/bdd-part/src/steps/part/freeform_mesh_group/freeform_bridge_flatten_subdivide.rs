// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Bridge, Flatten, and Subdivide (#4305).

use super::{form_shape, newest_form, select_on_form};
use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_valid, select_refs},
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::FreeformGetCageArgs;

#[when("the user chooses Bridge")]
fn ff_bridge_when_chooses_bridge(world: &mut BddWorld) {
    click_part_widget(world, "Bridge");
}

#[then("the dialog shows Side1 and Side2 selectors, Faces 2, and Twists 0,00")]
fn ff_bridge_then_dialog_shows_default_bridge_controls(world: &mut BddWorld) {
    assert_text_visible(world, "Side1");
    assert_text_visible(world, "Side2");
    panel::field_holds(world, "Faces", "2");
    panel::field_holds(world, "Twists", "0,00");
}

#[then("the status requests connected faces or edges for Side 1")]
fn ff_bridge_then_status_requests_side_1(world: &mut BddWorld) {
    expect::status(world, &["Side 1"]);
}

#[given("Bridge is open")]
fn ff_bridge_given_bridge_is_open(world: &mut BddWorld) {
    click_part_widget(world, "Bridge");
    assert_widget_visible(world, "Bridge");
}

#[when("the user selects a face set for Side 1, activates Side 2, and selects another face set")]
fn ff_bridge_when_selects_both_sides(world: &mut BddWorld) {
    // Two faces on the top of the box. A tunnel from the top to the bottom would go along a corner
    // of the box, and Bridge refuses it.
    select_on_form(world, &["face/1"]);
    click_part_widget(world, "Side2");
    select_on_form(world, &["face/3"]);
}

#[then("both selections are highlighted")]
fn ff_bridge_then_both_selections_highlighted(world: &mut BddWorld) {
    expect::panel_open(world, &["Bridge"], true);
    preview_view::shown_on_a_side(world);
}

#[then("preview controls appear")]
fn ff_bridge_then_preview_controls_appear(world: &mut BddWorld) {
    expect::panel_open(world, &["Bridge"], true);
    expect::widget_enabled(world, &["OK"], true);
}

#[given("both sides are selected and the Bridge preview is valid")]
fn ff_bridge_given_both_sides_selected_and_valid(world: &mut BddWorld) {
    ff_bridge_given_bridge_is_open(world);
    ff_bridge_when_selects_both_sides(world);
}

#[when("the user increases Faces from 2 to 3 and clicks OK")]
fn ff_bridge_when_increases_faces_and_clicks_ok(world: &mut BddWorld) {
    click_part_widget(world, "Faces");
    type_part_text(world, "3");
    click_part_widget(world, "OK");
}

#[then("the dialog closes and the form visibly changes")]
fn ff_bridge_then_dialog_closes_and_form_visibly_changes(world: &mut BddWorld) {
    assert_panel_closed(world, "Bridge");
    form_shape::changed(world);
}

#[then("the MCAD Software returns to 3D Model with the changed form visible")]
fn ff_bridge_then_returns_to_3d_model_with_changed_form(world: &mut BddWorld) {
    form_shape::changed(world);
    assert_body_valid(world, 0);
}

#[given("Bridge is reopened with no sides selected")]
fn ff_bridge_given_bridge_reopened_empty(world: &mut BddWorld) {
    ff_bridge_given_bridge_is_open(world);
}

#[when("the user chooses Flatten")]
fn ff_flatten_when_chooses_flatten(world: &mut BddWorld) {
    click_part_widget(world, "Flatten");
}

#[then("Auto Fit is selected and OK is disabled")]
fn ff_flatten_then_auto_fit_selected_and_ok_disabled(world: &mut BddWorld) {
    panel::choice_is(world, "Direction", "Fit");
    assert_widget_disabled(world, "OK");
}

#[then("the status requests at least four vertices")]
fn ff_flatten_then_status_requests_at_least_four_vertices(world: &mut BddWorld) {
    expect::status(world, &["at least four vertices"]);
}

#[given("Flatten is open in Auto Fit mode")]
fn ff_flatten_given_flatten_open_in_auto_fit(world: &mut BddWorld) {
    click_part_widget(world, "Flatten");
    assert_text_visible(world, "Fit");
}

/// Three of the highest vertices, and a lower one that is not below them. Flatten has nothing to
/// move at one height, and vertices in one column would go to the same place.
fn vertices_off_one_plane(world: &BddWorld) -> [String; 4] {
    let client = world.client().expect("wire client");
    let args = FreeformGetCageArgs {
        id: newest_form(world),
    };
    let cage = client.freeform().get_cage(&args).expect("freeform.getCage");
    let places = cage.vertices.unwrap_or_default();
    let mut order: Vec<usize> = (0..places.len()).collect();
    order.sort_by(|a, b| places[*b][2].total_cmp(&places[*a][2]));
    let top = [0, 1, 2].map(|at| order[at]);
    let is_free = |at: &&usize| {
        let column = |vertex: usize| [places[vertex][0], places[vertex][1]];
        places[**at][2] < places[top[0]][2] && top.iter().all(|it| column(*it) != column(**at))
    };
    let lower = order.iter().find(is_free).expect("a lower vertex");
    [top[0], top[1], top[2], *lower].map(|vertex| format!("vertex/{vertex}"))
}

#[when("the user selects vertices on the form until the requirement is met")]
fn ff_flatten_when_selects_vertices_until_met(world: &mut BddWorld) {
    let vertices = vertices_off_one_plane(world);
    let vertices: Vec<&str> = vertices.iter().map(String::as_str).collect();
    select_on_form(world, &vertices);
}

#[given("at least four vertices are selected in Flatten")]
fn ff_flatten_given_at_least_four_vertices_selected(world: &mut BddWorld) {
    ff_flatten_given_flatten_open_in_auto_fit(world);
    ff_flatten_when_selects_vertices_until_met(world);
}

#[when("the user chooses Parallel Plane")]
fn ff_flatten_when_chooses_parallel_plane(world: &mut BddWorld) {
    click_part_widget(world, "Parallel Plane");
}

#[then("the Plane selector is active")]
fn ff_flatten_then_plane_selector_is_active(world: &mut BddWorld) {
    assert_text_visible(world, "Plane");
}

#[then("OK is disabled until a plane is selected")]
fn ff_flatten_then_ok_disabled_until_plane_selected(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the user selects XY Plane")]
fn ff_flatten_when_selects_xy_plane(world: &mut BddWorld) {
    select_refs(world, &["origin/plane/xy"]);
}

#[then("the selected-vertex preview changes")]
fn ff_flatten_then_selected_vertex_preview_changes(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given("Flatten is reopened without selected vertices")]
fn ff_flatten_given_flatten_reopened_without_selected_vertices(world: &mut BddWorld) {
    click_part_widget(world, "Flatten");
    assert_widget_visible(world, "Flatten");
}

#[when("the user chooses Subdivide")]
fn ff_subdivide_when_user_chooses_subdivide(world: &mut BddWorld) {
    click_part_widget(world, "Subdivide");
}

#[then("the dialog requests Faces and shows Width 2, Length 2, and Simple mode")]
fn ff_subdivide_then_subdivide_defaults(world: &mut BddWorld) {
    assert_text_visible(world, "Faces");
    panel::field_holds(world, "Width", "2");
    panel::field_holds(world, "Length", "2");
    panel::choice_is(world, "Insertion Mode", "Simple");
}

#[given("Subdivide is open with no selected face")]
fn ff_subdivide_given_subdivide_open_no_face(world: &mut BddWorld) {
    click_part_widget(world, "Subdivide");
    assert_widget_visible(world, "Subdivide");
}

#[when("the user selects a freeform face")]
fn ff_subdivide_when_user_selects_freeform_face(world: &mut BddWorld) {
    select_on_form(world, &["face/0"]);
}

#[then("OK is enabled and a subdivision preview appears")]
fn ff_subdivide_then_ok_enabled_and_subdivision_preview_appears(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user increases Width to 3")]
fn ff_subdivide_when_user_increases_width_to_3(world: &mut BddWorld) {
    panel::enter(world, "Width", "3");
}

#[then("Width displays 3")]
fn ff_subdivide_then_width_displays_3(world: &mut BddWorld) {
    panel::field_holds(world, "Width", "3");
}

#[given("Subdivide is open with a face selected, Width 3, and Length 2")]
fn ff_subdivide_given_subdivide_open_face_w3_l2(world: &mut BddWorld) {
    ff_subdivide_given_subdivide_open_no_face(world);
    ff_subdivide_when_user_selects_freeform_face(world);
    ff_subdivide_when_user_increases_width_to_3(world);
}

#[when("the user selects Exact")]
fn ff_subdivide_when_user_selects_exact(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    preview_view::keep_picture(world);
    panel::choose(world, "Insertion Mode", "Exact");
}

#[then("the displayed subdivision changes")]
fn ff_subdivide_then_displayed_subdivision_changes(world: &mut BddWorld) {
    panel::field_holds(world, "Insertion Mode", "Exact");
    preview_view::picture_changes(world, true);
}

#[then("the denser grid remains visible in Freeform")]
fn ff_subdivide_then_denser_grid_remains_visible_in_freeform(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
    form_shape::becomes(world, "more faces or a higher level", |old, new| {
        new.faces() > old.faces() || new.cage.level > old.cage.level
    });
}

#[given("a prior subdivision has been accepted on the form")]
fn ff_subdivide_given_prior_subdivision_accepted(world: &mut BddWorld) {
    ff_subdivide_given_subdivide_open_no_face(world);
    ff_subdivide_when_user_selects_freeform_face(world);
    click_part_widget(world, "OK");
    expect::dialog_open(world, false);
}

#[given("Subdivide is reopened with another face selected")]
fn ff_subdivide_given_subdivide_reopened_another_face(world: &mut BddWorld) {
    click_part_widget(world, "Subdivide");
    select_on_form(world, &["face/1"]);
}

#[then("the prior form remains visible")]
fn ff_subdivide_then_prior_form_remains_visible(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
    form_shape::unchanged(world);
}
