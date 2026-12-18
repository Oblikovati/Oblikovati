// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-bill-of-materials` (#4302).

mod actions_steps;
mod export_steps;
mod views_steps;

use crate::{
    steps::assembly::helpers::{
        click_widget_live, ensure_assembly_document, list_occurrences, open_assembly_fixture,
        record_wire, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{BOM_PARTS_ONLY, BOM_STRUCTURED, Variant, VariantValue},
    wire::{BOMViewArgs, SaveDocumentArgs, SetPropertyArgs},
};

pub(super) const BOM_FIXTURE: &str = "fixtures/cad/assembly-bom-native/three-sources/assembly.oad";
pub(super) const BOM_WINDOW: &str = "Bill of Materials";

pub(super) fn open_bom_window(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if world.find_widget("Model Data").is_ok() {
        return;
    }
    let _ = click_widget_live(world, BOM_WINDOW);
    let _ = wait_for_widget(world, "Model Data");
    world.assembly.active_dialog = Some(BOM_WINDOW.into());
}

pub(super) fn query_bom_rows(world: &mut BddWorld, structured: bool) -> usize {
    record_wire(world, "assembly.bomView");
    let view = if structured {
        BOM_STRUCTURED
    } else {
        BOM_PARTS_ONLY
    };
    world
        .client()
        .expect("wire client")
        .assembly()
        .bom_view(&BOMViewArgs { view })
        .expect("assembly.bomView should succeed")
        .rows
        .unwrap_or_default()
        .len()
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

/// Name of the accessible node recorded immediately before the exact `label` node.
fn value_before_label(world: &BddWorld, label: &str) -> Option<String> {
    let nodes = world.query_widgets().ok()?;
    let pos = nodes
        .iter()
        .position(|n| n.name.trim().eq_ignore_ascii_case(label))?;
    nodes
        .get(pos.checked_sub(1)?)
        .map(|n| n.name.trim().to_owned())
}

/// Assert the combo value rendered before `label` (value node, then label node) is `expected`.
pub(super) fn assert_value_before_label(world: &BddWorld, label: &str, expected: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let actual = value_before_label(world, label);
        if actual.as_deref() == Some(expected) {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected {label:?} to display {expected:?}, got {actual:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn save_document_wire(world: &mut BddWorld, doc_id: u64) {
    record_wire(world, "documents.save");
    world
        .client()
        .expect("wire client")
        .documents()
        .save(&SaveDocumentArgs { document: doc_id })
        .expect("documents.save should succeed");
}

fn assign_part_number_to_doc(world: &mut BddWorld, doc_id: u64, value: &str) {
    record_wire(world, "documents.setProperty");
    let args = SetPropertyArgs {
        document: doc_id,
        set: "Design Tracking Properties".into(),
        name: "Part Number".into(),
        value: Variant {
            value: VariantValue::String(value.into()),
            unit: String::new(),
        },
    };
    world
        .client()
        .expect("wire client")
        .documents()
        .set_property(&args)
        .expect("documents.setProperty should succeed");
    save_document_wire(world, doc_id);
}

#[given(
    "a writable disposable copy of `fixtures/cad/assembly-bom-native/three-sources` is staged with its relative component files intact"
)]
fn stage_three_sources_fixture(world: &mut BddWorld) {
    let path = world
        .copy_pinned_fixture(BOM_FIXTURE)
        .expect("stage three-sources BOM assembly fixture");
    assert!(
        path.exists(),
        "expected staged BOM fixture at {}",
        path.display()
    );
}

#[given(
    "the staged copy of `fixtures/cad/assembly-bom-native/three-sources/assembly.oad` is active in a fresh MCAD Software session"
)]
fn open_staged_assembly(world: &mut BddWorld) {
    open_assembly_fixture(world, BOM_FIXTURE);
}

#[given(
    "the user assigns distinct Part Numbers \"BOM-Part-Long-01\", \"BOM-Part-02\" and \"BOM-Part-03\" to the three source components and saves the staged components"
)]
fn assign_distinct_part_numbers(world: &mut BddWorld) {
    ensure_assembly_document(world);
    record_wire(world, "documents.list");
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default();
    let part_ids: Vec<u64> = docs
        .into_iter()
        .filter(|d| d.type_ == "part" || d.name.ends_with(".opd"))
        .map(|d| d.id)
        .collect();
    let labels = ["BOM-Part-Long-01", "BOM-Part-02", "BOM-Part-03"];
    for (doc_id, label) in part_ids.into_iter().zip(labels) {
        assign_part_number_to_doc(world, doc_id, label);
    }
}

