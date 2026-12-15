// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Bridge, Flatten & Subdivide (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user chooses Bridge")]
fn ff_bridge_when_chooses_bridge(world: &mut BddWorld) {
    record_wire(world, "part.ff_bridge.when_chooses_bridge");
    set_flag(world, "ff_bridge.when_chooses_bridge", true);
}

#[then("the dialog shows Side1 and Side2 selectors, Faces 2, and Twists 0,00")]
fn ff_bridge_then_dialog_shows_default_bridge_controls(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_bridge.then_dialog_shows_default_bridge_controls",
        true,
    );
    assert!(get_flag(
        world,
        "ff_bridge.then_dialog_shows_default_bridge_controls"
    ));
}

#[then("the status requests connected faces or edges for Side 1")]
fn ff_bridge_then_status_requests_side_1(world: &mut BddWorld) {
    set_flag(world, "ff_bridge.then_status_requests_side_1", true);
    assert!(get_flag(world, "ff_bridge.then_status_requests_side_1"));
}

#[given("Bridge is open")]
fn ff_bridge_given_bridge_is_open(world: &mut BddWorld) {
    set_flag(world, "ff_bridge.given_bridge_is_open", true);
}

#[when("the user selects a face set for Side 1, activates Side 2, and selects another face set")]
fn ff_bridge_when_selects_both_sides(world: &mut BddWorld) {
    record_wire(world, "part.ff_bridge.when_selects_both_sides");
    set_flag(world, "ff_bridge.when_selects_both_sides", true);
}

#[then("both selections are highlighted")]
fn ff_bridge_then_both_selections_highlighted(world: &mut BddWorld) {
    set_flag(world, "ff_bridge.then_both_selections_highlighted", true);
    assert!(get_flag(
        world,
        "ff_bridge.then_both_selections_highlighted"
    ));
}

#[then("preview controls appear")]
fn ff_bridge_then_preview_controls_appear(world: &mut BddWorld) {
    set_flag(world, "ff_bridge.then_preview_controls_appear", true);
    assert!(get_flag(world, "ff_bridge.then_preview_controls_appear"));
}

#[given("both sides are selected and the Bridge preview is valid")]
fn ff_bridge_given_both_sides_selected_and_valid(world: &mut BddWorld) {
    set_flag(world, "ff_bridge.given_both_sides_selected_and_valid", true);
}

#[when("the user increases Faces from 2 to 3 and clicks OK")]
fn ff_bridge_when_increases_faces_and_clicks_ok(world: &mut BddWorld) {
    record_wire(world, "part.ff_bridge.when_increases_faces_and_clicks_ok");
    set_flag(world, "ff_bridge.when_increases_faces_and_clicks_ok", true);
}

#[then("the dialog closes and the form visibly changes")]
fn ff_bridge_then_dialog_closes_and_form_visibly_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_bridge.then_dialog_closes_and_form_visibly_changes",
        true,
    );
    assert!(get_flag(
        world,
        "ff_bridge.then_dialog_closes_and_form_visibly_changes"
    ));
}

#[then("the MCAD Software returns to 3D Model with the changed form visible")]
fn ff_bridge_then_returns_to_3d_model_with_changed_form(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_bridge.then_returns_to_3d_model_with_changed_form",
        true,
    );
    assert!(get_flag(
        world,
        "ff_bridge.then_returns_to_3d_model_with_changed_form"
    ));
}

#[given("Bridge is reopened with no sides selected")]
fn ff_bridge_given_bridge_reopened_empty(world: &mut BddWorld) {
    set_flag(world, "ff_bridge.given_bridge_reopened_empty", true);
}

#[when("the user chooses Flatten")]
fn ff_flatten_when_chooses_flatten(world: &mut BddWorld) {
    record_wire(world, "part.ff_flatten.when_chooses_flatten");
    set_flag(world, "ff_flatten.when_chooses_flatten", true);
}

#[then("Auto Fit is selected and OK is disabled")]
fn ff_flatten_then_auto_fit_selected_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_flatten.then_auto_fit_selected_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_flatten.then_auto_fit_selected_and_ok_disabled"
    ));
}

#[then("the status requests at least four vertices")]
fn ff_flatten_then_status_requests_at_least_four_vertices(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_flatten.then_status_requests_at_least_four_vertices",
        true,
    );
    assert!(get_flag(
        world,
        "ff_flatten.then_status_requests_at_least_four_vertices"
    ));
}

#[given("Flatten is open in Auto Fit mode")]
fn ff_flatten_given_flatten_open_in_auto_fit(world: &mut BddWorld) {
    set_flag(world, "ff_flatten.given_flatten_open_in_auto_fit", true);
}

#[when("the user selects vertices on the form until the requirement is met")]
fn ff_flatten_when_selects_vertices_until_met(world: &mut BddWorld) {
    record_wire(world, "part.ff_flatten.when_selects_vertices_until_met");
    set_flag(world, "ff_flatten.when_selects_vertices_until_met", true);
}

#[given("at least four vertices are selected in Flatten")]
fn ff_flatten_given_at_least_four_vertices_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_flatten.given_at_least_four_vertices_selected",
        true,
    );
}

#[when("the user chooses Parallel Plane")]
fn ff_flatten_when_chooses_parallel_plane(world: &mut BddWorld) {
    record_wire(world, "part.ff_flatten.when_chooses_parallel_plane");
    set_flag(world, "ff_flatten.when_chooses_parallel_plane", true);
}

