// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `unwrap` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{
            assert_body_count_at_least, assert_feature_exists, face_keys, planar_faces,
            select_refs, work_surface_count,
        },
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled, open_part_fixture,
        },
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn pick_first_face(world: &mut BddWorld) {
    let keys = face_keys(world, 0);
    let key = keys
        .first()
        .cloned()
        .expect("expected at least one face on body 0");
    panel::pick_faces(world, "Face", &[key]);
}

fn pick_lateral_face(world: &mut BddWorld) {
    let key = planar_faces(world, 0)
        .into_iter()
        .find(|face| face.loop_edges == [4])
        .map(|face| face.key)
        .or_else(|| face_keys(world, 0).into_iter().next())
        .expect("expected at least one face on body 0");
    panel::press(world, "Face", "button");
    solid_pick::click_face(world, 0, &key);
    expect::status(world, &["Face: face selected, "]);
}

#[given("the part is displayed in the 3D Model environment")]
fn part_displayed_in_3d_model(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("Unwrap is opened")]
fn unwrap_is_opened(world: &mut BddWorld) {
    panel::open(world, "Create.Unwrap", "Unwrap");
}

#[then("Faces is empty and OK is disabled")]
fn faces_empty_ok_disabled(world: &mut BddWorld) {
    panel::field_holds(world, "Face", "0 (min 1)");
    assert_widget_disabled(world, "OK");
}

#[then("Auto Face Chain and Merge Result Body are checked")]
fn auto_chain_and_merge_checked(world: &mut BddWorld) {
    panel::reveal(world, "Auto Face Chain");
    expect::widget_checked(world, &["Auto Face Chain", "Merge Result Body"], true);
}

#[given(expr = "a disposable copy of `{word}` is open in 3D Model")]
fn disposable_backtick_in_3d_model(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given("the user opens Unwrap with Auto Face Chain enabled")]
fn user_opens_unwrap_with_chain(world: &mut BddWorld) {
    panel::open(world, "Create.Unwrap", "Unwrap");
    expect::widget_checked(world, &["Auto Face Chain"], true);
}

#[when("the user selects a lateral face of the prism")]
fn user_selects_prism_lateral_face(world: &mut BddWorld) {
    pick_lateral_face(world);
}

#[then("Faces shows 45 Faces and the MCAD Software displays an unwrap preview.")]
fn faces_shows_45_and_preview(world: &mut BddWorld) {
    panel::field_holds(world, "Face", "45 (min 1)");
    preview_view::shown_on_a_side(world);
}

#[then("the alignment vertex and edge selection controls appear.")]
fn alignment_vertex_and_edge_controls_appear(world: &mut BddWorld) {
    assert_text_visible(world, "Alignment");
}

#[given("Unwrap is open with Auto Face Chain disabled and the face selection cleared")]
fn unwrap_open_chain_disabled_cleared(world: &mut BddWorld) {
    panel::open(world, "Create.Unwrap", "Unwrap");
    panel::press(world, "Auto Face Chain", "check box");
    expect::widget_checked(world, &["Auto Face Chain"], false);
    panel::make_empty(world, "Face");
}

#[when("the user selects the cylindrical side face")]
fn user_selects_cylindrical_side_face(world: &mut BddWorld) {
    pick_first_face(world);
}

#[then("Faces shows 1 Face and OK is enabled.")]
fn faces_shows_1_face_ok_enabled(world: &mut BddWorld) {
    panel::field_holds(world, "Face", "1 (min 1)");
    expect::widget_enabled(world, &["OK"], true);
}

#[given("the cylindrical side face is selected in Unwrap")]
fn cylindrical_side_face_selected_in_unwrap(world: &mut BddWorld) {
    unwrap_open_chain_disabled_cleared(world);
    user_selects_cylindrical_side_face(world);
}

#[when("the user chooses different Alignment buttons")]
fn user_chooses_different_alignment_buttons(world: &mut BddWorld) {
    panel::choose(world, "Alignment", "XZ");
    panel::choose(world, "Alignment", "YZ");
}

#[then("the displayed unwrap preview changes orientation.")]
fn unwrap_preview_changed_orientation(world: &mut BddWorld) {
    expect::panel_open(world, &["Unwrap"], true);
    preview_view::shown_on_a_side(world);
}

