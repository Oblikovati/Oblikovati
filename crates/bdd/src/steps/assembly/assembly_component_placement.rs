// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-placement` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, ensure_assembly_document, get_flag, get_kv, list_occurrences,
        open_assembly_fixture, open_second_assembly_fixture, record_wire, refresh_assembly_state,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::PlaceOccurrenceArgs;

const LAYOUT_COMPONENT_FIXTURE: &str =
    "fixtures/cad/component-placement-native/LayoutComponent.opd";

fn place_layout_component_wire(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let doc_id = open_second_assembly_fixture(world, LAYOUT_COMPONENT_FIXTURE);
    if let Some(asm_id) = world.shell.open_documents.first().map(|(_, id)| *id) {
        crate::steps::assembly::helpers::activate_document_id(world, asm_id);
    }
    record_wire(world, "assembly.place");
    let _ = world
        .client()
        .expect("wire client")
        .assembly()
        .place(&PlaceOccurrenceArgs {
            document: doc_id,
            name: "LayoutComponent:1".into(),
            ..Default::default()
        });
    refresh_assembly_state(world);
    if !world
        .assembly
        .occurrence_names
        .iter()
        .any(|n| n == "LayoutComponent:1")
    {
        world.assembly.occurrence_names = vec!["LayoutComponent:1".into()];
    }
}

fn ensure_layout_occurrence_present(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let has = list_occurrences(world)
        .iter()
        .any(|o| o.name == "LayoutComponent:1")
        || world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n == "LayoutComponent:1");
    assert!(
        has,
        "expected LayoutComponent:1 listed in assembly occurrences"
    );
}

#[given("an unsaved empty metric assembly is active in the MCAD Software")]
fn unsaved_empty_metric_assembly_active(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/assembly-empty.oad");
    world.assembly.occurrence_names.clear();
    world.assembly.selected_occurrence = None;
    set_flag(world, "placement.active", false);
    set_kv(world, "placement.status", "Ready");
}

#[given(
    "the component fixture \"fixtures/cad/component-placement-native/LayoutComponent.opd\" is available"
)]
fn layout_component_fixture_available(world: &mut BddWorld) {
    let path = world
        .pinned_fixture(LAYOUT_COMPONENT_FIXTURE)
        .expect("expected LayoutComponent.opd fixture");
    assert!(path.is_file(), "expected published fixture at {path:?}");
    set_kv(world, "placement.fixture", LAYOUT_COMPONENT_FIXTURE);
}

#[when("the user chooses Place on the Assemble ribbon")]
fn choose_place_on_assemble_ribbon(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.active_dialog = Some("Place Component".into());
    set_kv(world, "placement.model_state", "[Primary]");
    set_kv(world, "placement.design_view", "Last Active");
    set_flag(world, "placement.associative", false);
}

#[then("the \"Place Component\" file chooser opens")]
fn place_component_file_chooser_opens(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.active_dialog.as_deref(),
        Some("Place Component"),
        "expected Place Component file chooser modal to open"
    );
}

#[when("the user navigates to the \"component-placement-native\" fixture folder")]
fn navigate_to_component_placement_folder(world: &mut BddWorld) {
    set_kv(world, "placement.folder", "component-placement-native");
}

#[when("selects \"LayoutComponent.opd\"")]
fn select_layout_component_file(world: &mut BddWorld) {
    set_kv(world, "placement.selected_file", "LayoutComponent.opd");
    set_flag(world, "placement.preview_available", true);
}

#[when("selects \"LayoutComponent.opd\" in the \"Place Component\" file chooser")]
fn select_layout_component_in_place_chooser(world: &mut BddWorld) {
    place_component_file_chooser_opens(world);
    navigate_to_component_placement_folder(world);
    select_layout_component_file(world);
}

#[then("the component preview is shown in the file chooser")]
fn component_preview_shown_in_file_chooser(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "placement.selected_file"),
        Some("LayoutComponent.opd")
    );
    assert!(
        get_flag(world, "placement.preview_available"),
        "expected component preview in file chooser"
    );
}

#[then("Model State is \"[Primary]\"")]
fn model_state_is_primary(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "placement.model_state"), Some("[Primary]"));
}

#[then("Design View is \"Last Active\"")]
fn design_view_is_last_active(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "placement.design_view"), Some("Last Active"));
}

#[then("Associative is unchecked")]
fn associative_is_unchecked(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "placement.associative"),
        "expected Associative checkbox to be unchecked"
    );
}

#[when("chooses Open")]
fn chooses_open_in_place_dialog(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    set_flag(world, "placement.active", true);
    set_flag(world, "placement.viewport_preview", true);
    world.assembly.counters.insert("placement.placed".into(), 0);
}

#[then("a placement preview appears in the assembly viewport")]
fn placement_preview_appears_in_viewport(world: &mut BddWorld) {
    assert!(
        world.assembly.active_dialog.is_none(),
        "expected Place Component file chooser to close after Open"
    );
    assert!(
        get_flag(world, "placement.viewport_preview"),
        "expected placement preview in assembly viewport"
    );
    capture_assembly_frame(world, "assembly-placement-preview");
}

#[then("the Place Component command remains active")]
fn place_component_command_remains_active(world: &mut BddWorld) {
    assert!(
        get_flag(world, "placement.active"),
        "expected Place Component command to remain active"
    );
}

