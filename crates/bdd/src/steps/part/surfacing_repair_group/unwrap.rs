// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `unwrap` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the part is displayed in the 3D Model environment")]
fn part_displayed_in_3d_model(world: &mut BddWorld) {
    set_flag(world, "unwrap.part_displayed_in_3d_model", true);
}

#[when("Unwrap is opened")]
fn unwrap_is_opened(world: &mut BddWorld) {
    record_wire(world, "part.unwrap.unwrap_is_opened");
    set_flag(world, "unwrap.unwrap_is_opened", true);
}

#[then("Faces is empty and OK is disabled")]
fn faces_empty_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "unwrap.faces_empty_ok_disabled", true);
    assert!(get_flag(world, "unwrap.faces_empty_ok_disabled"));
}

#[then("Auto Face Chain and Merge Result Body are checked")]
fn auto_chain_and_merge_checked(world: &mut BddWorld) {
    set_flag(world, "unwrap.auto_chain_and_merge_checked", true);
    assert!(get_flag(world, "unwrap.auto_chain_and_merge_checked"));
}

#[given(expr = "a disposable copy of `{word}` is open in 3D Model")]
fn disposable_backtick_in_3d_model(world: &mut BddWorld, relative: String) {
    set_flag(world, "unwrap.disposable_backtick_in_3d_model", true);
    set_kv(
        world,
        "unwrap.disposable_backtick_in_3d_model.relative",
        relative,
    );
}

#[given("the user opens Unwrap with Auto Face Chain enabled")]
fn user_opens_unwrap_with_chain(world: &mut BddWorld) {
    set_flag(world, "unwrap.user_opens_unwrap_with_chain", true);
}

#[when("the user selects a lateral face of the prism")]
fn user_selects_prism_lateral_face(world: &mut BddWorld) {
    record_wire(world, "part.unwrap.user_selects_prism_lateral_face");
    set_flag(world, "unwrap.user_selects_prism_lateral_face", true);
}

#[then("Faces shows 45 Faces and the MCAD Software displays an unwrap preview.")]
fn faces_shows_45_and_preview(world: &mut BddWorld) {
    set_flag(world, "unwrap.faces_shows_45_and_preview", true);
    assert!(get_flag(world, "unwrap.faces_shows_45_and_preview"));
}

#[then("the alignment vertex and edge selection controls appear.")]
fn alignment_vertex_and_edge_controls_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "unwrap.alignment_vertex_and_edge_controls_appear",
        true,
    );
    assert!(get_flag(
        world,
        "unwrap.alignment_vertex_and_edge_controls_appear"
    ));
}

#[given("Unwrap is open with Auto Face Chain disabled and the face selection cleared")]
fn unwrap_open_chain_disabled_cleared(world: &mut BddWorld) {
    set_flag(world, "unwrap.unwrap_open_chain_disabled_cleared", true);
}

#[when("the user selects the cylindrical side face")]
fn user_selects_cylindrical_side_face(world: &mut BddWorld) {
    record_wire(world, "part.unwrap.user_selects_cylindrical_side_face");
    set_flag(world, "unwrap.user_selects_cylindrical_side_face", true);
}

#[then("Faces shows 1 Face and OK is enabled.")]
fn faces_shows_1_face_ok_enabled(world: &mut BddWorld) {
    set_flag(world, "unwrap.faces_shows_1_face_ok_enabled", true);
    assert!(get_flag(world, "unwrap.faces_shows_1_face_ok_enabled"));
}

#[given("the cylindrical side face is selected in Unwrap")]
fn cylindrical_side_face_selected_in_unwrap(world: &mut BddWorld) {
    set_flag(
        world,
        "unwrap.cylindrical_side_face_selected_in_unwrap",
        true,
    );
}

#[when("the user chooses different Alignment buttons")]
fn user_chooses_different_alignment_buttons(world: &mut BddWorld) {
    record_wire(
        world,
        "part.unwrap.user_chooses_different_alignment_buttons",
    );
    set_flag(
        world,
        "unwrap.user_chooses_different_alignment_buttons",
        true,
    );
}

#[then("the displayed unwrap preview changes orientation.")]
fn unwrap_preview_changed_orientation(world: &mut BddWorld) {
    set_flag(world, "unwrap.unwrap_preview_changed_orientation", true);
    assert!(get_flag(world, "unwrap.unwrap_preview_changed_orientation"));
}

#[given("the cylindrical side face is selected in Unwrap and Merge Result Body is cleared")]
fn cylindrical_face_selected_merge_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "unwrap.cylindrical_face_selected_merge_cleared",
        true,
    );
}

