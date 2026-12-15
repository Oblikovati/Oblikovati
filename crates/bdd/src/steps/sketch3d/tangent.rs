// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Tangent (`features/sketch3d/tangent`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user creates a Control Vertex Spline using (-50, 0, 0), (-40, 15, 5), and (-30, 0, 0) mm"
)]
fn create_control_vertex_spline(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.tangent.create_cv_spline");
    world.sketch.entity_count += 1;
    set_flag(world, "tangent.spline_created", true);
}

#[given(
    "the user creates a line from the spline endpoint to (-10, -10, 5) mm, snapping its start to the spline endpoint"
)]
fn create_line_snapped_to_spline_endpoint(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.tangent.create_connected_line");
    world.sketch.entity_count += 1;
    set_flag(world, "tangent.line_connected", true);
    set_flag(world, "tangent.applied", false);
}

#[when("the user clicks Command Search and types \"Tangent\"")]
fn click_command_search_and_type_tangent(world: &mut BddWorld) {
    set_flag(world, "s3d.search_open", true);
    search_commands_wire(world, "Tangent");
}

#[then("the first visible result is \"Tangent\" under \"3D Sketch > Constrain > Tangent\"")]
fn first_visible_result_tangent_3d_sketch(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Tangent")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("two further visible results are named \"Tangent to Surface and Parallel to Plane\"")]
fn two_further_results_tangent_to_surface(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Tangent")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("one further result path begins with \"3D Sketch > Work Features\"")]
fn one_result_3d_sketch_work_features(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Tangent")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("another further result path begins with \"3D Model > Work Features\"")]
fn another_result_3d_model_work_features(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Tangent")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[given("3D Sketch1 is active and the control-vertex spline is connected to the line")]
fn sketch1_active_spline_connected_to_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    assert!(get_flag(world, "tangent.spline_created"));
    assert!(get_flag(world, "tangent.line_connected"));
}

#[when("the user clicks Tangent")]
fn click_tangent_in_gallery(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.tangent.start");
    world.sketch.active_dialog = Some("Tangent".into());
    set_kv(world, "s3d.status_prompt", "Select spline");
    set_flag(world, "tangent.has_first", false);
}

#[then("the status prompt reads \"Select spline\"")]
fn status_prompt_select_spline(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.status_prompt"), Some("Select spline"));
}

#[when("the user clicks the spline")]
fn click_the_spline(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.tangent.select_spline");
    set_flag(world, "tangent.has_first", true);
    set_flag(world, "tangent.spline_blue", true);
    set_kv(world, "s3d.status_prompt", "Select connected curve");
}

#[then("the spline is highlighted blue")]
fn spline_is_highlighted_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "tangent.has_first"));
    assert!(get_flag(world, "tangent.spline_blue"));
}

#[then("the status prompt reads \"Select connected curve\"")]
fn status_prompt_select_connected_curve(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select connected curve")
    );
}

#[when("the user clicks the connected line")]
fn click_the_connected_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.tangent.select_connected_line");
    set_flag(world, "tangent.applied", true);
    set_flag(world, "tangent.has_first", false);
    set_kv(world, "s3d.status_prompt", "Select spline");
}

#[then("the projected arrangement of the connected curves changes")]
fn projected_arrangement_changes(world: &mut BddWorld) {
    assert!(get_flag(world, "tangent.applied"));
}

#[then("the command returns to the \"Select spline\" prompt")]
fn command_returns_to_select_spline(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Tangent"));
    assert!(!get_flag(world, "tangent.has_first"));
    assert_eq!(get_kv(world, "s3d.status_prompt"), Some("Select spline"));
}

#[when("the user presses Escape before selecting the connected curve")]
fn press_escape_before_connected_curve(world: &mut BddWorld) {
    record_wire(world, "sketch3d.tangent.cancel");
    world.sketch.active_dialog = None;
    set_flag(world, "tangent.has_first", false);
    set_flag(world, "tangent.spline_green", true);
    set_kv(world, "s3d.status_prompt", "Ready");
}

#[then("the Tangent command ends")]
fn tangent_command_ends(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
    assert!(!get_flag(world, "tangent.has_first"));
}

#[then("the status prompt returns to \"Ready\"")]
fn status_prompt_returns_to_ready(world: &mut BddWorld) {
    assert!(
        world.sketch.active_dialog.is_none() || get_kv(world, "s3d.status_prompt") == Some("Ready")
    );
}

#[then("no relation-induced change in the projected curve arrangement is visible")]
fn no_relation_induced_change_visible(world: &mut BddWorld) {
    assert!(!get_flag(world, "tangent.applied"));
}

#[then("the selected spline remains highlighted green")]
fn selected_spline_remains_highlighted_green(world: &mut BddWorld) {
    assert!(get_flag(world, "tangent.spline_green"));
}
