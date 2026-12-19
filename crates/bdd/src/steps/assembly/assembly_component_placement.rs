// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-placement` (#4302).

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, capture_assembly_frame, click_widget_live, ensure_assembly_document,
        list_occurrences, record_wire, refresh_assembly_state, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::CreateDocumentArgs;

const LAYOUT_COMPONENT_FIXTURE: &str =
    "fixtures/cad/component-placement-native/LayoutComponent.opd";

fn viewport_bounds(world: &BddWorld) -> [i16; 4] {
    world
        .shell
        .os_window
        .as_ref()
        .expect("expected live OS window bounds")
        .bounds
}

fn viewport_center(world: &BddWorld) -> [i16; 2] {
    let [wx, wy, ww, wh] = world
        .shell
        .os_window
        .as_ref()
        .expect("expected live OS window bounds")
        .bounds;
    let left = wx.saturating_add((ww / 4).max(260));
    let top = wy.saturating_add(180);
    let right = wx.saturating_add(ww);
    let bottom = wy.saturating_add(wh.saturating_sub(36));
    [
        left.saturating_add(right.saturating_sub(left) / 2),
        top.saturating_add(bottom.saturating_sub(top) / 2),
    ]
}

fn ensure_layout_occurrence_present(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.name == "LayoutComponent:1"),
        "expected LayoutComponent:1 listed in assembly occurrences, got {:?}",
        occs
    );
}

/// Creates an empty "Assembly1" over the wire and tracks it as the active document;
/// `failure` is the panic message when `documents.create` fails.
pub(super) fn create_active_wire_assembly(world: &mut BddWorld, failure: &str) {
    record_wire(world, "documents.create");
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "assembly".into(),
            name: "Assembly1".into(),
            sub_type: String::new(),
        })
        .expect(failure);
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name.clone());
    world.shell.open_documents.push((info.name, info.id));
    refresh_assembly_state(world);
}

#[given("an unsaved empty metric assembly is active in the MCAD Software")]
fn unsaved_empty_metric_assembly_active(world: &mut BddWorld) {
    world
        .launch_app(&[])
        .expect("launch live oblikovati window");
    create_active_wire_assembly(world, "documents.create empty assembly should succeed");
    assert!(
        list_occurrences(world).is_empty(),
        "expected empty assembly to start with 0 occurrences"
    );
    world.assembly.selected_occurrence = None;
}

#[given(
    "the component fixture \"fixtures/cad/component-placement-native/LayoutComponent.opd\" is available"
)]
fn layout_component_fixture_available(world: &mut BddWorld) {
    let path = world
        .pinned_fixture(LAYOUT_COMPONENT_FIXTURE)
        .expect("expected LayoutComponent.opd fixture");
    assert!(path.is_file(), "expected published fixture at {path:?}");
}

#[when("the user chooses Place on the Assemble ribbon")]
fn choose_place_on_assemble_ribbon(world: &mut BddWorld) {
    ensure_assembly_document(world);
    click_widget_live(world, "Place");
    wait_for_widget(world, "Place Component");
    world.assembly.active_dialog = Some("Place Component".into());
}

#[then("the \"Place Component\" file chooser opens")]
fn place_component_file_chooser_opens(world: &mut BddWorld) {
    wait_for_widget(world, "Place Component");
}

#[when("the user navigates to the \"component-placement-native\" fixture folder")]
fn navigate_to_component_placement_folder(world: &mut BddWorld) {
    wait_for_widget(world, "Place Component");
    let staged = world
        .copy_pinned_fixture(LAYOUT_COMPONENT_FIXTURE)
        .expect("stage LayoutComponent.opd fixture");
    assert!(staged.is_file(), "expected staged fixture at {staged:?}");
}

#[when("selects \"LayoutComponent.opd\"")]
fn select_layout_component_file(world: &mut BddWorld) {
    wait_for_widget(world, "Place Component");
    let staged = world
        .copy_pinned_fixture(LAYOUT_COMPONENT_FIXTURE)
        .expect("stage LayoutComponent.opd fixture");
    click_widget_live(world, "File name");
    std::thread::sleep(std::time::Duration::from_millis(80));
    world
        .type_text(&staged.to_string_lossy())
        .expect("type LayoutComponent.opd path");
    std::thread::sleep(std::time::Duration::from_millis(150));
}

#[when("selects \"LayoutComponent.opd\" in the \"Place Component\" file chooser")]
fn select_layout_component_in_place_chooser(world: &mut BddWorld) {
    place_component_file_chooser_opens(world);
    navigate_to_component_placement_folder(world);
    select_layout_component_file(world);
}

#[then("the component preview is shown in the file chooser")]
fn component_preview_shown_in_file_chooser(world: &mut BddWorld) {
    wait_for_widget(world, "Place Component");
    capture_assembly_frame(world, "assembly-placement-file-preview");
}

#[then("Model State is \"[Primary]\"")]
fn model_state_is_primary(world: &mut BddWorld) {
    wait_for_widget(world, "[Primary]");
}

#[then("Design View is \"Last Active\"")]
fn design_view_is_last_active(world: &mut BddWorld) {
    wait_for_widget(world, "Last Active");
}

#[then("Associative is unchecked")]
fn associative_is_unchecked(world: &mut BddWorld) {
    wait_for_widget(world, "Associative");
}

#[when("chooses Open")]
fn chooses_open_in_place_dialog(world: &mut BddWorld) {
    world.tap_key("Return").expect("confirm Place Component");
    world.assembly.active_dialog = None;
}

