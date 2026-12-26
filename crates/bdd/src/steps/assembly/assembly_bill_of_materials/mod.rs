// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-bill-of-materials` (#4302).

mod actions_steps;
mod export_steps;
mod grid;
mod views_steps;

use crate::{
    steps::{
        assembly::helpers::{
            click_widget_live, ensure_assembly_document, list_occurrences, open_assembly_fixture,
            record_wire, right_click_widget_live, wait_for_widget,
        },
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{Variant, VariantValue},
    wire::{SaveDocumentArgs, SetPropertyArgs},
};

pub(super) const BOM_FIXTURE: &str = "fixtures/cad/assembly-bom-native/three-sources/assembly.oad";
const SETTLE_TIME: std::time::Duration = std::time::Duration::from_secs(3);
pub(super) const BOM_WINDOW: &str = "Bill of Materials";

const PART_NUMBERS: [&str; 3] = ["BOM-Part-Long-01", "BOM-Part-02", "BOM-Part-03"];

fn open_bom_window(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if world.find_widget("Cell Value:").is_ok() {
        return;
    }
    let _ = click_widget_live(world, BOM_WINDOW);
    let _ = wait_for_widget(world, "Cell Value:");
    world.assembly.active_dialog = Some(BOM_WINDOW.into());
}

/// The tab of a view tells in its text that the view is disabled.
fn tab_name(world: &BddWorld, view: &str) -> String {
    let disabled = format!("{view} (Disabled)");
    let nodes = world.query_widgets().expect("query the tabs");
    match nodes.iter().any(|node| node.name == disabled) {
        true => disabled,
        false => view.to_owned(),
    }
}

fn select_tab(world: &mut BddWorld, view: &str) {
    let name = tab_name(world, view);
    let _ = click_widget_live(world, &name);
    expect::widget_checked(world, &[&name], true);
}

fn open_tab_menu(world: &mut BddWorld, view: &str) {
    let name = tab_name(world, view);
    let _ = right_click_widget_live(world, &name);
    let _ = wait_for_widget(world, "Enable BOM View");
}

fn enable_view(world: &mut BddWorld, view: &str, enable: bool) {
    let wanted = match enable {
        true => view.to_owned(),
        false => format!("{view} (Disabled)"),
    };
    if tab_name(world, view) != wanted {
        open_tab_menu(world, view);
        let row = if enable {
            "Enable BOM View"
        } else {
            "Disable BOM View"
        };
        let _ = click_widget_live(world, row);
    }
    expect::label_shown(world, &wanted);
}

fn open_view_properties(world: &mut BddWorld, view: &str) {
    open_tab_menu(world, view);
    let _ = click_widget_live(world, "View Properties");
    let _ = wait_for_widget(world, &format!("{view} Properties"));
}

/// Open the list `caption` and choose one of its rows.
fn choose(world: &mut BddWorld, caption: &str, row: &str) {
    open_list(world, caption, &[row]);
    click_row(world, row);
    expect::field_value(world, caption, row);
}

/// Open the list `caption` and wait for its rows. A tab or a column head behind the list can have
/// the same name as a row, thus each name must come one more time.
fn open_list(world: &mut BddWorld, caption: &str, rows: &[&str]) {
    let count = |world: &BddWorld| -> Option<Vec<usize>> {
        let nodes = world.query_widgets().ok()?;
        let named = |row: &&str| nodes.iter().filter(|node| node.name == **row).count();
        Some(rows.iter().map(named).collect())
    };
    let before = count(world).expect("query the rows");
    let _ = click_widget_live(world, caption);
    let opened = wait_for(SETTLE_TIME, || {
        let now = count(world)?;
        now.iter()
            .zip(&before)
            .all(|(now, old)| now > old)
            .then_some(())
    });
    assert!(
        opened.is_some(),
        "the list {caption:?} has no rows {rows:?}"
    );
}

/// The open list is the last control, and in its first frame its rows have no area yet.
fn click_row(world: &mut BddWorld, row: &str) {
    let center = wait_for(SETTLE_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let last = nodes.iter().rfind(|node| node.name == row)?;
        last.center()
    });
    let center = center.unwrap_or_else(|| panic!("the open list has no row {row:?}"));
    let clicked = world.click_at(center);
    clicked.unwrap_or_else(|cause| panic!("click the row {row:?}: {cause}"));
}

/// OK or Cancel of the dialog in front.
fn leave_dialog(world: &mut BddWorld, title: &str, button: &str) {
    let _ = click_widget_live(world, button);
    expect::dialog_absent(world, title);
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
    assert_eq!(
        part_ids.len(),
        PART_NUMBERS.len(),
        "open parts of the assembly"
    );
    for (doc_id, label) in part_ids.into_iter().zip(PART_NUMBERS) {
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
    let window = wait_for_widget(world, BOM_WINDOW);
    assert_eq!(window.role, "dialog", "{BOM_WINDOW:?} must be a window");
    expect::widget_enabled(world, &["Done"], true);
    let _ = grid::wait_for_head(world, "Part Number");
}

#[when("I select Model Data")]
fn select_model_data(world: &mut BddWorld) {
    select_tab(world, "Model Data");
}

#[then("Model Data shows component rows")]
fn model_data_shows_rows(world: &mut BddWorld) {
    expect::widget_checked(world, &["Model Data"], true);
    grid::assert_column(world, "Part Number", &PART_NUMBERS);
    grid::assert_column(world, "QTY", &["1", "1", "1"]);
}

#[then(
    "the table includes Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number and Description columns"
)]
fn model_data_columns(world: &mut BddWorld) {
    for name in [
        "Part Number",
        "Thumbnail",
        "BOM Structure",
        "Unit QTY",
        "QTY",
        "Stock Number",
        "Description",
    ] {
        let _ = grid::wait_for_head(world, name);
    }
}

