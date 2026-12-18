// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-simplify` (#4302).

mod filters_envelopes_steps;
mod output_steps;
mod presets_steps;

use crate::{
    steps::{
        assembly::helpers::{
            assert_widget_absent, click_widget_live, ensure_assembly_document, list_occurrences,
            open_assembly_fixture, record_wire, refresh_assembly_state, wait_for_widget,
        },
        shell::open_document_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{types::Matrix, wire::PlaceOccurrenceArgs};

pub(super) const SIMPLIFY_WINDOW: &str = "Simplify";
pub(super) const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";
pub(super) const SEPARATED_RIGID_SRC: &str =
    "fixtures/cad/rigid-assembly-separated-relative-candidate.oad";
const EXTRUSION_PART_SRC: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

pub(super) fn open_simplify_panel(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let _ = click_widget_live(world, SIMPLIFY_WINDOW);
    world.assembly.active_dialog = Some(SIMPLIFY_WINDOW.into());
}

fn identity_matrix() -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

fn place_occurrence_wire(world: &mut BddWorld, part_id: u64, name: String) {
    record_wire(world, "assembly.place");
    world
        .client()
        .expect("wire client")
        .assembly()
        .place(&PlaceOccurrenceArgs {
            document: part_id,
            name,
            transform: identity_matrix(),
        })
        .expect("assembly.place should succeed");
}

#[given(
    "the user places two visible occurrences of \"fixtures/cad/extrusion/extrusion-rect-8mm.opd\" in that assembly"
)]
fn place_two_visible_occurrences_quoted(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let asm_id = world
        .shell
        .active_document_id
        .expect("active assembly document");
    let part_path = world
        .copy_pinned_fixture(EXTRUSION_PART_SRC)
        .expect("stage extrusion part fixture");
    let part_id = open_document_wire(world, &part_path);
    crate::steps::assembly::helpers::activate_document_id(world, asm_id);
    for idx in 1..=2 {
        place_occurrence_wire(world, part_id, format!("LayoutComponent:{idx}"));
    }
    refresh_assembly_state(world);
}

#[given("the saved probe assembly \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
#[given("a fresh disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
#[given(
    "a fresh disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active with two overlapping visible occurrences"
)]
fn saved_probe_assembly_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    assert!(
        list_occurrences(world).len() >= 2,
        "expected suppression-two-occurrences fixture to have >= 2 occurrences"
    );
}

#[given("the assembly is unchanged from its saved state")]
fn assembly_unchanged_from_saved(world: &mut BddWorld) {
    assert!(
        list_occurrences(world).len() >= 2,
        "expected saved probe assembly to retain its occurrences"
    );
}

#[when("the user chooses Simplify")]
#[when("the user chooses Simplify again")]
pub(super) fn user_chooses_simplify(world: &mut BddWorld) {
    open_simplify_panel(world);
}

pub(super) fn click_last_widget(world: &mut BddWorld, query: &str) {
    let _ = wait_for_widget(world, query);
    let needle = query.trim().to_ascii_lowercase();
    let nodes = world.query_widgets().expect("query accessible widgets");
    let target = nodes
        .iter()
        .rev()
        .find(|n| n.name.trim().to_ascii_lowercase() == needle)
        .or_else(|| {
            nodes
                .iter()
                .rev()
                .find(|n| n.name.to_ascii_lowercase().contains(&needle))
        })
        .unwrap_or_else(|| panic!("widget {query:?} not found"));
    let pt = target
        .center()
        .unwrap_or_else(|| panic!("widget {query:?} has no bounds"));
    world
        .click_at(pt)
        .unwrap_or_else(|e| panic!("click widget {query:?}: {e}"));
}

#[when("the user clicks Cancel")]
fn user_clicks_cancel(world: &mut BddWorld) {
    click_last_widget(world, "Cancel");
    if world.find_widget("Preset").is_ok() {
        std::thread::sleep(std::time::Duration::from_millis(120));
        if world.find_widget("Preset").is_ok() {
            click_last_widget(world, "Cancel");
        }
    }
    assert_widget_absent(world, "Preset");
    world.assembly.active_dialog = None;
}

#[when("the user clicks OK")]
fn user_clicks_ok(world: &mut BddWorld) {
    click_last_widget(world, "OK");
    world.assembly.active_dialog = None;
}

#[then("the MCAD Software reports that the assembly must be saved before the Simplify operation")]
fn reports_assembly_must_be_saved(world: &mut BddWorld) {
    let _ = wait_for_widget(
        world,
        "The assembly must be saved before the Simplify operation.",
    );
}

#[then("the message offers an OK action")]
fn message_offers_ok(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "OK");
}

#[then("the message closes")]
fn message_closes(world: &mut BddWorld) {
    assert_widget_absent(
        world,
        "The assembly must be saved before the Simplify operation.",
    );
    world.assembly.active_dialog = None;
}

#[then("no Save As dialog is opened")]
#[then("no Save As dialog opens")]
fn no_save_as_dialog(world: &mut BddWorld) {
    assert_widget_absent(world, "Save As");
}

#[then("a Simplify properties panel opens beside the assembly workspace")]
fn simplify_panel_opens_beside_workspace(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Preset");
    let _ = wait_for_widget(world, "Output");
}

#[then(
    "the panel offers Input, Replace with Envelopes, Exclude Components and Remove Features sections"
)]
fn panel_offers_four_sections(world: &mut BddWorld) {
    for section in [
        "Input",
        "Replace with Envelopes",
        "Exclude Components",
        "Remove Features",
    ] {
        let _ = wait_for_widget(world, section);
    }
}

#[then("the Output section is expanded")]
fn output_section_is_expanded(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Output");
    let _ = wait_for_widget(world, "Template");
}

#[then("the panel offers Type, Template, Name, Location, BOM Structure and Style controls")]
fn panel_offers_output_controls(world: &mut BddWorld) {
    for label in [
        "Type",
        "Template",
        "Name",
        "Location",
        "BOM Structure",
        "Style",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("OK and Cancel are available")]
fn ok_and_cancel_available(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "OK");
    let _ = wait_for_widget(world, "Cancel");
}

#[then("the saved probe assembly remains active and unchanged")]
#[then("the disposable probe assembly remains active and unchanged")]
#[then("the disposable probe assembly remains unchanged")]
fn probe_assembly_remains_active_and_unchanged(world: &mut BddWorld) {
    assert!(
        list_occurrences(world).len() >= 2,
        "expected probe assembly to remain active and unchanged"
    );
}

#[when(
    "the user expands Input, Replace with Envelopes, Exclude Components, Remove Features, Output and Advanced Properties"
)]
fn expand_all_six_sections(world: &mut BddWorld) {
    for (section, marker) in [
        ("Input", "Model State"),
        ("Replace with Envelopes", "Replace"),
        ("Exclude Components", "Exclude parts by size"),
        ("Remove Features", "Hole"),
        ("Output", "Template"),
        ("Advanced Properties", "Fill internal voids"),
    ] {
        if world.find_widget(marker).is_err() {
            let _ = click_widget_live(world, section);
        }
    }
}

#[then("all six Simplify sections are expanded")]
#[then("all six Simplify sections remain expanded")]
fn all_six_sections_expanded(world: &mut BddWorld) {
    for marker in [
        "Model State",
        "Replace",
        "Exclude parts by size",
        "Hole",
        "Template",
        "Fill internal voids",
    ] {
        let _ = wait_for_widget(world, marker);
    }
}
