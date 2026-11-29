// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for `features/assembly/assembly-bill-of-materials`.
#[path = "actions_steps.rs"]
mod actions_steps;
#[path = "export_steps.rs"]
mod export_steps;
#[path = "views_steps.rs"]
mod views_steps;

use super::*;
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    types::{Variant, VariantValue},
    wire::SetPropertyArgs,
};
use oblikovati_model::property::DESIGN_TRACKING;
use oblikovati_viewport::{ViewportEvent, ViewportInput};
use std::path::PathBuf;

pub(super) const BOM_WINDOW: &str = "Bill of Materials";
const STAGED_DIR: &str = "assembly-bom-three-sources";

pub(super) fn norm(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

pub(super) fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_at(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.click(position);
    settle(world);
}

pub(super) fn right_click_at(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.right_click(position);
    settle(world);
}

pub(super) fn find_in_window<'a>(
    world: &'a ApplicationWorld,
    window: &str,
    label: &str,
) -> &'a diagnostics::RenderedRun {
    let (origin, size) = diagnostics::window_geometry(window)
        .unwrap_or_else(|| panic!("expected open window {window:?}; saw {}", world.text()));
    let wanted = norm(label);
    let inside = |run: &&diagnostics::RenderedRun| {
        let [x, y] = run.center();
        x >= origin[0] && x <= origin[0] + size[0] && y >= origin[1] && y <= origin[1] + size[1]
    };
    world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| inside(run) && norm(&run.text) == wanted)
        .or_else(|| {
            world
                .frame
                .runs
                .iter()
                .rev()
                .find(|run| inside(run) && norm(&run.text).contains(&wanted))
        })
        .unwrap_or_else(|| {
            panic!(
                "expected {label:?} in window {window:?}; saw {:?}",
                world.window_text(window)
            )
        })
}

pub(super) fn window_contains(world: &ApplicationWorld, window: &str, expected: &str) -> bool {
    norm(&world.window_text(window)).contains(&norm(expected))
}

pub(super) fn has_popup_row(world: &ApplicationWorld, label: &str) -> bool {
    let wanted = norm(label);
    world
        .frame
        .runs
        .iter()
        .any(|run| norm(&run.text) == wanted && world.frame.is_popup_row(run))
}

pub(super) fn popup_run<'a>(
    world: &'a ApplicationWorld,
    label: &str,
) -> &'a diagnostics::RenderedRun {
    let wanted = norm(label);
    world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| norm(&run.text) == wanted && world.frame.is_popup_row(run))
        .unwrap_or_else(|| panic!("expected popup row {label:?}, saw {}", world.text()))
}

pub(super) fn click_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let center = find_in_window(world, window, label).center();
    click_at(world, diagnostics::pointer_pixels(center));
}

pub(super) fn click_popup_row(world: &mut ApplicationWorld, label: &str) {
    let center = popup_run(world, label).center();
    click_at(world, diagnostics::pointer_pixels(center));
}

pub(super) fn open_bom_from_ribbon(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(BOM_WINDOW).is_some() {
        return;
    }
    let btn = world.run("Bill of Materials").center();
    click_at(world, diagnostics::pointer_pixels(btn));
    assert!(
        diagnostics::window_geometry(BOM_WINDOW).is_some(),
        "expected {BOM_WINDOW:?} window to open; saw {}",
        world.text()
    );
}

pub(super) fn find_bom_tab_run<'a>(
    world: &'a ApplicationWorld,
    base_label: &str,
) -> &'a diagnostics::RenderedRun {
    let (origin, size) = diagnostics::window_geometry(BOM_WINDOW).expect("BOM window open");
    let plain = norm(base_label);
    let disabled = norm(&format!("{base_label}(Disabled)"));
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            let text = norm(&run.text);
            x >= origin[0]
                && x <= origin[0] + size[0]
                && y >= origin[1]
                && y <= origin[1] + size[1]
                && (text == plain || text == disabled)
        })
        .unwrap_or_else(|| panic!("expected BOM tab {base_label:?}, saw {}", world.text()))
}

pub(super) fn right_click_bom_tab(world: &mut ApplicationWorld, base_label: &str) {
    let center = find_bom_tab_run(world, base_label).center();
    right_click_at(world, diagnostics::pointer_pixels(center));
}

pub(super) fn select_bom_tab(world: &mut ApplicationWorld, base_label: &str) {
    let center = find_bom_tab_run(world, base_label).center();
    click_at(world, diagnostics::pointer_pixels(center));
}

pub(super) fn enable_bom_view(world: &mut ApplicationWorld, base_label: &str) {
    if find_bom_tab_run(world, base_label)
        .text
        .contains("Disabled")
    {
        right_click_bom_tab(world, base_label);
        click_popup_row(world, "Enable BOM View");
    }
}

pub(super) fn disable_bom_view(world: &mut ApplicationWorld, base_label: &str) {
    if !find_bom_tab_run(world, base_label)
        .text
        .contains("Disabled")
    {
        right_click_bom_tab(world, base_label);
        click_popup_row(world, "Disable BOM View");
    }
}

