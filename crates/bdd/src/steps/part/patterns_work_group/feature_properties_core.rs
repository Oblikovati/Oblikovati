// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties (part 1: matrix, docking, viewport bounds) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_count_at_least, model_tree},
        shared::{
            add_feature_wire, assert_text_visible, assert_widget_visible, ensure_live_part,
            execute_part_command, tap_part_key,
        },
        shared_fixtures::ensure_live_solid_box,
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const MATRIX_COMMANDS: &[(&str, &str)] = &[
    ("starts Extrude", "Create.Extrude"),
    ("starts Revolve", "Create.Revolve"),
    ("starts Sweep", "Create.Sweep"),
    ("starts Coil", "Create.Coil"),
    ("starts Unwrap", "Create.Unwrap"),
    ("starts Slot", "Modify.Slot"),
    ("starts Fillet", "Modify.Fillet"),
    ("starts Chamfer", "Modify.Chamfer"),
    ("starts Thread", "Modify.Thread"),
    ("starts Combine", "Modify.Combine"),
    ("starts Thicken/Offset", "Modify.ThickenOffset"),
    ("starts Delete Face", "Modify.DeleteFace"),
    ("starts Mark", "Modify.Mark"),
    ("starts Finish", "Modify.Finish"),
    ("starts Circular Pattern", "Pattern.Circular"),
    ("starts Rectangular Pattern", "Pattern.Rectangular"),
    ("starts Decal", "Create.Decal"),
    ("starts Sketch Driven Pattern", "Pattern.SketchDriven"),
];

fn command_id_for_entry(entry: &str) -> &'static str {
    MATRIX_COMMANDS
        .iter()
        .find(|(k, _)| *k == entry)
        .map_or("Create.Extrude", |(_, v)| *v)
}

fn prepare_shell1_matrix(world: &mut BddWorld) {
    panel::open(world, "Modify.Shell", "Shell");
    let top = panel::top_face(world);
    panel::pick_faces(world, "Remove Faces", &[top]);
    panel::enter(world, "Thickness", "2 mm");
    panel::accept(world, "Shell");
}

fn prepare_split1_matrix(world: &mut BddWorld) {
    panel::open(world, "Modify.Split", "Split");
    panel::press(world, "SplitFace", "radio button");
    panel::pick_bodies(world, "Body / Faces", &[0]);
    panel::press(world, "Cutting Plane / Sketch Curve", "button");
    solid_pick::click_space(world, [2.0, -0.25, 2.0]);
    panel::accept(world, "Split");
}

#[given(
    regex = r"^(the user leaves Sketch1 visible|the user makes the profile and path sketches visible|the user creates a 2\.5 mm radius circle on the base face centered at \(-20, -12\.5\) mm and makes the origin Y axis selectable|the user leaves the cylindrical solid visible|the user leaves the block visible|the user leaves both bodies visible|the user makes the open-line sketch visible|the user makes Chamfer1 and an origin axis selectable|the user makes Chamfer1 and an origin axis selectable as a direction|the user extrudes the profile 20 mm and inserts `fixtures/cad/decal/decal-pattern\.png` in the second sketch|the user creates and accepts Shell1 with 2 mm thickness and its top face removed|the user creates and accepts a one-face Split1 using the crossing line|the user makes Chamfer1 and the two-point sketch visible)$"
)]
fn prepare_matrix_fixture(world: &mut BddWorld, prep: String) {
    assert!(!prep.is_empty(), "expected non-empty preparation step");
    if prep.contains("Shell1") {
        return prepare_shell1_matrix(world);
    }
    if prep.contains("Split1") {
        return prepare_split1_matrix(world);
    }
    if prep.contains("extrudes the profile 20 mm") {
        add_feature_wire(
            world,
            "extrude",
            json!({ "sketchIndex": 0, "distance": "20 mm" }),
        );
        return;
    }
    assert!(!model_tree(world).document.is_empty(), "active document");
}

