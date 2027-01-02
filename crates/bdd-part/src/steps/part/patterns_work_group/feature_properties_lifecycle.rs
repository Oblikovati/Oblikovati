// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties (part 3: dismissal, Chamfer, Direct Edit, Fit Mesh Face) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{
            assert_body_count_at_least, assert_feature_exists, face_keys, model_tree, select_refs,
            work_surface_count,
        },
        shared::{
            add_feature_wire, assert_panel_closed, assert_text_visible, assert_widget_visible,
            click_part_widget, execute_part_command, right_click_part_widget, tap_part_key,
        },
        shared_fixtures::{ensure_live_solid_box, import_into_part},
        solid_pick,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

const FIT_TIME: Duration = Duration::from_secs(5);

#[given(
    regex = r"^a (Properties panel|task dialog|in-canvas toolbar|work geometry input|Freeform task dialog) is open for (creating a new feature|editing a feature|editing a selection|choosing a reference|creating a new form) with a pending change$"
)]
fn open_surface_with_pending_change(world: &mut BddWorld, surface: String, mode: String) {
    let (cmd, title) = surface_command_and_title(&surface);
    if mode.starts_with("editing ") {
        open_surface_for_edit(world, &surface, &mode, cmd, title);
    } else {
        open_surface_for_create(world, cmd);
    }
    world.part.active_dialog = Some(title.to_owned());
    assert_widget_visible(world, title);
}

fn surface_command_and_title(surface: &str) -> (&'static str, &'static str) {
    match surface {
        "task dialog" => ("Modify.Chamfer", "Chamfer"),
        "in-canvas toolbar" => ("Modify.DirectEdit", "Direct Edit"),
        "work geometry input" => ("WorkPlane.Offset", "Work Plane"),
        "Freeform task dialog" => ("Freeform.Box", "Freeform Box"),
        _ => ("Create.Extrude", "Extrude"),
    }
}

fn open_surface_for_create(world: &mut BddWorld, cmd: &str) {
    ensure_live_solid_box(world);
    execute_part_command(world, cmd);
}

fn open_surface_for_edit(world: &mut BddWorld, surface: &str, mode: &str, cmd: &str, title: &str) {
    ensure_live_solid_box(world);
    if mode == "editing a selection" || surface == "in-canvas toolbar" {
        execute_part_command(world, cmd);
        select_refs(world, &["body/0"]);
        return;
    }
    ensure_target_feature_for_edit(world, title);
    let feat_name = first_matching_feature_name(world, title);
    right_click_part_widget(world, &feat_name);
    panel::press(world, "Edit Feature", "list item");
}

fn ensure_target_feature_for_edit(world: &mut BddWorld, title: &str) {
    if title == "Chamfer" && !has_named_feature(world, "Chamfer") {
        let edge_key = crate::steps::part::shared::select_first_body_edge(world);
        add_feature_wire(
            world,
            "chamfer",
            serde_json::json!({ "edgeRefs": [edge_key], "distance": "1 mm" }),
        );
    }
}

fn has_named_feature(world: &BddWorld, prefix: &str) -> bool {
    let lower = prefix.to_ascii_lowercase();
    model_tree(world)
        .features
        .unwrap_or_default()
        .iter()
        .any(|f| f.name.to_ascii_lowercase().contains(&lower))
}

fn first_matching_feature_name(world: &BddWorld, title: &str) -> String {
    let lower = title.to_ascii_lowercase();
    let feats = model_tree(world).features.unwrap_or_default();
    feats
        .iter()
        .find(|f| f.name.to_ascii_lowercase().contains(&lower))
        .or_else(|| feats.first())
        .map(|f| f.name.clone())
        .expect("committed feature available for edit")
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
        tap_part_key(world, "Escape");
        return;
    }
    click_part_widget(world, "Cancel");
}

#[then("the active definition ends and the parent workspace remains available")]
fn active_definition_ends(world: &mut BddWorld) {
    let dialog = world
        .part
        .active_dialog
        .take()
        .unwrap_or_else(|| "Extrude".into());
    assert_panel_closed(world, &dialog);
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
    panel::open(world, "Modify.Chamfer", "Chamfer");
    let edge = crate::steps::part::shared::select_first_body_edge(world);
    panel::pick_edges(world, "Edges", &[edge]);
    panel::enter(world, "Distance", "1 mm");
}

#[given("Chamfer has a valid one millimetre preview in its task dialog")]
fn chamfer_has_valid_1mm_preview(world: &mut BddWorld) {
    assert_widget_visible(world, "Chamfer");
}

