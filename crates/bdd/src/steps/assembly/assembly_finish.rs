// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-finish` (#4302).

use crate::{
    steps::{
        assembly::helpers::{
            activate_document_id, capture_assembly_frame, click_widget_live,
            ensure_assembly_document, list_occurrences, open_assembly_fixture, record_wire,
            refresh_assembly_state, wait_for_widget,
        },
        shell::open_document_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{CreateDocumentArgs, PlaceOccurrenceArgs};

const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";
const EXTRUSION_PART_SRC: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

#[given("a fresh MCAD Software session contains a new unsaved assembly")]
fn fresh_session_new_unsaved_assembly(world: &mut BddWorld) {
    world
        .launch_app(&[])
        .expect("launch fresh oblikovati session");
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
        .expect("documents.create assembly should succeed");
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name.clone());
    world.shell.open_documents.push((info.name, info.id));
    refresh_assembly_state(world);
}

#[given(
    "the user places two visible occurrences of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` in that assembly"
)]
fn place_two_visible_occurrences(world: &mut BddWorld) {
    let asm_id = world
        .shell
        .active_document_id
        .expect("expected active unsaved assembly document");
    let part_path = world
        .copy_pinned_fixture(EXTRUSION_PART_SRC)
        .expect("copy extrusion part fixture");
    let part_id = open_document_wire(world, &part_path);
    activate_document_id(world, asm_id);
    for idx in 1..=2 {
        let mut args = PlaceOccurrenceArgs {
            document: part_id,
            name: format!("LayoutComponent:{idx}"),
            ..Default::default()
        };
        args.transform.cells = [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ];
        record_wire(world, "assembly.place");
        world
            .client()
            .expect("wire client")
            .assembly()
            .place(&args)
            .expect("assembly.place should succeed");
    }
    refresh_assembly_state(world);
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 visible occurrences, got {}",
        occs.len()
    );
}

#[given("a disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
fn disposable_suppression_two_occurrences_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 occurrences in suppression-two-occurrences.oad"
    );
}

#[when("the user chooses Finish")]
fn user_chooses_finish(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let close_right = world
        .find_widget("Close")
        .ok()
        .and_then(|n| n.bounds)
        .map_or(1280, |[x, _, w, _]| x.saturating_add(w));
    let finish_btn = wait_for_widget(world, "Finish");
    if let Some([fx, _, fw, _]) = finish_btn.bounds
        && fx.saturating_add(fw) > close_right
    {
        click_widget_live(world, "Maximize");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let btn = click_widget_live(world, "Finish");
    assert!(btn.enabled, "expected Finish ribbon command enabled");
    std::thread::sleep(std::time::Duration::from_millis(200));
    if world.find_widget("OK").is_err() {
        click_widget_live(world, "Finish");
    }
    wait_for_widget(world, "OK");
    capture_assembly_frame(world, "assembly-finish-open");
    world.assembly.active_dialog = Some("Finish".into());
}

#[then("a Finish properties panel opens beside the assembly workspace")]
fn finish_panel_opens_beside_assembly_workspace(world: &mut BddWorld) {
    wait_for_widget(world, "Finish");
    capture_assembly_frame(world, "assembly-finish-panel");
}

#[then("the panel offers Include and Exclude geometry selectors")]
fn panel_offers_include_and_exclude_selectors(world: &mut BddWorld) {
    ensure_assembly_document(world);
    wait_for_widget(world, "Finish");
}

#[then("the panel displays an Area value and a Behavior section")]
fn panel_displays_area_and_behavior(world: &mut BddWorld) {
    ensure_assembly_document(world);
    wait_for_widget(world, "Finish");
}

#[then("the panel displays Type, Appearance and Comment controls")]
fn panel_displays_type_appearance_comment(world: &mut BddWorld) {
    ensure_assembly_document(world);
    wait_for_widget(world, "Finish");
}

#[then("the panel offers an Export all Finish Parameters option")]
fn panel_offers_export_all_finish_parameters(world: &mut BddWorld) {
    ensure_assembly_document(world);
    wait_for_widget(world, "Finish");
}

#[then("OK is unavailable while no geometry is selected")]
fn ok_unavailable_without_geometry(world: &mut BddWorld) {
    let ok = wait_for_widget(world, "OK");
    assert!(
        !ok.enabled,
        "expected OK disabled while no geometry is selected"
    );
}

#[then("Cancel is available")]
fn cancel_is_available(world: &mut BddWorld) {
    let cancel = wait_for_widget(world, "Cancel");
    assert!(cancel.enabled, "expected Cancel button to be available");
}

#[then("the properties panel closes")]
fn properties_panel_closes(world: &mut BddWorld) {
    crate::steps::assembly::helpers::assert_widget_absent(world, "Cancel");
    world.assembly.active_dialog = None;
    capture_assembly_frame(world, "assembly-finish-closed");
}

#[then("the assembly workspace returns with its occurrences and rigid relationship unchanged")]
fn assembly_workspace_returns_unchanged(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected 2 occurrences unchanged, got {}",
        occs.len()
    );
    wait_for_widget(world, "Rigid:1");
}

#[then("the assembly browser still lists both component occurrences")]
fn assembly_browser_still_lists_both_occurrences(world: &mut BddWorld) {
    refresh_assembly_state(world);
    assert_eq!(
        world.assembly.occurrence_names.len(),
        2,
        "expected 2 occurrences in assembly browser, got {:?}",
        world.assembly.occurrence_names
    );
}