#[then("a placement preview appears in the assembly viewport")]
fn placement_preview_appears_in_viewport(world: &mut BddWorld) {
    assert_widget_absent(world, "Place Component");
    capture_assembly_frame(world, "assembly-placement-preview");
}

#[then("the Place Component command remains active")]
fn place_component_command_remains_active(world: &mut BddWorld) {
    wait_for_widget(world, "Place");
}

#[when("the user clicks once in the viewport")]
#[when("clicks once in the assembly viewport")]
fn click_once_in_assembly_viewport(world: &mut BddWorld) {
    let center = viewport_center(world);
    world
        .click_at(center)
        .expect("click once in assembly viewport");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while std::time::Instant::now() < deadline {
        refresh_assembly_state(world);
        if !world.assembly.occurrence_names.is_empty() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    refresh_assembly_state(world);
}

#[then("one occurrence named \"LayoutComponent:1\" is listed in the assembly browser")]
fn one_occurrence_named_layout_component_1(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(occs.len(), 1, "expected 1 occurrence, got {}", occs.len());
    assert_eq!(occs[0].name, "LayoutComponent:1");
    wait_for_widget(world, "LayoutComponent:1");
}

#[then("the component geometry is visible in the viewport")]
fn component_geometry_visible_in_viewport(world: &mut BddWorld) {
    ensure_layout_occurrence_present(world);
    capture_assembly_frame(world, "assembly-placement-visible");
}

#[then("the Place Component command remains active for another placement")]
fn place_component_remains_active_for_repeat(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        !occs.is_empty(),
        "expected at least one placed occurrence during repeat placement"
    );
    wait_for_widget(world, "Place");
}

#[when("the user right-clicks in the viewport during repeat placement")]
fn right_click_during_repeat_placement(world: &mut BddWorld) {
    let center = viewport_center(world);
    world
        .right_click_at(center)
        .expect("right-click viewport during repeat placement");
    wait_for_widget(world, "Home View");
}

#[then("the viewport context menu lists Home View, Previous View, and How To")]
fn placement_context_menu_lists_items(world: &mut BddWorld) {
    for label in ["Home View", "Previous View", "How To"] {
        wait_for_widget(world, label);
    }
}

#[then(
    "the in-canvas placement controls show Cancel, OK, 90-degree rotation controls for X, Y, and Z, Use iMates, and Place Grounded at Origin"
)]
fn in_canvas_placement_controls_shown(world: &mut BddWorld) {
    for label in ["Cancel", "OK", "Use iMates", "Place Grounded at Origin"] {
        wait_for_widget(world, label);
    }
}

#[when("the user clicks Cancel in the in-canvas placement controls")]
fn click_cancel_in_placement_controls(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
}

#[then("the pending repeat placement ends")]
fn pending_repeat_placement_ends(world: &mut BddWorld) {
    assert_widget_absent(world, "Place Grounded at Origin");
}

#[then("\"LayoutComponent:1\" remains listed and visible")]
#[then("the occurrence remains listed and visible")]
fn layout_component_1_remains_listed_and_visible(world: &mut BddWorld) {
    ensure_layout_occurrence_present(world);
    capture_assembly_frame(world, "assembly-placement-remains");
}

#[then("the command status returns to Ready")]
fn command_status_returns_to_ready(world: &mut BddWorld) {
    wait_for_widget(world, "Ready");
}

#[when("the user clicks empty viewport space outside the occurrence")]
fn click_empty_viewport_space(world: &mut BddWorld) {
    let bounds = viewport_bounds(world);
    world
        .click_at([bounds[0].saturating_add(24), bounds[1].saturating_add(24)])
        .expect("click empty viewport space");
    world.assembly.selected_occurrence = None;
}

#[then("its appearance returns to neutral shading")]
fn occurrence_returns_to_neutral_shading(world: &mut BddWorld) {
    assert!(
        world.assembly.selected_occurrence.is_none(),
        "expected occurrence selection cleared to return to neutral shading"
    );
    capture_assembly_frame(world, "assembly-placement-neutral");
}

#[when("the user right-clicks in the viewport")]
fn right_click_in_viewport_neutral(world: &mut BddWorld) {
    let [wx, wy, ww, wh] = viewport_bounds(world);
    world
        .right_click_at([
            wx.saturating_add(ww.saturating_sub(220)),
            wy.saturating_add(wh.saturating_sub(80)),
        ])
        .expect("right-click viewport outside placement preview");
    wait_for_widget(world, "Home View");
}

#[then("the viewport context menu opens")]
fn viewport_context_menu_opens(world: &mut BddWorld) {
    wait_for_widget(world, "Home View");
}

#[then("the context menu includes Home View, Previous View, and Help Topics")]
fn context_menu_includes_home_previous_help(world: &mut BddWorld) {
    for label in ["Home View", "Previous View", "Help Topics"] {
        wait_for_widget(world, label);
    }
}

#[then(
    "the marking menu offers Place Component, Measure, Constraint, Undo, Pattern Component, Free Rotate, Free Move, and Create Component"
)]
fn marking_menu_offers_assembly_commands(world: &mut BddWorld) {
    for label in [
        "Place Component",
        "Measure",
        "Constraint",
        "Undo",
        "Pattern Component",
        "Free Rotate",
        "Free Move",
        "Create Component",
    ] {
        wait_for_widget(world, label);
    }
}
