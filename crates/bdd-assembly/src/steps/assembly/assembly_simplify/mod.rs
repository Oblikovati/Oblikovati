// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-simplify` (#4302).

mod filters_envelopes_steps;
mod output_steps;
mod presets_steps;
mod view_steps;

use crate::{
    a11y::A11yNode,
    steps::{
        assembly::{
            component_copy_window::{PATIENCE, dialog_bounds},
            helpers::{
                ensure_assembly_document, list_occurrences, open_assembly_fixture, record_wire,
                refresh_assembly_state, wait_for_widget,
            },
        },
        expect,
        shell::{
            live_controls::{click, still_control},
            open_document_wire,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::Matrix,
    wire::{DocumentInfo, PlaceOccurrenceArgs},
};

const COMMAND: &str = "Simplify";
/// A list and each row of an open list.
const LIST_ROW: &str = "list item";
pub(super) const SIMPLIFY_WINDOW: &str = "Simplify Assembly";
const NEEDS_FILE: &str = "The assembly must be saved before the Simplify operation.";
/// The sections with a control that only an open section shows.
const SECTIONS: [(&str, &str); 6] = [
    ("Input", "Model State"),
    ("Replace with Envelopes", "Top"),
    ("Exclude Components", "Exclude parts by size"),
    ("Remove Features", "Hole"),
    ("Output", "Template"),
    ("Advanced Properties", "Fill internal voids"),
];
pub(super) const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";
pub(super) const SEPARATED_RIGID_SRC: &str =
    "fixtures/cad/rigid-assembly-separated-relative-candidate.oad";
const EXTRUSION_PART_SRC: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

pub(super) fn open_simplify_panel(world: &mut BddWorld) {
    ensure_assembly_document(world);
    // A narrow ribbon shows only the name of the group, and a click on it shows the command.
    if !ribbon_has(world, COMMAND) {
        click_button(world, "Simplification");
    }
    click_button(world, COMMAND);
    world.assembly.active_dialog = Some(SIMPLIFY_WINDOW.into());
}

fn ribbon_has(world: &BddWorld, command: &str) -> bool {
    let nodes = world.query_widgets().expect("accessible widgets");
    let mut buttons = nodes.iter().filter(|node| node.role == "button");
    buttons.any(|node| node.name == command && node.center().is_some())
}

pub(super) fn click_button(world: &mut BddWorld, name: &str) {
    click(world, "button", name);
}

/// A button of the window that stays lit while its choice is active.
pub(super) fn button_is_on(world: &BddWorld, name: &str, expected: bool) {
    let read = || {
        let nodes = world.query_widgets().ok()?;
        let mut buttons = nodes.iter().rev().filter(|node| node.role == "button");
        let on = buttons.find(|node| node.name == name)?.checked;
        (on == expected).then_some(())
    };
    let reached = wait_for(PATIENCE, read);
    assert!(
        reached.is_some(),
        "button {name:?}: expected on = {expected}"
    );
}

/// Open a section when it is closed, and show a control in it.
pub(super) fn open_section(world: &mut BddWorld, title: &str, control: &str) {
    close_list(world, title);
    // The state is known only when the window is there.
    let section = still_control(world, "button", title);
    if !section.checked {
        click_button(world, title);
    }
    button_is_on(world, title, true);
    bring_into_view(world, control);
}

/// A click beside an open list only closes the list.
fn close_list(world: &mut BddWorld, beside: &str) {
    if !open_rows(world).is_empty() {
        click_button(world, beside);
        rows_of_open_list(world, &[]);
    }
}

/// Turn the wheel over the window until the control is in view.
pub(super) fn bring_into_view(world: &mut BddWorld, name: &str) {
    let node = wait_for_widget(world, name);
    let shown = world.scroll_into_view(node);
    let _ = shown.unwrap_or_else(|e| panic!("show {name:?}: {e}"));
}

pub(super) fn field_shows(world: &mut BddWorld, field: &str, value: &str) {
    bring_into_view(world, field);
    expect::field_value(world, field, value);
}

pub(super) fn open_list(world: &mut BddWorld, field: &str) {
    click(world, LIST_ROW, field);
    let opened = wait_for(PATIENCE, || (!open_rows(world).is_empty()).then_some(()));
    assert!(opened.is_some(), "{field:?}: expected an open list");
}

/// Click the row `choice` of the list `field`, which can be open already.
pub(super) fn choose_in_list(world: &mut BddWorld, field: &str, choice: &str) {
    if open_rows(world).is_empty() {
        open_list(world, field);
    }
    click(world, LIST_ROW, choice);
    rows_of_open_list(world, &[]);
}

/// The rows of the list that is open now. A closed list has the same role, but it has a value, and
/// the ribbon has rows that are not above the window.
fn open_rows(world: &BddWorld) -> Vec<String> {
    let nodes = world.query_widgets().unwrap_or_default();
    let Some([left, _, width, _]) = dialog_bounds(&nodes, SIMPLIFY_WINDOW) else {
        return Vec::new();
    };
    let is_above = |node: &A11yNode| {
        let center = node.center();
        center.is_some_and(|[x, _]| (left..left + width).contains(&x))
    };
    let rows = nodes.into_iter().filter(|node| node.role == "list item");
    let rows = rows.filter(|node| node.value.is_empty() && is_above(node));
    rows.map(|node| node.name).collect()
}

/// The open list has these rows, and no other row.
pub(super) fn rows_of_open_list(world: &BddWorld, wanted: &[&str]) {
    let same = || (open_rows(world) == wanted).then_some(());
    let reached = wait_for(PATIENCE, same);
    let rows = open_rows(world);
    assert!(
        reached.is_some(),
        "rows of the list: expected {wanted:?}, got {rows:?}"
    );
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
    record_placements(world);
    let count = world.assembly.recorded_placements.len();
    assert_eq!(count, 2, "{SUPPRESSION_TWO_SRC}: expected two occurrences");
}

/// The name of the file of the source assembly, without its type.
pub(super) fn source_stem(world: &BddWorld) -> String {
    let file = world.assembly.opened_fixture.as_deref();
    let stem = file.and_then(|it| std::path::Path::new(it).file_stem());
    let stem = stem.unwrap_or_else(|| panic!("{file:?}: expected the file of an assembly"));
    stem.to_string_lossy().into_owned()
}

fn placements(world: &BddWorld) -> Vec<(u64, [f64; 16])> {
    let rows = list_occurrences(world).into_iter();
    rows.map(|it| (it.id, it.transform.cells)).collect()
}

/// A step that must not change the assembly compares it with these placements.
pub(super) fn record_placements(world: &mut BddWorld) {
    world.assembly.recorded_placements = placements(world);
}

pub(super) fn open_documents(world: &BddWorld) -> Vec<DocumentInfo> {
    let listed = world.client().expect("wire client").documents().list();
    let listed = listed.expect("documents.list");
    listed.documents.unwrap_or_default()
}

pub(super) fn active_document(world: &BddWorld) -> DocumentInfo {
    let mut documents = open_documents(world).into_iter();
    documents.find(|it| it.active).expect("an active document")
}

#[given("the assembly is unchanged from its saved state")]
fn assembly_unchanged_from_saved(world: &mut BddWorld) {
    let document = active_document(world);
    assert!(
        !document.dirty,
        "{}: expected no change to save",
        document.name
    );
}

#[when("the user chooses Simplify")]
#[when("the user chooses Simplify again")]
pub(super) fn user_chooses_simplify(world: &mut BddWorld) {
    open_simplify_panel(world);
}

#[when("the user clicks Cancel")]
fn user_clicks_cancel(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some(SIMPLIFY_WINDOW) {
        click_button(world, "Cancel");
        expect::dialog_absent(world, SIMPLIFY_WINDOW);
        world.assembly.active_dialog = None;
        return;
    }
    // The lookup prefers the window in front, thus a message gets the click before the panel below
    // it. Some panels close with Done and have no Cancel.
    let has_cancel = wait_for(PATIENCE, || {
        let nodes = world.query_widgets().ok()?;
        let has = |label: &str| {
            let mut buttons = nodes.iter().filter(|node| node.role == "button");
            buttons.any(|node| node.name == label && node.center().is_some())
        };
        (has("Cancel") || has("Done")).then(|| has("Cancel"))
    });
    let label = if has_cancel == Some(false) {
        "Done"
    } else {
        "Cancel"
    };
    let clicked = world.click_widget(label);
    clicked.unwrap_or_else(|cause| panic!("click {label}: {cause}"));
    expect::dialog_absent(world, SIMPLIFY_WINDOW);
    world.assembly.active_dialog = None;
}

#[when("the user clicks OK")]
fn user_clicks_ok(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() == Some(SIMPLIFY_WINDOW) {
        click_button(world, "OK");
        world.assembly.active_dialog = None;
        return;
    }
    let found = wait_for(PATIENCE, || {
        let nodes = world.query_widgets().ok()?;
        nodes
            .into_iter()
            .rev()
            .find(|n| {
                n.name == "OK"
                    && matches!(n.role.as_str(), "button" | "menu item" | "list item")
                    && n.center().is_some()
            })
            .and_then(|n| n.center())
    });
    if let Some(center) = found {
        world.click_at(center).expect("click active dialog OK");
    } else {
        click_button(world, "OK");
    }
    world.assembly.active_dialog = None;
}

#[then("the MCAD Software reports that the assembly must be saved before the Simplify operation")]
fn reports_assembly_must_be_saved(world: &mut BddWorld) {
    expect::panel_open(world, &[COMMAND], true);
    expect::text_shown(world, &[NEEDS_FILE]);
    expect::dialog_absent(world, SIMPLIFY_WINDOW);
}

#[then("the message offers an OK action")]
fn message_offers_ok(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[then("the message closes")]
fn message_closes(world: &mut BddWorld) {
    expect::text_absent(world, &[NEEDS_FILE]);
    expect::dialog_absent(world, COMMAND);
}

#[then("no Save As dialog is opened")]
#[then("no Save As dialog opens")]
fn no_save_as_dialog(world: &mut BddWorld) {
    expect::dialog_absent(world, "Save As");
}

#[then("a Simplify properties panel opens beside the assembly workspace")]
fn simplify_panel_opens_beside_workspace(world: &mut BddWorld) {
    expect::panel_open(world, &[SIMPLIFY_WINDOW], true);
    let nodes = world.query_widgets().expect("accessible widgets");
    let window = dialog_bounds(&nodes, SIMPLIFY_WINDOW).expect("the bounds of the window");
    let view = world
        .shell
        .os_window
        .as_ref()
        .expect("a live window")
        .bounds;
    let is_beside = window[0] > view[0] + view[2] / 2;
    assert!(
        is_beside,
        "window {window:?}: expected it in the right half of {view:?}"
    );
}

#[then(
    "the panel offers Input, Replace with Envelopes, Exclude Components and Remove Features sections"
)]
fn panel_offers_four_sections(world: &mut BddWorld) {
    for (section, _) in &SECTIONS[..4] {
        button_is_on(world, section, false);
    }
}

#[then("the Output section is expanded")]
fn output_section_is_expanded(world: &mut BddWorld) {
    button_is_on(world, "Output", true);
    let _ = wait_for_widget(world, "Template");
}

#[then("the panel offers Type, Template, Name, Location, BOM Structure and Style controls")]
fn panel_offers_output_controls(world: &mut BddWorld) {
    let stem = source_stem(world);
    expect::field_value(world, "Type", "New Part File");
    expect::field_value(world, "Name", &format!("{stem}_Simplified"));
    expect::widget_enabled(
        world,
        &["Template", "Location", "BOM Structure", "Style"],
        true,
    );
}

#[then("OK and Cancel are available")]
fn ok_and_cancel_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Cancel"], true);
}

#[then("the saved probe assembly remains active and unchanged")]
#[then("the disposable probe assembly remains active and unchanged")]
#[then("the disposable probe assembly remains unchanged")]
fn probe_assembly_remains_active_and_unchanged(world: &mut BddWorld) {
    let document = active_document(world);
    assert_eq!(
        document.type_, "assembly",
        "{}: active document",
        document.name
    );
    assert!(
        !document.dirty,
        "{}: expected no change to save",
        document.name
    );
    assert_eq!(placements(world), world.assembly.recorded_placements);
}

#[when(
    "the user expands Input, Replace with Envelopes, Exclude Components, Remove Features, Output and Advanced Properties"
)]
fn expand_all_six_sections(world: &mut BddWorld) {
    for (section, control) in SECTIONS {
        open_section(world, section, control);
    }
}

#[then("all six Simplify sections are expanded")]
#[then("all six Simplify sections remain expanded")]
fn all_six_sections_expanded(world: &mut BddWorld) {
    for (section, _) in SECTIONS {
        button_is_on(world, section, true);
    }
}