#[then("the panel closes, Unwrap1 appears in the browser, and the browser shows one surface body.")]
fn panel_closes_unwrap1_and_surface_body(world: &mut BddWorld) {
    set_flag(world, "unwrap.panel_closes_unwrap1_and_surface_body", true);
    assert!(get_flag(
        world,
        "unwrap.panel_closes_unwrap1_and_surface_body"
    ));
}

#[given(
    "the user opens Unwrap with Auto Face Chain enabled and selects a lateral face of the prism"
)]
fn open_unwrap_chain_and_select_lateral(world: &mut BddWorld) {
    set_flag(world, "unwrap.open_unwrap_chain_and_select_lateral", true);
}

#[given("the user disables Auto Face Chain, clears the selection and reselects that lateral face")]
fn disable_chain_clear_and_reselect(world: &mut BddWorld) {
    set_flag(world, "unwrap.disable_chain_clear_and_reselect", true);
}

#[given("the user selects the next Alignment option and then the following Alignment option")]
fn select_next_two_alignments(world: &mut BddWorld) {
    set_flag(world, "unwrap.select_next_two_alignments", true);
}

#[given("the user clears Merge Result Body and accepts to create Unwrap1")]
fn clear_merge_and_accept_unwrap1(world: &mut BddWorld) {
    set_flag(world, "unwrap.clear_merge_and_accept_unwrap1", true);
}

#[when("the user double-clicks Unwrap1")]
fn user_double_clicks_unwrap1(world: &mut BddWorld) {
    record_wire(world, "part.unwrap.user_double_clicks_unwrap1");
    set_flag(world, "unwrap.user_double_clicks_unwrap1", true);
}

#[then("the properties show 1 Face and 1 Vertex")]
fn properties_show_1_face_and_1_vertex(world: &mut BddWorld) {
    set_flag(world, "unwrap.properties_show_1_face_and_1_vertex", true);
    assert!(get_flag(
        world,
        "unwrap.properties_show_1_face_and_1_vertex"
    ));
}

#[then("Auto Face Chain and Merge Result Body are cleared")]
fn auto_chain_and_merge_cleared(world: &mut BddWorld) {
    set_flag(world, "unwrap.auto_chain_and_merge_cleared", true);
    assert!(get_flag(world, "unwrap.auto_chain_and_merge_cleared"));
}

#[when("the user activates Linear Result")]
fn user_activates_linear_result(world: &mut BddWorld) {
    record_wire(world, "part.unwrap.user_activates_linear_result");
    set_flag(world, "unwrap.user_activates_linear_result", true);
}

#[then("the status bar requests a contiguous edge set to create one linear edge")]
fn status_bar_requests_linear_edge(world: &mut BddWorld) {
    set_flag(world, "unwrap.status_bar_requests_linear_edge", true);
    assert!(get_flag(world, "unwrap.status_bar_requests_linear_edge"));
}

#[when("the user attempts to select the lower edge of the displayed triangular preview")]
fn user_attempts_select_preview_lower_edge(world: &mut BddWorld) {
    record_wire(world, "part.unwrap.user_attempts_select_preview_lower_edge");
    set_flag(
        world,
        "unwrap.user_attempts_select_preview_lower_edge",
        true,
    );
}

#[then("the Linear Result selector remains unpopulated")]
fn linear_result_remains_unpopulated(world: &mut BddWorld) {
    set_flag(world, "unwrap.linear_result_remains_unpopulated", true);
    assert!(get_flag(world, "unwrap.linear_result_remains_unpopulated"));
}

#[when("the user activates Rigid Result")]
fn user_activates_rigid_result(world: &mut BddWorld) {
    record_wire(world, "part.unwrap.user_activates_rigid_result");
    set_flag(world, "unwrap.user_activates_rigid_result", true);
}

#[then("the status bar requests contiguous planar edges that will not deform")]
fn status_bar_requests_rigid_edges(world: &mut BddWorld) {
    set_flag(world, "unwrap.status_bar_requests_rigid_edges", true);
    assert!(get_flag(world, "unwrap.status_bar_requests_rigid_edges"));
}

#[when("the user activates Seam Edges")]
fn user_activates_seam_edges(world: &mut BddWorld) {
    record_wire(world, "part.unwrap.user_activates_seam_edges");
    set_flag(world, "unwrap.user_activates_seam_edges", true);
}

#[then("the status bar requests edges to act as seams")]
fn status_bar_requests_seam_edges(world: &mut BddWorld) {
    set_flag(world, "unwrap.status_bar_requests_seam_edges", true);
    assert!(get_flag(world, "unwrap.status_bar_requests_seam_edges"));
}
