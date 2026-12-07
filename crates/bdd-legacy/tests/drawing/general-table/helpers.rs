// SPDX-License-Identifier: GPL-2.0-only
//! Live-window helpers for `features/drawing/general-table/general-table.feature`.
use super::super::drawing_base_view::helpers::*;
use super::super::drawing_ordinate_dimension::helpers as ord;
use super::super::*;
use oblikovati_model::drawing::DrawingGeneralTableDefinition;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use std::cell::RefCell;
use std::path::PathBuf;

pub(super) const TABLE_CREATE_WIN: &str = "Table###drawing-general-table-create";
pub(super) const TABLE_SOURCE_WIN: &str = "Open###drawing-general-table-source";
pub(super) const TABLE_WARN_WIN: &str = "Table Warning###drawing-general-table-warning";
pub(super) const TABLE_EDITOR_WIN: &str = "Table Editor###drawing-general-table-editor";
pub(super) const TABLE_LAYOUT_WIN: &str = "Table Layout###drawing-general-table-layout";
pub(super) const COLUMN_CHOOSER_WIN: &str = "Column Chooser###drawing-general-table-columns";
pub(super) const FORMAT_COLUMN_WIN: &str = "Format Column###drawing-general-table-format-col";
pub(super) const SORT_TABLE_WIN: &str = "Sort Table###drawing-general-table-sort";
pub(super) const EXPORT_TABLE_WIN: &str = "Export Table###drawing-general-table-export";
pub(super) const EXPORT_OPTIONS_WIN: &str = "Export Options###drawing-general-table-export-opts";

thread_local! {
    static STAGED_CSV: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

pub(super) fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

pub(super) fn run_in_win(win: &str, label: &str) -> diagnostics::RenderedRun {
    let (pos, size) = window_geometry(win).unwrap_or_else(|| panic!("window {win} not open"));
    let want = compact(label);
    let frame = diagnostics::rendered_frame();
    frame
        .runs
        .iter()
        .rfind(|r| {
            compact(&r.text) == want
                && r.center()[0] >= pos[0]
                && r.center()[0] <= pos[0] + size[0]
                && r.center()[1] >= pos[1]
                && r.center()[1] <= pos[1] + size[1]
        })
        .cloned()
        .unwrap_or_else(|| {
            panic!(
                "label {label:?} not found in {win}; runs={:?}",
                frame
                    .runs
                    .iter()
                    .filter(|r| {
                        r.center()[0] >= pos[0]
                            && r.center()[0] <= pos[0] + size[0]
                            && r.center()[1] >= pos[1]
                            && r.center()[1] <= pos[1] + size[1]
                    })
                    .map(|r| &r.text)
                    .collect::<Vec<_>>()
            )
        })
}

pub(super) fn click_in_win(world: &mut ApplicationWorld, win: &str, label: &str) {
    let run = run_in_win(win, label);
    click_wayland(world, pointer_pixels(run.center()));
    pump2(world);
}

pub(super) fn set_staged_csv(path: PathBuf) {
    STAGED_CSV.with(|slot| *slot.borrow_mut() = Some(path));
}

pub(super) fn staged_csv() -> PathBuf {
    STAGED_CSV.with(|slot| {
        slot.borrow()
            .clone()
            .expect("expected a staged writable CSV fixture")
    })
}

pub(super) fn stage_writable_csv(world: &mut ApplicationWorld, fixture_rel: &str) -> PathBuf {
    let copied = copy_fixture(world, fixture_rel);
    set_staged_csv(copied.clone());
    copied
}

pub(super) fn pump2(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn switch_to_annotate_tab(world: &mut ApplicationWorld) {
    if !world.shows("General Table") {
        click_text_wayland(world, "Annotate");
        pump2(world);
    }
    world.expect_text("General Table");
}

pub(super) fn open_general_table_dialog(world: &mut ApplicationWorld) {
    switch_to_annotate_tab(world);
    click_text_wayland(world, "General Table");
    pump2(world);
    assert!(
        window_geometry(TABLE_CREATE_WIN).is_some(),
        "expected Table creation dialog to open"
    );
}

pub(super) fn active_tables(world: &mut ApplicationWorld) -> Vec<DrawingGeneralTableDefinition> {
    let (_, doc) = active_drawing(world);
    doc.general_tables_on_sheet(doc.active_sheet())
        .into_iter()
        .cloned()
        .collect()
}

pub(super) fn place_empty_table(world: &mut ApplicationWorld, origin_mm: [f64; 2]) {
    open_general_table_dialog(world);
    click_in_win(world, TABLE_CREATE_WIN, "OK");
    ord::click_sheet_mm(world, origin_mm);
    pump2(world);
}

pub(super) fn double_click_table_title(world: &mut ApplicationWorld, table_index: usize) {
    let tables = active_tables(world);
    let table = &tables[table_index];
    let layout = table.layout();
    let target_mm = layout.title_center_mm.unwrap_or_else(|| {
        [
            0.5 * (layout.bounds_mm[0][0] + layout.bounds_mm[1][0]),
            0.5 * (layout.bounds_mm[0][1] + layout.bounds_mm[1][1]),
        ]
    });
    let px = sheet_mm_to_pixels(world, target_mm);
    double_click_wayland(world, px);
    pump2(world);
}

pub(super) fn open_table_editor(world: &mut ApplicationWorld) {
    double_click_table_title(world, 0);
    assert!(
        window_geometry(TABLE_EDITOR_WIN).is_some(),
        "expected Table editor to open"
    );
}

pub(super) fn right_click_pixels(world: &mut ApplicationWorld, pos: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: pos,
        modifiers,
    })]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position: pos,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position: pos,
            modifiers,
        }),
    ]);
    pump2(world);
}