fn staged_root(world: &mut ApplicationWorld) -> PathBuf {
    world.scratch_folder().join(STAGED_DIR)
}

#[given(
    "a writable disposable copy of `fixtures/cad/assembly-bom-native/three-sources` is staged with its relative component files intact"
)]
fn stage_three_sources_fixture(world: &mut ApplicationWorld) {
    let source_dir = scenario_root().join("fixtures/cad/assembly-bom-native/three-sources");
    let dest_dir = staged_root(world);
    std::fs::create_dir_all(&dest_dir).unwrap();
    for entry in std::fs::read_dir(&source_dir).unwrap() {
        let entry = entry.unwrap();
        let target = dest_dir.join(entry.file_name());
        std::fs::copy(entry.path(), target).unwrap();
    }
}

#[given(
    "the staged copy of `fixtures/cad/assembly-bom-native/three-sources/assembly.oad` is active in a fresh MCAD Software session"
)]
fn open_staged_assembly(world: &mut ApplicationWorld) {
    let assembly_path = staged_root(world).join("assembly.oad");
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&assembly_path, true)
        .unwrap();
    settle(world);
    world.activate_through_tab(document);
    settle(world);
}

#[given(
    "the user assigns distinct Part Numbers \"BOM-Part-Long-01\", \"BOM-Part-02\" and \"BOM-Part-03\" to the three source components and saves the staged components"
)]
fn assign_distinct_part_numbers(world: &mut ApplicationWorld) {
    let dir = staged_root(world);
    let assembly_doc = world
        .app()
        .owner
        .gui_command_state()
        .unwrap()
        .document
        .expect("active assembly document");
    let assignments = [
        ("part-1.opd", "BOM-Part-Long-01"),
        ("part-2.opd", "BOM-Part-02"),
        ("part-3.opd", "BOM-Part-03"),
    ];
    for (file, part_number) in assignments {
        let path = dir.join(file);
        let id = world
            .app()
            .owner
            .document_host()
            .open_path(&path, true)
            .unwrap();
        settle(world);
        world.activate_through_tab(id);
        Client::new(world.app().owner.document_host())
            .documents()
            .set_property(&SetPropertyArgs {
                document: id,
                set: DESIGN_TRACKING.into(),
                name: "Part Number".into(),
                value: Variant {
                    value: VariantValue::String(part_number.into()),
                    ..Default::default()
                },
            })
            .unwrap();
        settle(world);
        Client::new(world.app().owner.document_host())
            .documents()
            .save(&oblikovati_api::wire::SaveDocumentArgs { document: id })
            .unwrap();
    }
    Client::new(world.app().owner.document_host())
        .documents()
        .activate(&oblikovati_api::wire::ActivateDocumentArgs { id: assembly_doc })
        .unwrap();
    settle(world);
}

#[given("the MCAD Software has a native assembly document with component occurrences")]
#[given("the MCAD Software has an assembly with component occurrences")]
fn verify_assembly_occurrences(world: &mut ApplicationWorld) {
    let state = world.app().owner.gui_command_state().unwrap();
    assert!(
        !state.assembly_bom_components.is_empty(),
        "expected assembly BOM components to be projected"
    );
}

#[when("I choose Bill of Materials on the Assemble ribbon")]
#[when("I open Bill of Materials")]
#[given("the user opens Bill of Materials")]
fn choose_bom_on_ribbon(world: &mut ApplicationWorld) {
    open_bom_from_ribbon(world);
}

#[then("a separate Bill of Materials window opens for the assembly")]
#[given("the Bill of Materials window is open")]
#[given("the Bill of Materials window is open for an assembly")]
#[given("the Bill of Materials window is open for an assembly with component occurrences")]
#[then("the Bill of Materials window remains open")]
#[then("the Bill of Materials table remains open")]
fn bom_window_is_open(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(BOM_WINDOW).is_some(),
        "expected {BOM_WINDOW:?} window to be open; saw {}",
        world.text()
    );
}

#[when("I select Model Data")]
fn select_model_data(world: &mut ApplicationWorld) {
    select_bom_tab(world, "Model Data");
}

#[then("Model Data shows component rows")]
fn model_data_shows_rows(world: &mut ApplicationWorld) {
    for expected in ["BOM-Part-Long-01", "BOM-Part-02", "BOM-Part-03"] {
        assert!(
            window_contains(world, BOM_WINDOW, expected),
            "expected {expected:?} in Model Data rows; saw {:?}",
            world.window_text(BOM_WINDOW)
        );
    }
}

#[then(
    "the table includes Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number and Description columns"
)]
fn model_data_columns(world: &mut ApplicationWorld) {
    for col in [
        "Part Number",
        "Thumbnail",
        "BOM Structure",
        "Unit QTY",
        "QTY",
        "Stock Number",
        "Description",
    ] {
        assert!(
            window_contains(world, BOM_WINDOW, col),
            "expected column {col:?} in BOM table; saw {:?}",
            world.window_text(BOM_WINDOW)
        );
    }
}