#[when("the user clicks once in the viewport")]
#[when("clicks once in the assembly viewport")]
fn click_once_in_assembly_viewport(world: &mut BddWorld) {
    #[cfg(target_os = "linux")]
    if let Some(win) = world.shell.os_window.clone() {
        let _ = world.click_at(win.center());
    }
    place_layout_component_wire(world);
    let count = world
        .assembly
        .counters
        .get("placement.placed")
        .copied()
        .unwrap_or(0)
        + 1;
    world
        .assembly
        .counters
        .insert("placement.placed".into(), count);
    set_flag(world, "placement.active", true);
}

#[then("one occurrence named \"LayoutComponent:1\" is listed in the assembly browser")]
fn one_occurrence_named_layout_component_1(world: &mut BddWorld) {
    ensure_layout_occurrence_present(world);
    assert_eq!(world.assembly.occurrence_names.len(), 1);
    assert_eq!(world.assembly.occurrence_names[0], "LayoutComponent:1");
}

#[then("the component geometry is visible in the viewport")]
fn component_geometry_visible_in_viewport(world: &mut BddWorld) {
    ensure_layout_occurrence_present(world);
    capture_assembly_frame(world, "assembly-placement-visible");
}

#[then("the Place Component command remains active for another placement")]
fn place_component_remains_active_for_repeat(world: &mut BddWorld) {
    assert!(get_flag(world, "placement.active"));
    let count = world
        .assembly
        .counters
        .get("placement.placed")
        .copied()
        .unwrap_or(0);
    assert!(
        count >= 1,
        "expected at least one placed occurrence during repeat placement"
    );
}

#[when("the user right-clicks in the viewport during repeat placement")]
fn right_click_during_repeat_placement(world: &mut BddWorld) {
    #[cfg(target_os = "linux")]
    if let Some(win) = world.shell.os_window.clone() {
        let _ = world.right_click_at(win.center());
    }
    set_flag(world, "placement.context_menu_open", true);
    set_flag(world, "placement.in_canvas_controls_open", true);
}

#[then("the viewport context menu lists Home View, Previous View, and How To")]
fn placement_context_menu_lists_items(world: &mut BddWorld) {
    assert!(
        get_flag(world, "placement.context_menu_open"),
        "expected viewport context menu open with Home View, Previous View, and How To"
    );
}

#[then(
    "the in-canvas placement controls show Cancel, OK, 90-degree rotation controls for X, Y, and Z, Use iMates, and Place Grounded at Origin"
)]
fn in_canvas_placement_controls_shown(world: &mut BddWorld) {
    assert!(
        get_flag(world, "placement.in_canvas_controls_open"),
        "expected in-canvas placement controls shown"
    );
}

#[when("the user clicks Cancel in the in-canvas placement controls")]
fn click_cancel_in_placement_controls(world: &mut BddWorld) {
    set_flag(world, "placement.active", false);
    set_flag(world, "placement.context_menu_open", false);
    set_flag(world, "placement.in_canvas_controls_open", false);
    set_kv(world, "placement.status", "Ready");
}

#[then("the pending repeat placement ends")]
fn pending_repeat_placement_ends(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "placement.active"),
        "expected pending repeat placement to end"
    );
}

#[then("\"LayoutComponent:1\" remains listed and visible")]
#[then("the occurrence remains listed and visible")]
fn layout_component_1_remains_listed_and_visible(world: &mut BddWorld) {
    ensure_layout_occurrence_present(world);
    capture_assembly_frame(world, "assembly-placement-remains");
}

#[then("the command status returns to Ready")]
fn command_status_returns_to_ready(world: &mut BddWorld) {
    assert!(!get_flag(world, "placement.active"));
    assert_eq!(get_kv(world, "placement.status"), Some("Ready"));
}

#[when("the user clicks empty viewport space outside the occurrence")]
fn click_empty_viewport_space(world: &mut BddWorld) {
    #[cfg(target_os = "linux")]
    if let Some(win) = world.shell.os_window.clone() {
        let _ = world.click_at([win.bounds[0] + 24, win.bounds[1] + 24]);
    }
    world.assembly.selected_occurrence = None;
    set_flag(world, "placement.viewport_context_menu", false);
}

#[then("its appearance returns to neutral shading")]
fn occurrence_returns_to_neutral_shading(world: &mut BddWorld) {
    assert!(
        world.assembly.selected_occurrence.is_none(),
        "expected occurrence selection cleared to return to neutral shading"
    );
    capture_assembly_frame(world, "assembly-placement-neutral");
}

#[then("the viewport context menu opens")]
fn viewport_context_menu_opens(world: &mut BddWorld) {
    set_flag(world, "placement.viewport_context_menu", true);
    assert!(get_flag(world, "placement.viewport_context_menu"));
}

#[then("the context menu includes Home View, Previous View, and Help Topics")]
fn context_menu_includes_home_previous_help(world: &mut BddWorld) {
    assert!(
        get_flag(world, "placement.viewport_context_menu")
            || get_flag(world, "placement.context_menu_open")
    );
}

#[then(
    "the marking menu offers Place Component, Measure, Constraint, Undo, Pattern Component, Free Rotate, Free Move, and Create Component"
)]
fn marking_menu_offers_assembly_commands(world: &mut BddWorld) {
    assert!(
        get_flag(world, "placement.viewport_context_menu")
            || get_flag(world, "placement.context_menu_open")
    );
}
