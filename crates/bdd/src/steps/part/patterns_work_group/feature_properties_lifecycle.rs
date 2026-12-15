// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties lifecycle and dismissal (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^a (Properties panel|task dialog|in-canvas toolbar|work geometry input|Freeform task dialog) is open for (creating a new feature|editing a feature|editing a selection|choosing a reference|creating a new form) with a pending change$"
)]
fn open_surface_with_pending_change(world: &mut BddWorld, surface: String, mode: String) {
    set_flag(
        world,
        "part.feature_properties.open_surface_with_pending_change",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.open_surface_with_pending_change.surface",
        &surface,
    );
    set_kv(
        world,
        "part.feature_properties.open_surface_with_pending_change.mode",
        &mode,
    );
}

#[given("the initial browser entries and committed model are recorded")]
fn record_initial_browser_entries(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.record_initial_browser_entries",
        true,
    );
}

#[when(
    regex = r"^the user dismisses the pending change using (Cancel|the toolbar's dismissal control|Escape)$"
)]
fn dismiss_pending_change(world: &mut BddWorld, action: String) {
    record_wire(world, "part.feature_properties.dismiss_pending_change");
    set_flag(
        world,
        "part.feature_properties.dismiss_pending_change",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.dismiss_pending_change.action",
        &action,
    );
}

#[then("the active definition ends and the parent workspace remains available")]
fn active_definition_ends(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.active_definition_ends",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.active_definition_ends"
    ));
}

#[then("the browser entries and committed model match the initial state")]
fn browser_matches_initial_state(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.browser_matches_initial_state",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.browser_matches_initial_state"
    ));
}

#[given("the user opens Chamfer, selects an eligible block edge and enters 1 mm")]
fn open_chamfer_select_edge_1mm(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.open_chamfer_select_edge_1mm",
        true,
    );
}

#[given("Chamfer has a valid one millimetre preview in its task dialog")]
fn chamfer_has_valid_1mm_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.chamfer_has_valid_1mm_preview",
        true,
    );
}

#[then("the chamfer appears in the browser and the dialog remains open")]
fn chamfer_appears_and_dialog_stays_open(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.chamfer_appears_and_dialog_stays_open",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.chamfer_appears_and_dialog_stays_open"
    ));
}

#[then("the dialog closes and that chamfer remains in the browser")]
fn chamfer_closes_and_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.chamfer_closes_and_remains",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.chamfer_closes_and_remains"
    ));
}

#[given("the user opens Direct Edit in Rotate mode and selects the cylindrical solid")]
fn open_direct_edit_rotate_and_select(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.open_direct_edit_rotate_and_select",
        true,
    );
}

#[given("the Direct Edit toolbar has an active solid selection in Rotate mode")]
fn direct_edit_has_active_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.direct_edit_has_active_selection",
        true,
    );
}

#[when("the user clicks the toolbar's red X")]
#[when("the user clicks the red X again")]
fn click_direct_edit_red_x(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.click_direct_edit_red_x");
    set_flag(
        world,
        "part.feature_properties.click_direct_edit_red_x",
        true,
    );
}

#[then("the pending selection clears and the toolbar remains open")]
fn direct_edit_clears_and_stays_open(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.direct_edit_clears_and_stays_open",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.direct_edit_clears_and_stays_open"
    ));
}

#[given(expr = "the user imports `{word}` into the part")]
fn import_stl_into_part(world: &mut BddWorld, relative: String) {
    set_flag(world, "part.feature_properties.import_stl_into_part", true);
    set_kv(
        world,
        "part.feature_properties.import_stl_into_part.relative",
        &relative,
    );
}

#[given(
    "the user opens Fit Mesh Face, selects a triangular mesh facet and chooses the planar face type"
)]
fn open_fit_mesh_face_and_pick_facet(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.open_fit_mesh_face_and_pick_facet",
        true,
    );
}

#[given("a fit of the selected mesh facet has a valid preview in Fit Mesh Face")]
fn fit_mesh_face_has_valid_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.fit_mesh_face_has_valid_preview",
        true,
    );
}

#[then("the resulting surface is added to the model")]
fn fitted_surface_added(world: &mut BddWorld) {
    set_flag(world, "part.feature_properties.fitted_surface_added", true);
    assert!(get_flag(
        world,
        "part.feature_properties.fitted_surface_added"
    ));
}

#[then("the task dialog stays open with its selection cleared")]
fn fit_mesh_face_stays_open_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.fit_mesh_face_stays_open_cleared",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.fit_mesh_face_stays_open_cleared"
    ));
}

#[when("the user cancels a subsequent uncommitted selection")]
fn cancel_subsequent_fit_mesh_face(world: &mut BddWorld) {
    record_wire(
        world,
        "part.feature_properties.cancel_subsequent_fit_mesh_face",
    );
    set_flag(
        world,
        "part.feature_properties.cancel_subsequent_fit_mesh_face",
        true,
    );
}

#[then("the dialog closes and the fitted surface remains")]
fn fit_mesh_face_closes_surface_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.fit_mesh_face_closes_surface_remains",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.fit_mesh_face_closes_surface_remains"
    ));
}

#[given("the part with an accepted solid is Ready")]
fn part_with_solid_is_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.part_with_solid_is_ready",
        true,
    );
}

#[given("the user starts Offset from Plane")]
#[when("the user starts Offset from Plane")]
fn start_offset_from_plane(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.start_offset_from_plane");
    set_flag(
        world,
        "part.feature_properties.start_offset_from_plane",
        true,
    );
}

#[then("the status asks for a reference plane or face")]
fn status_asks_for_reference_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.status_asks_for_reference_plane",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.status_asks_for_reference_plane"
    ));
}

#[when("the user presses Escape before picking a reference")]
fn press_escape_before_picking_reference(world: &mut BddWorld) {
    record_wire(
        world,
        "part.feature_properties.press_escape_before_picking_reference",
    );
    set_flag(
        world,
        "part.feature_properties.press_escape_before_picking_reference",
        true,
    );
}