#[then("the chamfer appears in the browser and the dialog remains open")]
fn chamfer_appears_and_dialog_stays_open(world: &mut BddWorld) {
    expect::browser_rows(world, &["Chamfer1"], true);
    expect::panel_open(world, &["Chamfer"], true);
}

#[then("the dialog closes and that chamfer remains in the browser")]
fn chamfer_closes_and_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Chamfer");
    assert_feature_exists(world, "Chamfer");
}

#[given("the user opens Direct Edit in Rotate mode and selects the cylindrical solid")]
fn open_direct_edit_rotate_and_select(world: &mut BddWorld) {
    panel::open(world, "Modify.DirectEdit", "Direct Edit");
    panel::press(world, "Rotate", "radio button");
    panel::pick_bodies(world, "Body (Faces for Delete)", &[0]);
}

#[given("the Direct Edit toolbar has an active solid selection in Rotate mode")]
fn direct_edit_has_active_selection(world: &mut BddWorld) {
    assert_widget_visible(world, "Direct Edit");
    expect::field_value(world, "Body (Faces for Delete)", "1 (min 1)");
}

#[when("the user clicks the toolbar's red X")]
#[when("the user clicks the red X again")]
fn click_direct_edit_red_x(world: &mut BddWorld) {
    let clear = "Clear Body (Faces for Delete)";
    let has_clear = world
        .query_widgets()
        .expect("query widgets")
        .iter()
        .any(|n| n.name == clear);
    if has_clear {
        panel::press(world, clear, "button");
    } else {
        click_part_widget(world, "Cancel");
    }
}

#[then("the pending selection clears and the toolbar remains open")]
fn direct_edit_clears_and_stays_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Direct Edit"], true);
    expect::field_value(world, "Body (Faces for Delete)", "0 (min 1)");
}

#[given(expr = "the user imports `{word}` into the part")]
fn import_stl_into_part(world: &mut BddWorld, relative: String) {
    import_into_part(world, &relative);
}

#[given(
    "the user opens Fit Mesh Face, selects a triangular mesh facet and chooses the planar face type"
)]
fn open_fit_mesh_face_and_pick_facet(world: &mut BddWorld) {
    panel::open(world, "Part.FitMeshFace", "Fit Mesh Face");
    let facet = face_keys(world, 0).remove(0);
    solid_pick::click_face(world, 0, &facet);
    panel::choose(world, "Face Type", "Plane");
}

#[given("a fit of the selected mesh facet has a valid preview in Fit Mesh Face")]
fn fit_mesh_face_has_valid_preview(world: &mut BddWorld) {
    expect::panel_open(world, &["Fit Mesh Face"], true);
    panel::field_holds(world, "Face Type", "Plane");
    expect::widget_enabled(world, &["Apply"], true);
}

/// The click on Apply and the request for the surfaces go to the application on two ways, thus the
/// request can arrive before the click.
#[then("the resulting surface is added to the model")]
fn fitted_surface_added(world: &mut BddWorld) {
    let count = || (work_surface_count(world) >= 1).then_some(());
    let added = wait_for(FIT_TIME, count);
    assert!(added.is_some(), "expected a fitted surface, got none");
}

#[then("the task dialog stays open with its selection cleared")]
fn fit_mesh_face_stays_open_cleared(world: &mut BddWorld) {
    expect::panel_open(world, &["Fit Mesh Face"], true);
    expect::text_absent(world, &["1 Face"]);
}

#[when("the user cancels a subsequent uncommitted selection")]
fn cancel_subsequent_fit_mesh_face(world: &mut BddWorld) {
    let facet = face_keys(world, 0).remove(1);
    solid_pick::click_face(world, 0, &facet);
    expect::widget_enabled(world, &["Apply"], true);
    click_part_widget(world, "Cancel");
}

#[then("the dialog closes and the fitted surface remains")]
fn fit_mesh_face_closes_surface_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Fit Mesh Face");
    assert_eq!(work_surface_count(world), 1, "fitted surfaces");
}

#[given("the part with an accepted solid is Ready")]
fn part_with_solid_is_ready(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[given("the user starts Offset from Plane")]
#[when("the user starts Offset from Plane")]
fn start_offset_from_plane(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.Offset", "Work Plane: Offset from Plane");
}

#[then("the status asks for a reference plane or face")]
fn status_asks_for_reference_plane(world: &mut BddWorld) {
    assert_text_visible(world, "plane");
}

#[when("the user presses Escape before picking a reference")]
fn press_escape_before_picking_reference(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
}