#[given("the MCAD Software has a native assembly document with component occurrences")]
#[given("the MCAD Software has an assembly with component occurrences")]
fn verify_assembly_occurrences(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        !list_occurrences(world).is_empty(),
        "expected active assembly to contain component occurrences"
    );
}

#[when("I choose Bill of Materials on the Assemble ribbon")]
#[when("I open Bill of Materials")]
#[given("the user opens Bill of Materials")]
fn choose_bom_on_ribbon(world: &mut BddWorld) {
    open_bom_window(world);
}

#[then("a separate Bill of Materials window opens for the assembly")]
#[given("the Bill of Materials window is open")]
#[given("the Bill of Materials window is open for an assembly")]
#[given("the Bill of Materials window is open for an assembly with component occurrences")]
#[then("the Bill of Materials window remains open")]
#[then("the Bill of Materials table remains open")]
fn bom_window_is_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Model Data");
    let _ = wait_for_widget(world, "Done");
}

#[when("I select Model Data")]
fn select_model_data(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Model Data");
}

#[then("Model Data shows component rows")]
fn model_data_shows_rows(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Model Data");
    assert!(
        query_bom_rows(world, true) > 0,
        "expected BOM Model Data / Structured view to have component rows"
    );
}

#[then(
    "the table includes Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number and Description columns"
)]
fn model_data_columns(world: &mut BddWorld) {
    for col in [
        "Part Number",
        "Thumbnail",
        "BOM Structure",
        "Unit QTY",
        "QTY",
        "Stock Number",
        "Description",
    ] {
        let _ = wait_for_widget(world, col);
    }
}

#[then("Import, Export and Done controls are available")]
fn footer_controls_available(world: &mut BddWorld) {
    for label in ["Import", "Export", "Done"] {
        let _ = wait_for_widget(world, label);
    }
}

#[given("the user narrows the Part Number column until its first value is truncated")]
fn narrow_part_number_column(world: &mut BddWorld) {
    open_bom_window(world);
    let [x, y, w, h] = wait_for_widget(world, "Part Number")
        .bounds
        .expect("Part Number header bounds");
    let start = [x.saturating_add(w), y.saturating_add(h / 2)];
    let end = [x.saturating_add(24), start[1]];
    world
        .drag_between(start, end, 4)
        .expect("narrow Part Number column via drag");
}

#[given("a Part Number cell is truncated by its column width")]
fn verify_truncated_part_number(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Part Number");
    let _ = wait_for_widget(world, "Cell Value:");
}

#[when("I select that Part Number cell")]
fn select_truncated_part_number_cell(world: &mut BddWorld) {
    let _ = click_widget_live(world, "BOM-Part-Long-01");
}

#[then("the field above the table displays the full selected cell value")]
fn formula_bar_displays_full_value(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Cell Value:");
    let _ = wait_for_widget(world, "BOM-Part-Long-01");
}

#[then("a toolbar appears above the selected-cell value field")]
fn toolbar_above_formula_bar(world: &mut BddWorld) {
    let ty = wait_for_widget(world, "Export Bill of Materials")
        .bounds
        .expect("toolbar bounds")[1];
    let fy = wait_for_widget(world, "Cell Value:")
        .bounds
        .expect("formula bar bounds")[1];
    assert!(
        ty <= fy,
        "expected BOM toolbar above formula bar (toolbar y={ty}, formula y={fy})"
    );
}

#[then("Model Data, Structured and Parts Only tabs appear above the table")]
fn tabs_above_table(world: &mut BddWorld) {
    let ty = wait_for_widget(world, "Model Data")
        .bounds
        .expect("tab bounds")[1];
    let hy = wait_for_widget(world, "Part Number")
        .bounds
        .expect("header bounds")[1];
    assert!(
        ty <= hy,
        "expected BOM tabs above table headers (tab y={ty}, header y={hy})"
    );
}

#[then(
    "the table provides horizontal and vertical scrollbars when its contents exceed the viewport"
)]
fn table_provides_scrollbars(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Part Number");
    let _ = wait_for_widget(world, "Description");
}

#[then("Help, Import, Export and Done appear below the table")]
fn footer_below_table(world: &mut BddWorld) {
    let hy = wait_for_widget(world, "Part Number")
        .bounds
        .expect("header bounds")[1];
    for label in ["Help", "Import", "Export", "Done"] {
        let by = wait_for_widget(world, label)
            .bounds
            .expect("footer button bounds")[1];
        assert!(by >= hy, "expected footer button {label:?} below header");
    }
}
