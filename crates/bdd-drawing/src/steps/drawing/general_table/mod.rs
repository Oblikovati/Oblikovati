// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/general-table/general-table.feature`.

mod csv_and_browser_steps;
mod csv_update_and_rotate_steps;
mod format_export_sort_steps;
mod layout_and_row_steps;
mod sort_steps;
mod steps;
mod table_checks;

use crate::{
    steps::drawing::{
        canvas_coords::{retry_with_state, visible_widget_summary},
        helpers::{
            click_widget_live, ensure_drawing_document, list_annotations, open_ribbon_tab,
            refresh_drawing_state, wait_for_widget,
        },
        helpers::{right_click_until_widget, sheet_mm_to_screen},
        state_polling::{poll_state, poll_state_until},
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

pub(super) const TABLE_CREATE_DIALOG: &str = "Table";
pub(super) const TABLE_EDITOR_DIALOG: &str = "Table Editor";
pub(super) const TABLE_LAYOUT_DIALOG: &str = "Table Layout";
pub(super) const COLUMN_CHOOSER_DIALOG: &str = "Column Chooser";
pub(super) const FORMAT_COLUMN_DIALOG: &str = "Format Column";
pub(super) const EXPORT_TABLE_DIALOG: &str = "Export Table";
pub(super) const EXPORT_OPTIONS_DIALOG: &str = "Export Options";
pub(super) const SORT_TABLE_DIALOG: &str = "Sort Table";
pub(super) const TABLE_ANCHOR_MM: [f64; 2] = [80.0, 220.0];
pub(super) const TABLE_HIT_MM: [f64; 2] = [110.0, 210.0];
const TABLE_PLACE_PROMPT: &str = "Click a location on the sheet to place table";
const TABLE_PLACE_SETTLE: Duration = Duration::from_secs(3);

pub(super) fn click_dialog_button(world: &mut BddWorld, name: &str) {
    crate::steps::drawing::helpers::click_dialog_button_live(world, name);
}

pub(super) fn editor_grid_origin(world: &BddWorld) -> [i16; 2] {
    let btn = wait_for_widget(world, "Table Layout");
    let b = btn.bounds.expect("Table Layout button bounds");
    [b[0], b[1] + b[3] + 28]
}

pub(super) fn right_click_editor_col_header(world: &mut BddWorld, col_idx: usize) {
    let [left, hdr_y] = editor_grid_origin(world);
    let pos = [left + 52 + (col_idx as i16) * 128 + 50, hdr_y];
    right_click_until_widget(world, pos, "Format Column");
}

pub(super) fn right_click_editor_row_selector(world: &mut BddWorld, row_1based: usize) {
    let [left, hdr_y] = editor_grid_origin(world);
    let base_y = hdr_y + (row_1based as i16) * 26;
    for dy in [0i16, 4, -4, 8] {
        let pos = [left + 28, base_y + dy];
        world.right_click_at(pos).expect("right-click row selector");
        if wait_for(Duration::from_millis(160), || {
            world.find_widget("Remove Row").ok()
        })
        .is_some()
        {
            return;
        }
    }
    right_click_until_widget(world, [left + 28, base_y], "Remove Row");
}

fn button_after_dialog(
    nodes: &[crate::a11y::A11yNode],
    dialog: &str,
    button: &str,
) -> Option<[i16; 2]> {
    nodes
        .iter()
        .skip_while(|n| n.name != dialog)
        .find(|n| n.role == "button" && n.name == button)
        .and_then(|n| n.center())
}

/// Scroll `dialog` down when `button` sits on its bottom edge and return the button's new
/// centre (or the old one when the re-query loses it).
fn scroll_button_into_view(
    world: &mut BddWorld,
    [dialog, button]: [&str; 2],
    dlg_b: [i16; 4],
    pos: [i16; 2],
) -> [i16; 2] {
    if pos[1] < dlg_b[1] + dlg_b[3] - 6 {
        return pos;
    }
    world
        .scroll_at(dlg_b[0] + 20, dlg_b[1] + dlg_b[3] - 40, -6)
        .expect("scroll dialog down");
    wait_for(Duration::from_millis(200), || {
        let nodes = world.query_widgets().unwrap_or_default();
        button_after_dialog(&nodes, dialog, button).filter(|p| *p != pos)
    })
    .unwrap_or(pos)
}

pub(super) fn click_button_in_dialog(world: &mut BddWorld, dialog: &str, button: &str) {
    for _ in 0..4 {
        let nodes = world.query_widgets().unwrap_or_default();
        let Some(dlg_b) = nodes
            .iter()
            .find(|n| n.name == dialog)
            .and_then(|n| n.bounds)
        else {
            return;
        };
        let Some(pos) = button_after_dialog(&nodes, dialog, button) else {
            return;
        };
        let pos = scroll_button_into_view(world, [dialog, button], dlg_b, pos);
        world.click_at(pos).expect("click button in dialog");
        let dismissed = wait_for(Duration::from_millis(200), || {
            let nodes = world.query_widgets().unwrap_or_default();
            let gone = !nodes.iter().any(|n| n.name == dialog && n.bounds.is_some())
                || button_after_dialog(&nodes, dialog, button).is_none();
            gone.then_some(())
        });
        if dismissed.is_some() {
            return;
        }
    }
}

pub(super) fn right_click_browser_table_entry(world: &mut BddWorld) {
    let sheet = wait_for_widget(world, "Sheet:1");
    let b = sheet.bounds.expect("Sheet:1 browser bounds");
    for dy in (18..=162).step_by(18) {
        let pos = [b[0] + 60, b[1] + b[3] / 2 + dy];
        world.right_click_at(pos).expect("right-click browser row");
        let found = wait_for(Duration::from_millis(160), || {
            world
                .query_widgets()
                .unwrap_or_default()
                .iter()
                .any(|n| n.role == "list item" && n.name == "Rotate")
                .then_some(())
        });
        if found.is_some() {
            return;
        }
    }
    panic!("general table browser context menu did not appear below Sheet:1");
}

/// Confirm the Table creation dialog, retrying `OK` until placement is armed (#4301).
pub(super) fn accept_table_create_dialog(world: &mut BddWorld) {
    let wait = Duration::from_millis(1500);
    let is_armed = |w: &BddWorld| w.find_widget(TABLE_PLACE_PROMPT).is_ok();
    if is_armed(world) {
        return;
    }
    let armed = retry_with_state(
        world,
        4,
        |w| click_dialog_button(w, "OK"),
        |w| poll_state_until(w, wait, is_armed, |ok| *ok),
    );
    assert!(
        armed,
        "confirming {TABLE_CREATE_DIALOG:?} never surfaced {TABLE_PLACE_PROMPT:?}; visible widgets: {:?}",
        visible_widget_summary(world)
    );
}

pub(super) fn place_empty_4x10_table(world: &mut BddWorld) {
    start_general_table_ribbon(world);
    let _ = wait_for_widget(world, TABLE_CREATE_DIALOG);
    accept_table_create_dialog(world);
    click_sheet_mm_for_table(world, TABLE_ANCHOR_MM);
}

pub(super) fn table_count(world: &BddWorld) -> usize {
    list_annotations(world).len()
}

/// Poll the committed table count until `accept` holds (bounded); return the last count.
pub(super) fn settled_table_count(world: &BddWorld, accept: impl Fn(usize) -> bool) -> usize {
    poll_state(world, table_count, |n| accept(*n))
}

pub(super) fn start_general_table_ribbon(world: &mut BddWorld) {
    ensure_drawing_document(world);
    open_ribbon_tab(world, "Annotate");
    let _ = click_widget_live(world, "General Table");
}

/// Click `mm` on the sheet once the table tool asks for a location, retrying only while the
/// placement prompt is still shown, and fail unless the committed table count grows.
///
/// Hosted macOS arm64 sometimes delivered the click before the creation dialog closed and the
/// tool armed placement; the old helper then returned silently with no table (#4301).
pub(super) fn click_sheet_mm_for_table(world: &mut BddWorld, mm: [f64; 2]) {
    let before = table_count(world);
    let pos = sheet_mm_to_screen(world, mm);
    for _ in 0..4 {
        let _ = wait_for_widget(world, TABLE_PLACE_PROMPT);
        world
            .click_at(pos)
            .expect("click sheet location to place table");
        let placed = poll_state_until(world, TABLE_PLACE_SETTLE, table_count, |n| *n > before);
        if placed > before {
            refresh_drawing_state(world);
            return;
        }
    }
    panic!("placing a table at {mm:?} mm never raised the table count above {before}");
}

pub(super) fn open_table_editor_live(world: &mut BddWorld) {
    if table_count(world) == 0 {
        place_empty_4x10_table(world);
    }
    let pos = sheet_mm_to_screen(world, TABLE_HIT_MM);
    for _ in 0..4 {
        world
            .double_click_at(pos)
            .expect("double-click table on live sheet");
        if wait_for(Duration::from_millis(600), || {
            world.find_widget(TABLE_EDITOR_DIALOG).ok()
        })
        .is_some()
        {
            return;
        }
    }
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
}

pub(super) fn assert_widget_enabled(world: &BddWorld, query: &str, expected: bool) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, query, expected);
}

pub(super) fn staged_csv_path(world: &BddWorld) -> String {
    world
        .drawing
        .model_reference
        .clone()
        .expect("expected staged CSV path in world.drawing.model_reference")
}

pub(super) fn append_csv_line(world: &BddWorld, line: &str) {
    let path = staged_csv_path(world);
    let mut content = std::fs::read_to_string(&path).expect("read staged CSV");
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(line);
    content.push('\n');
    std::fs::write(&path, content).expect("write updated CSV");
}