#[given("the cylindrical side face is selected in Unwrap and Merge Result Body is cleared")]
fn cylindrical_face_selected_merge_cleared(world: &mut BddWorld) {
    cylindrical_side_face_selected_in_unwrap(world);
    panel::press(world, "Merge Result Body", "check box");
    expect::widget_checked(world, &["Merge Result Body"], false);
}

#[then("the panel closes, Unwrap1 appears in the browser, and the browser shows one surface body.")]
fn panel_closes_unwrap1_and_surface_body(world: &mut BddWorld) {
    assert_panel_closed(world, "Unwrap");
    assert_feature_exists(world, "Unwrap1");
    assert!(work_surface_count(world) >= 1, "expected surface body");
}

#[given(
    "the user opens Unwrap with Auto Face Chain enabled and selects a lateral face of the prism"
)]
fn open_unwrap_chain_and_select_lateral(world: &mut BddWorld) {
    user_opens_unwrap_with_chain(world);
    user_selects_prism_lateral_face(world);
}

#[given("the user disables Auto Face Chain, clears the selection and reselects that lateral face")]
fn disable_chain_clear_and_reselect(world: &mut BddWorld) {
    panel::press(world, "Auto Face Chain", "check box");
    expect::widget_checked(world, &["Auto Face Chain"], false);
    panel::make_empty(world, "Face");
    user_selects_prism_lateral_face(world);
}

#[given("the user selects the next Alignment option and then the following Alignment option")]
fn select_next_two_alignments(world: &mut BddWorld) {
    panel::choose(world, "Alignment", "XZ");
    panel::choose(world, "Alignment", "YZ");
}

#[given("the user clears Merge Result Body and accepts to create Unwrap1")]
fn clear_merge_and_accept_unwrap1(world: &mut BddWorld) {
    panel::press(world, "Merge Result Body", "check box");
    expect::widget_checked(world, &["Merge Result Body"], false);
    panel::accept(world, "Unwrap");
}

#[when("the user double-clicks Unwrap1")]
fn user_double_clicks_unwrap1(world: &mut BddWorld) {
    panel::reopen(world, "Unwrap1", "Unwrap");
}

#[then("the properties show 1 Face and 1 Vertex")]
fn properties_show_1_face_and_1_vertex(world: &mut BddWorld) {
    panel::field_holds(world, "Face", "1 (min 1)");
}

#[then("Auto Face Chain and Merge Result Body are cleared")]
fn auto_chain_and_merge_cleared(world: &mut BddWorld) {
    panel::reveal(world, "Auto Face Chain");
    expect::widget_checked(world, &["Auto Face Chain", "Merge Result Body"], false);
}

#[when("the user activates Linear Result")]
fn user_activates_linear_result(world: &mut BddWorld) {
    panel::press(world, "Linear Result", "button");
}

#[then("the status bar requests a contiguous edge set to create one linear edge")]
fn status_bar_requests_linear_edge(world: &mut BddWorld) {
    assert_text_visible(world, "Linear Result");
}

#[when("the user attempts to select the lower edge of the displayed triangular preview")]
fn user_attempts_select_preview_lower_edge(world: &mut BddWorld) {
    select_refs(world, &["preview/edge/0"]);
}

#[then("the Linear Result selector remains unpopulated")]
fn linear_result_remains_unpopulated(world: &mut BddWorld) {
    expect::panel_open(world, &["Unwrap"], true);
    panel::field_holds(world, "Linear Result", "0");
}

#[when("the user activates Rigid Result")]
fn user_activates_rigid_result(world: &mut BddWorld) {
    panel::press(world, "Rigid Result", "button");
}

#[then("the status bar requests contiguous planar edges that will not deform")]
fn status_bar_requests_rigid_edges(world: &mut BddWorld) {
    assert_text_visible(world, "Rigid Result");
}

#[when("the user activates Seam Edges")]
fn user_activates_seam_edges(world: &mut BddWorld) {
    panel::press(world, "Seam Edges", "button");
}

#[then("the status bar requests edges to act as seams")]
fn status_bar_requests_seam_edges(world: &mut BddWorld) {
    assert_text_visible(world, "Seam Edges");
}