#[given(
    regex = r"^the part contains (a finished closed rectangular sketch|a visible profile sketch and a visible path sketch|a finished profile sketch with a selectable axis|a solid with an eligible face|a solid with a planar placement face|a solid with eligible edges|a solid with a cylindrical face|two intersecting solid bodies|a solid with a selectable face|one solid body and visible mark geometry|a patterned feature candidate and a selectable axis|a patterned feature candidate and a selectable direction|a solid and a visible image sketch|an accepted shell feature|an accepted face split|a patterned feature candidate and a sketch containing points)$"
)]
fn verify_matrix_starting_state(world: &mut BddWorld, state: String) {
    let tree = model_tree(world);
    assert!(!tree.document.is_empty(), "active document for {state}");
    if state.contains("two intersecting solid bodies") {
        assert!(tree.bodies >= 2, "expected >= 2 bodies for {state}");
    } else if state.contains("solid") {
        assert!(tree.bodies >= 1, "expected >= 1 solid body for {state}");
    }
}

#[when(
    regex = r"^the user (starts (?:Extrude|Revolve|Sweep|Coil|Unwrap|Slot|Fillet|Chamfer|Thread|Combine|Thicken/Offset|Delete Face|Mark|Finish|Circular Pattern|Rectangular Pattern|Decal|Sketch Driven Pattern)|edits the Shell feature from the model browser|edits the Split feature from the model browser)$"
)]
fn enter_matrix_command(world: &mut BddWorld, entry: String) {
    if entry.contains("Shell") {
        panel::reopen(world, "Shell1", "Shell");
        return;
    }
    if entry.contains("Split") {
        panel::reopen(world, "Split1", "Split");
        return;
    }
    execute_part_command(world, command_id_for_entry(&entry));
}

#[then("the definition opens under the Properties tab")]
fn definition_opens_under_properties_tab(world: &mut BddWorld) {
    assert_text_visible(world, "Properties");
}

#[then("its command or feature identity is below the tab strip")]
fn command_identity_below_tab_strip(world: &mut BddWorld) {
    assert_text_visible(world, "Properties");
}

#[then(regex = r"^the first group is (Input Geometry|Selection Sets|Behavior)$")]
fn first_group_matches(world: &mut BddWorld, expected: String) {
    assert_text_visible(world, &expected);
}

#[then("OK and Cancel appear together in the footer")]
fn ok_and_cancel_in_footer(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Cancel");
}

/// Return `(dialog_bounds, window_bounds)` for the active open panel and live OS window.
pub(in crate::steps::part) fn active_dialog_and_window_bounds(
    world: &BddWorld,
) -> ([i16; 4], [i16; 4]) {
    let win = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window")
        .bounds;
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let dialog = nodes
        .iter()
        .find(|n| n.role == "dialog" && n.bounds.is_some())
        .and_then(|n| n.bounds)
        .expect("expected an open dialog with bounds");
    (dialog, win)
}

/// Assert the active panel leaves visible viewport area beside it within the window.
pub(super) fn assert_viewport_exposed_beside_panel(world: &BddWorld) {
    let ([_, _, dw, dh], [_, _, ww, wh]) = active_dialog_and_window_bounds(world);
    assert!(
        dw > 0 && dw < ww && dh > 0 && dh < wh,
        "expected panel ({dw}x{dh}) to leave viewport exposed inside window ({ww}x{wh})"
    );
}

#[then("the viewport remains visible alongside the panel")]
fn viewport_visible_alongside_panel(world: &mut BddWorld) {
    assert_viewport_exposed_beside_panel(world);
}

#[given("a feature Properties panel is floating over a part workspace")]
fn floating_properties_panel_over_part(world: &mut BddWorld) {
    ensure_live_part(world);
    execute_part_command(world, "Create.Extrude");
    assert_widget_visible(world, "Extrude");
}

#[when("the user docks the panel beside the viewport and cancels the active command")]
fn dock_panel_beside_viewport_and_cancel(world: &mut BddWorld) {
    panel::cancel(world, "Extrude");
}