pub(super) fn right_click_in_win(world: &mut ApplicationWorld, win: &str, label: &str) {
    let run = run_in_win(win, label);
    right_click_pixels(world, pointer_pixels(run.center()));
}

pub(super) fn right_click_row_selector(world: &mut ApplicationWorld, one_based_row: usize) {
    let label = one_based_row.to_string();
    let (pos, size) = window_geometry(TABLE_EDITOR_WIN).expect("Table editor open");
    let frame = diagnostics::rendered_frame();
    let run = frame
        .runs
        .iter()
        .find(|r| {
            r.text == label
                && r.center()[0] >= pos[0]
                && r.center()[0] <= pos[0] + 68.0
                && r.center()[1] >= pos[1] + 50.0
                && r.center()[1] <= pos[1] + size[1]
        })
        .unwrap_or_else(|| {
            panic!(
                "row selector {label:?} not found in editor; runs: {:?}",
                frame.runs.iter().map(|r| &r.text).collect::<Vec<_>>()
            )
        });
    right_click_pixels(world, pointer_pixels(run.center()));
}

pub(super) fn click_combo_for_label(world: &mut ApplicationWorld, win: &str, label: &str) {
    let run = run_in_win(win, label);
    let target = pointer_pixels([run.minimum[0] - 40.0, run.center()[1]]);
    click_wayland(world, target);
    pump2(world);
}

pub(super) fn select_csv_in_browser(world: &mut ApplicationWorld, path: &std::path::Path) {
    let (pos, size) = window_geometry(TABLE_SOURCE_WIN).expect("Open file browser open");
    let label_run = run_in_win(TABLE_SOURCE_WIN, "File name:");
    let input_pt = pointer_pixels([
        (label_run.maximum[0] + 80.0).min(pos[0] + size[0] - 40.0),
        label_run.center()[1],
    ]);
    click_wayland(world, input_pt);
    world.pump(Vec::new());
    type_text(world, &path.to_string_lossy());
    pump2(world);
    click_in_win(world, TABLE_SOURCE_WIN, "Open");
}

pub(super) fn place_csv_table(
    world: &mut ApplicationWorld,
    path: &std::path::Path,
    use_first_row: bool,
    origin_mm: [f64; 2],
) {
    open_general_table_dialog(world);
    click_in_win(world, TABLE_CREATE_WIN, "Browse...");
    select_csv_in_browser(world, path);
    if !use_first_row {
        click_in_win(world, TABLE_CREATE_WIN, "Use First Row for Column Headers");
    }
    click_in_win(world, TABLE_CREATE_WIN, "OK");
    ord::click_sheet_mm(world, origin_mm);
    pump2(world);
}

pub(super) fn right_click_browser_table(world: &mut ApplicationWorld, table_index: usize) {
    let tables = active_tables(world);
    let want = compact(&tables[table_index].browser_label());
    let (pos, size) = window_geometry("Model").expect("Model browser open");
    let frame = diagnostics::rendered_frame();
    let run = frame
        .runs
        .iter()
        .find(|r| {
            compact(&r.text).contains(&want)
                && r.center()[0] >= pos[0]
                && r.center()[0] <= pos[0] + size[0]
                && r.center()[1] >= pos[1]
                && r.center()[1] <= pos[1] + size[1]
        })
        .unwrap_or_else(|| {
            panic!(
                "browser table {want:?} not found; browser text={:?}",
                world.window_text("Model")
            )
        });
    right_click_pixels(world, pointer_pixels(run.center()));
}
