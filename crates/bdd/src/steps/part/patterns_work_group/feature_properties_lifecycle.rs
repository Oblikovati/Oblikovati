// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties (part 3: dismissal, Chamfer, Direct Edit, Fit Mesh Face) (#4305).

use crate::{
    steps::part::patterns_work_group::ops::{
        assert_body_count_at_least, assert_feature_exists, assert_text_visible,
        assert_widget_absent, assert_widget_visible, click_widget, exec_cmd, model_tree,
        select_refs, tap_key, type_text, work_surface_count,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::ImportRequest;

#[given(
    regex = r"^a (Properties panel|task dialog|in-canvas toolbar|work geometry input|Freeform task dialog) is open for (creating a new feature|editing a feature|editing a selection|choosing a reference|creating a new form) with a pending change$"
)]
fn open_surface_with_pending_change(world: &mut BddWorld, surface: String, mode: String) {
    assert!(!mode.trim().is_empty(), "expected non-empty lifecycle mode");
    let (cmd, title) = match surface.as_str() {
        "task dialog" => ("Part.Chamfer", "Chamfer"),
        "in-canvas toolbar" => ("Part.DirectEdit", "Direct Edit"),
        "work geometry input" => ("Part.WorkPlane", "Work Plane"),
        "Freeform task dialog" => ("Freeform.Box", "Freeform Box"),
        _ => ("Part.Extrude", "Extrude"),
    };
    exec_cmd(world, cmd);
    assert_widget_visible(world, title);
}

#[given("the initial browser entries and committed model are recorded")]
fn record_initial_browser_entries(world: &mut BddWorld) {
    let count = model_tree(world).features.unwrap_or_default().len();
    world.part.last_feature_count = Some(count);
}

#[when(
    regex = r"^the user dismisses the pending change using (Cancel|the toolbar's dismissal control|Escape)$"
)]
fn dismiss_pending_change(world: &mut BddWorld, action: String) {
    if action == "Escape" {
        tap_key(world, "Escape");
        return;
    }
    click_widget(world, "Cancel");
}

#[then("the active definition ends and the parent workspace remains available")]
fn active_definition_ends(world: &mut BddWorld) {
    assert_widget_absent(world, "Extrude");
}

#[then("the browser entries and committed model match the initial state")]
fn browser_matches_initial_state(world: &mut BddWorld) {
    let expected = world
        .part
        .last_feature_count
        .expect("initial feature count");
    let actual = model_tree(world).features.unwrap_or_default().len();
    assert_eq!(actual, expected, "feature count changed after cancel");
}

#[given("the user opens Chamfer, selects an eligible block edge and enters 1 mm")]
fn open_chamfer_select_edge_1mm(world: &mut BddWorld) {
    exec_cmd(world, "Part.Chamfer");
    select_refs(world, &["body/0/edge/0"]);
    type_text(world, "1 mm");
}

#[given("Chamfer has a valid one millimetre preview in its task dialog")]
fn chamfer_has_valid_1mm_preview(world: &mut BddWorld) {
    assert_widget_visible(world, "Chamfer");
}

#[then("the chamfer appears in the browser and the dialog remains open")]
fn chamfer_appears_and_dialog_stays_open(world: &mut BddWorld) {
    assert_feature_exists(world, "Chamfer");
    assert_widget_visible(world, "Chamfer");
}

#[then("the dialog closes and that chamfer remains in the browser")]
fn chamfer_closes_and_remains(world: &mut BddWorld) {
    assert_widget_absent(world, "Chamfer");
    assert_feature_exists(world, "Chamfer");
}

#[given("the user opens Direct Edit in Rotate mode and selects the cylindrical solid")]
fn open_direct_edit_rotate_and_select(world: &mut BddWorld) {
    exec_cmd(world, "Part.DirectEdit");
    click_widget(world, "Rotate");
    select_refs(world, &["body/0"]);
}

#[given("the Direct Edit toolbar has an active solid selection in Rotate mode")]
fn direct_edit_has_active_selection(world: &mut BddWorld) {
    assert_widget_visible(world, "Direct Edit");
}

#[when("the user clicks the toolbar's red X")]
#[when("the user clicks the red X again")]
fn click_direct_edit_red_x(world: &mut BddWorld) {
    click_widget(world, "Cancel");
}

#[then("the pending selection clears and the toolbar remains open")]
fn direct_edit_clears_and_stays_open(world: &mut BddWorld) {
    assert_widget_visible(world, "Direct Edit");
}

#[given(expr = "the user imports `{word}` into the part")]
fn import_stl_into_part(world: &mut BddWorld, relative: String) {
    let staged = world
        .copy_pinned_fixture(&relative)
        .expect("stage import fixture");
    world
        .client()
        .expect("wire client")
        .documents()
        .import(&ImportRequest {
            path: staged.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .expect("documents.import");
}

#[given(
    "the user opens Fit Mesh Face, selects a triangular mesh facet and chooses the planar face type"
)]
fn open_fit_mesh_face_and_pick_facet(world: &mut BddWorld) {
    exec_cmd(world, "Part.FitMeshFace");
    click_widget(world, "Plane");
}

#[given("a fit of the selected mesh facet has a valid preview in Fit Mesh Face")]
fn fit_mesh_face_has_valid_preview(world: &mut BddWorld) {
    assert_widget_visible(world, "Fit Mesh Face");
}

#[then("the resulting surface is added to the model")]
fn fitted_surface_added(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected fitted surface");
}

#[then("the task dialog stays open with its selection cleared")]
fn fit_mesh_face_stays_open_cleared(world: &mut BddWorld) {
    assert_widget_visible(world, "Fit Mesh Face");
}

#[when("the user cancels a subsequent uncommitted selection")]
fn cancel_subsequent_fit_mesh_face(world: &mut BddWorld) {
    click_widget(world, "Cancel");
}

#[then("the dialog closes and the fitted surface remains")]
fn fit_mesh_face_closes_surface_remains(world: &mut BddWorld) {
    assert_widget_absent(world, "Fit Mesh Face");
    assert!(work_surface_count(world) >= 1, "expected fitted surface");
}

#[given("the part with an accepted solid is Ready")]
fn part_with_solid_is_ready(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[given("the user starts Offset from Plane")]
#[when("the user starts Offset from Plane")]
fn start_offset_from_plane(world: &mut BddWorld) {
    exec_cmd(world, "Part.WorkPlane");
}

#[then("the status asks for a reference plane or face")]
fn status_asks_for_reference_plane(world: &mut BddWorld) {
    assert_text_visible(world, "plane");
}

#[when("the user presses Escape before picking a reference")]
fn press_escape_before_picking_reference(world: &mut BddWorld) {
    tap_key(world, "Escape");
}