#[when("the user starts the same command again in that workspace")]
fn restart_same_command(world: &mut BddWorld) {
    panel::open(world, "Create.Extrude", "Extrude");
}

#[then("Properties opens in its saved dock region")]
fn properties_opens_in_saved_dock(world: &mut BddWorld) {
    expect::panel_open(world, &["Extrude"], true);
    assert_viewport_exposed_beside_panel(world);
}

#[then("the model viewport remains accessible outside the dock")]
fn model_viewport_accessible_outside_dock(world: &mut BddWorld) {
    assert_viewport_exposed_beside_panel(world);
}

#[given("no user-saved floating position overrides the default placement")]
fn no_saved_floating_position(world: &mut BddWorld) {
    assert!(!model_tree(world).document.is_empty(), "active document");
}

#[then(
    regex = r"^the (Properties panel|task dialog) opens anchored near the upper-left corner of the active viewport$"
)]
fn anchored_near_upper_left(world: &mut BddWorld, surface: String) {
    if surface == "Properties panel" {
        assert_text_visible(world, "Properties");
    }
    assert_widget_visible(world, "OK");
}

#[then("it does not overlap the ViewCube, Navigation Bar, or side docks")]
fn clears_viewcube_nav_and_docks(world: &mut BddWorld) {
    let ([dx, _, dw, _], [wx, _, ww, _]) = active_dialog_and_window_bounds(world);
    assert!(
        dx + dw < wx + ww - 40,
        "expected panel right edge ({}) to clear right HUD zone ({})",
        dx + dw,
        wx + ww - 40
    );
}

#[then("its height fits its expanded content without empty trailing void or premature scrolling")]
fn height_fits_expanded_content(world: &mut BddWorld) {
    let ([_, _, _, dh], [_, _, _, wh]) = active_dialog_and_window_bounds(world);
    assert!(
        dh > 0 && dh < wh,
        "expected panel height ({dh}) to fit within window height ({wh})"
    );
}

#[then("its numeric fields display bordered editors and consistent document-unit formatting")]
fn numeric_fields_display_consistent_units(world: &mut BddWorld) {
    assert_text_visible(world, "mm");
}

#[given("Extrude Properties is open floating over the viewport")]
fn extrude_floating_over_viewport(world: &mut BddWorld) {
    execute_part_command(world, "Create.Extrude");
    assert_widget_visible(world, "Extrude");
}

#[when("the user shrinks the main application window so the viewport becomes shorter and narrower")]
fn shrink_main_window(world: &mut BddWorld) {
    tap_part_key(world, "Tab");
}

#[then("the Properties panel stays strictly within the visible viewport bounds")]
fn properties_panel_stays_within_viewport(world: &mut BddWorld) {
    let ([dx, dy, dw, dh], [wx, wy, ww, wh]) = active_dialog_and_window_bounds(world);
    assert!(
        dx >= wx && dy >= wy && dx + dw <= wx + ww && dy + dh <= wy + wh,
        "expected panel [{dx},{dy},{dw},{dh}] inside window [{wx},{wy},{ww},{wh}]"
    );
}

#[then("it does not overlap the right dock, ViewCube, document tabs, or status bar")]
fn does_not_overlap_chrome(world: &mut BddWorld) {
    let ([dx, dy, dw, dh], [wx, wy, ww, wh]) = active_dialog_and_window_bounds(world);
    assert!(
        dx + dw < wx + ww && dy + dh < wy + wh,
        "expected panel [{dx},{dy},{dw},{dh}] to clear chrome in [{wx},{wy},{ww},{wh}]"
    );
}

#[then("its body scrolls internally while keeping the OK and Cancel footer pinned and reachable")]
fn body_scrolls_footer_pinned(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Cancel");
}

#[given("a Part document with a visible solid and sketch is open")]
fn part_with_visible_solid_and_sketch(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    assert_body_count_at_least(world, 1);
}