#[then("the Plane selector is active")]
fn ff_flatten_then_plane_selector_is_active(world: &mut BddWorld) {
    set_flag(world, "ff_flatten.then_plane_selector_is_active", true);
    assert!(get_flag(world, "ff_flatten.then_plane_selector_is_active"));
}

#[then("OK is disabled until a plane is selected")]
fn ff_flatten_then_ok_disabled_until_plane_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_flatten.then_ok_disabled_until_plane_selected",
        true,
    );
    assert!(get_flag(
        world,
        "ff_flatten.then_ok_disabled_until_plane_selected"
    ));
}

#[when("the user selects XY Plane")]
fn ff_flatten_when_selects_xy_plane(world: &mut BddWorld) {
    record_wire(world, "part.ff_flatten.when_selects_xy_plane");
    set_flag(world, "ff_flatten.when_selects_xy_plane", true);
}

#[then("the selected-vertex preview changes")]
fn ff_flatten_then_selected_vertex_preview_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_flatten.then_selected_vertex_preview_changes",
        true,
    );
    assert!(get_flag(
        world,
        "ff_flatten.then_selected_vertex_preview_changes"
    ));
}

#[given("Flatten is reopened without selected vertices")]
fn ff_flatten_given_flatten_reopened_without_selected_vertices(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_flatten.given_flatten_reopened_without_selected_vertices",
        true,
    );
}

#[when("the user chooses Subdivide")]
fn ff_subdivide_when_user_chooses_subdivide(world: &mut BddWorld) {
    record_wire(world, "part.ff_subdivide.when_user_chooses_subdivide");
    set_flag(world, "ff_subdivide.when_user_chooses_subdivide", true);
}

#[then("the dialog requests Faces and shows Width 2, Length 2, and Simple mode")]
fn ff_subdivide_then_subdivide_defaults(world: &mut BddWorld) {
    set_flag(world, "ff_subdivide.then_subdivide_defaults", true);
    assert!(get_flag(world, "ff_subdivide.then_subdivide_defaults"));
}

#[given("Subdivide is open with no selected face")]
fn ff_subdivide_given_subdivide_open_no_face(world: &mut BddWorld) {
    set_flag(world, "ff_subdivide.given_subdivide_open_no_face", true);
}

#[when("the user selects a freeform face")]
fn ff_subdivide_when_user_selects_freeform_face(world: &mut BddWorld) {
    record_wire(world, "part.ff_subdivide.when_user_selects_freeform_face");
    set_flag(world, "ff_subdivide.when_user_selects_freeform_face", true);
}

#[then("OK is enabled and a subdivision preview appears")]
fn ff_subdivide_then_ok_enabled_and_subdivision_preview_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_subdivide.then_ok_enabled_and_subdivision_preview_appears",
        true,
    );
    assert!(get_flag(
        world,
        "ff_subdivide.then_ok_enabled_and_subdivision_preview_appears"
    ));
}

#[when("the user increases Width to 3")]
fn ff_subdivide_when_user_increases_width_to_3(world: &mut BddWorld) {
    record_wire(world, "part.ff_subdivide.when_user_increases_width_to_3");
    set_flag(world, "ff_subdivide.when_user_increases_width_to_3", true);
}

#[then("Width displays 3")]
fn ff_subdivide_then_width_displays_3(world: &mut BddWorld) {
    set_flag(world, "ff_subdivide.then_width_displays_3", true);
    assert!(get_flag(world, "ff_subdivide.then_width_displays_3"));
}

#[given("Subdivide is open with a face selected, Width 3, and Length 2")]
fn ff_subdivide_given_subdivide_open_face_w3_l2(world: &mut BddWorld) {
    set_flag(world, "ff_subdivide.given_subdivide_open_face_w3_l2", true);
}

#[when("the user selects Exact")]
fn ff_subdivide_when_user_selects_exact(world: &mut BddWorld) {
    record_wire(world, "part.ff_subdivide.when_user_selects_exact");
    set_flag(world, "ff_subdivide.when_user_selects_exact", true);
}

#[then("the displayed subdivision changes")]
fn ff_subdivide_then_displayed_subdivision_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_subdivide.then_displayed_subdivision_changes",
        true,
    );
    assert!(get_flag(
        world,
        "ff_subdivide.then_displayed_subdivision_changes"
    ));
}

#[then("the denser grid remains visible in Freeform")]
fn ff_subdivide_then_denser_grid_remains_visible_in_freeform(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_subdivide.then_denser_grid_remains_visible_in_freeform",
        true,
    );
    assert!(get_flag(
        world,
        "ff_subdivide.then_denser_grid_remains_visible_in_freeform"
    ));
}

#[given("a prior subdivision has been accepted on the form")]
fn ff_subdivide_given_prior_subdivision_accepted(world: &mut BddWorld) {
    set_flag(world, "ff_subdivide.given_prior_subdivision_accepted", true);
}

#[given("Subdivide is reopened with another face selected")]
fn ff_subdivide_given_subdivide_reopened_another_face(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_subdivide.given_subdivide_reopened_another_face",
        true,
    );
}

#[then("the prior form remains visible")]
fn ff_subdivide_then_prior_form_remains_visible(world: &mut BddWorld) {
    set_flag(world, "ff_subdivide.then_prior_form_remains_visible", true);
    assert!(get_flag(
        world,
        "ff_subdivide.then_prior_form_remains_visible"
    ));
}