#[then("Import, Export and Done controls are available")]
fn footer_controls_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Import", "Export", "Done"], true);
}

#[given("the user narrows the Part Number column until its first value is truncated")]
fn narrow_part_number_column(world: &mut BddWorld) {
    open_bom_window(world);
    let [left, top, _, height] = grid::wait_for_head(world, "Part Number");
    let next = grid::wait_for_head(world, "Thumbnail");
    // The text of a column starts 8 pixels after its edge, and the edge takes a press for 4 pixels.
    let edge = next[0] - 8;
    let y = top + height / 2;
    let moved = world.drag_between([edge, y], [left + 70, y], 6);
    moved.expect("drag the edge of the Part Number column");
}

#[given("a Part Number cell is truncated by its column width")]
fn verify_truncated_part_number(world: &mut BddWorld) {
    let cut = grid::cut_part_number(world);
    assert!(cut.is_some(), "expected a Part Number with dots at its end");
}

#[when("I select that Part Number cell")]
fn select_truncated_part_number_cell(world: &mut BddWorld) {
    let [x, y, width, height] = grid::cut_part_number(world).expect("a cut Part Number");
    let clicked = world.click_at([x + width / 2, y + height / 2]);
    clicked.expect("click the cut Part Number");
}

#[then("the field above the table displays the full selected cell value")]
fn formula_bar_displays_full_value(world: &mut BddWorld) {
    expect::field_value(world, "Cell Value:", PART_NUMBERS[0]);
}

fn top_of(world: &BddWorld, name: &str) -> i16 {
    let area = wait_for_widget(world, name).bounds;
    area.unwrap_or_else(|| panic!("{name:?} is not on the screen"))[1]
}

#[then("a toolbar appears above the selected-cell value field")]
fn toolbar_above_formula_bar(world: &mut BddWorld) {
    let field = top_of(world, "Cell Value:");
    let buttons = [
        "Export Bill of Materials",
        "Item Renumber",
        "Add Custom Property Columns",
        "Sort",
    ];
    for button in buttons {
        let top = top_of(world, button);
        assert!(top < field, "{button:?} at {top}, expected above {field}");
    }
}

#[then("Model Data, Structured and Parts Only tabs appear above the table")]
fn tabs_above_table(world: &mut BddWorld) {
    let head = grid::wait_for_head(world, "Part Number")[1];
    for view in ["Model Data", "Structured", "Parts Only"] {
        let name = tab_name(world, view);
        let top = top_of(world, &name);
        assert!(top < head, "tab {name:?} at {top}, expected above {head}");
    }
}

#[then(
    "the table provides horizontal and vertical scrollbars when its contents exceed the viewport"
)]
fn table_provides_scrollbars(world: &mut BddWorld) {
    let [x, y, width, height] = wait_for_widget(world, BOM_WINDOW).bounds.expect("an area");
    let corner = [x + width - 3, y + height - 3];
    let smaller = [x + 470, y + 215];
    let resized = world.drag_between(corner, smaller, 8);
    resized.expect("make the window smaller");
    drag_horizontal_bar(world);
    let [x, top, width, height] = grid::area(world);
    let before = grid::row_tops(world);
    let turned = world.scroll_at(x + width / 2, top + height / 2, -3);
    turned.expect("turn the wheel");
    let is_moved = || (grid::row_tops(world) != before).then_some(());
    assert!(
        wait_for(SETTLE_TIME, is_moved).is_some(),
        "the rows must move with the wheel from {before:?}"
    );
}

/// The horizontal scroll bar is the last line of the table.
fn drag_horizontal_bar(world: &mut BddWorld) {
    let [x, top, width, height] = grid::area(world);
    let head = grid::wait_for_head(world, "Part Number");
    let bar = top + height - 13;
    let moved = world.drag_between([x + 40, bar], [x + width - 40, bar], 8);
    moved.expect("drag the horizontal scroll bar");
    let _ = grid::wait_for_head(world, "Description");
    let after = grid::head(world, "Part Number");
    let is_moved = after.is_none_or(|after| after[0] < head[0]);
    assert!(
        is_moved,
        "the columns must move left: {head:?}, then {after:?}"
    );
}

#[then("Help, Import, Export and Done appear below the table")]
fn footer_below_table(world: &mut BddWorld) {
    let head = grid::head(world, "Part Number");
    let head = head
        .or_else(|| grid::head(world, "Description"))
        .expect("a head")[1];
    for label in ["Help", "Import", "Export", "Done"] {
        let top = top_of(world, label);
        assert!(top > head, "{label:?} at {top}, expected below {head}");
    }
}