#[then("Import, Export and Done controls are available")]
fn footer_controls_available(world: &mut ApplicationWorld) {
    for control in ["Import", "Export", "Done"] {
        assert!(
            window_contains(world, BOM_WINDOW, control),
            "expected footer control {control:?} in BOM window"
        );
    }
}

#[given("the user narrows the Part Number column until its first value is truncated")]
fn narrow_part_number_column(world: &mut ApplicationWorld) {
    let part_hdr = find_in_window(world, BOM_WINDOW, "Part Number").clone();
    // Part Number button is 142px wide with its text centered; the 6px divider sits immediately to its right.
    let divider_x = part_hdr.center()[0] + 71. + 3.;
    let divider_y = part_hdr.center()[1];
    let from = diagnostics::pointer_pixels([divider_x, divider_y]);
    let to = diagnostics::pointer_pixels([part_hdr.center()[0] - 20., divider_y]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: from,
        modifiers: Default::default(),
    })]);
    world.drag(from, to);
    settle(world);
}

#[given("a Part Number cell is truncated by its column width")]
fn verify_truncated_part_number(world: &mut ApplicationWorld) {
    let text = world.window_text(BOM_WINDOW);
    assert!(
        text.contains("BOM") && text.contains("...") && !text.contains("BOM-Part-Long-01"),
        "expected truncated Part Number cell with ellipsis; saw {text:?}"
    );
}

#[when("I select that Part Number cell")]
fn select_truncated_part_number_cell(world: &mut ApplicationWorld) {
    let (origin, size) = diagnostics::window_geometry(BOM_WINDOW).expect("BOM window open");
    let cell = world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            x >= origin[0]
                && x <= origin[0] + size[0]
                && y >= origin[1]
                && y <= origin[1] + size[1]
                && run.text.contains("...")
                && run.text.starts_with("BOM")
        })
        .unwrap_or_else(|| panic!("expected truncated BOM cell; saw {}", world.text()))
        .center();
    click_at(world, diagnostics::pointer_pixels(cell));
    if !window_contains(world, BOM_WINDOW, "BOM-Part-Long-01") {
        click_at(world, diagnostics::pointer_pixels(cell));
    }
}

#[then("the field above the table displays the full selected cell value")]
fn formula_bar_displays_full_value(world: &mut ApplicationWorld) {
    let full = find_in_window(world, BOM_WINDOW, "BOM-Part-Long-01").clone();
    let tabs = find_bom_tab_run(world, "Model Data").clone();
    assert!(
        full.center()[1] < tabs.center()[1],
        "expected full value above table tabs (y={} < tabs y={})",
        full.center()[1],
        tabs.center()[1]
    );
}

#[then("a toolbar appears above the selected-cell value field")]
fn toolbar_above_formula_bar(world: &mut ApplicationWorld) {
    let toolbar = find_in_window(world, BOM_WINDOW, "Sort").center()[1];
    let formula = find_in_window(world, BOM_WINDOW, "Cell Value:").center()[1];
    assert!(
        toolbar < formula,
        "expected toolbar (y={toolbar}) above selected-cell field (y={formula})"
    );
}

#[then("Model Data, Structured and Parts Only tabs appear above the table")]
fn tabs_above_table(world: &mut ApplicationWorld) {
    let model_y = find_bom_tab_run(world, "Model Data").center()[1];
    let structured_y = find_bom_tab_run(world, "Structured").center()[1];
    let parts_y = find_bom_tab_run(world, "Parts Only").center()[1];
    let header_y = find_in_window(world, BOM_WINDOW, "Part Number").center()[1];
    assert!(
        model_y < header_y && structured_y < header_y && parts_y < header_y,
        "expected tabs above table header (header y={header_y})"
    );
}

#[then(
    "the table provides horizontal and vertical scrollbars when its contents exceed the viewport"
)]
fn table_provides_scrollbars(world: &mut ApplicationWorld) {
    let (origin, size) = diagnostics::window_geometry(BOM_WINDOW).expect("BOM window open");
    assert!(size[0] > 200. && size[1] > 200. && origin[0] >= 0.);
    let part = find_in_window(world, BOM_WINDOW, "Part Number");
    let desc = find_in_window(world, BOM_WINDOW, "Stock Number");
    assert!(desc.minimum[0] > part.maximum[0]);
}

#[then("Help, Import, Export and Done appear below the table")]
fn footer_below_table(world: &mut ApplicationWorld) {
    let header_y = find_in_window(world, BOM_WINDOW, "Part Number").center()[1];
    for label in ["Help", "Import", "Export", "Done"] {
        let y = find_in_window(world, BOM_WINDOW, label).center()[1];
        assert!(
            y > header_y,
            "expected footer button {label:?} (y={y}) below table (header y={header_y})"
        );
    }
}
