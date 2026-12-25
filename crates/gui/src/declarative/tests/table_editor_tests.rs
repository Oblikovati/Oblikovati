// SPDX-License-Identifier: GPL-2.0-only
//! The Table Editor changes a copy, and it tells the host only at Apply, OK, and Export (#4399).

use super::browser_rows_tests::{Probe, assembly};
use crate::declarative::view_models::drawing::{
    GuiDrawingGeneralTableDefinition as Table, GuiTableHeadingPlacement, GuiTableNumberFormat,
};
use crate::*;
use GuiPointerButton::{Left, Right};

fn editor() -> Probe {
    let mut probe = assembly();
    probe.request.commands.table_editor = Some(GuiTableEditor {
        table: Table::empty("TABLE", [80., 220.], 4, 10).into(),
        folder: "/".into(),
    });
    for _ in 0..3 {
        probe.frame(Vec::new());
    }
    probe
}

/// The table that the editor gives to the host.
fn applied(probe: &mut Probe) -> Table {
    let actions = probe.press("Apply", Left);
    let applied = actions.into_iter().find_map(|action| match action {
        GuiShellAction::Table(GuiTableAction::Apply(table)) => Some(*table),
        _ => None,
    });
    applied.expect("Apply gives the table")
}

#[test]
fn apply_waits_for_a_change_and_the_host_gets_the_changed_table() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    assert!(!probe.find("Apply").enabled);
    probe.press("Row 1", Right);
    assert_eq!(probe.find("Visible").checked, Some(true));
    assert!(!probe.find("Static Value").enabled && !probe.find("Merge Cells").enabled);
    probe.press("Insert Row", Left);
    let table = applied(&mut probe);
    assert_eq!(table.rows.len(), 11);
    probe.request.commands.table_editor.as_mut().unwrap().table = table.into();
    assert!(!probe.find("Apply").enabled);
    let closed = GuiShellAction::Table(GuiTableAction::Close);
    assert!(probe.press("OK", Left).contains(&closed));
}

#[test]
fn the_name_of_a_selector_tells_the_state_of_its_row() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    probe.choose("Row 2", "Visible");
    probe.choose("Row 5", "Wrap Table at Row");
    probe.find("Row 2, hidden");
    probe.press("Row 5, table wraps here", Right);
    assert_eq!(probe.find("Wrap Table at Row").checked, Some(true));
}

#[test]
fn the_grid_starts_at_a_fixed_place_below_the_toolbar() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    let [left, _, _, bottom] = probe.find("Table Layout").bounds;
    let head = probe.find("Column 2").bounds;
    let row = probe.find("Row 3").bounds;
    let middle = |bounds: [f32; 4]| (bounds[1] + bounds[3]) / 2.;
    assert!(
        (middle(head) - bottom - 28.).abs() < 3.,
        "{head:?} {bottom}"
    );
    assert!((middle(row) - middle(head) - 78.).abs() < 3., "{row:?}");
    assert!((head[0] - left - 180.).abs() < 4., "{head:?} {left}");
}

#[test]
fn the_layout_dialog_moves_the_headings_and_hides_the_title() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    probe.press("Table Layout", Left);
    probe.press("Heading", Left);
    probe.press("Bottom", Left);
    probe.press("Title", Left);
    assert!(!probe.find("Title Text").enabled);
    probe.press("OK", Left);
    let table = applied(&mut probe);
    assert_eq!(table.heading_placement, GuiTableHeadingPlacement::Bottom);
    assert!(!table.show_title && table.title == "TABLE");
}

#[test]
fn the_column_chooser_changes_the_order_and_cancel_does_not() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    for end in ["Cancel", "OK"] {
        assert!(!probe.find("Apply").enabled);
        probe.press("Column Chooser", Left);
        probe.press("Column 4", Left);
        probe.press("Move Up", Left);
        probe.press(end, Left);
    }
    let order: Vec<_> = applied(&mut probe).column_labels();
    assert_eq!(order, ["Column 1", "Column 2", "Column 4", "Column 3"]);
}

#[test]
fn a_column_gets_a_format_with_units_and_fractions() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    probe.choose("Column 1", "Format Column");
    assert!(!probe.find("Unit Type").enabled);
    probe.press("Apply Units Formatting", Left);
    assert!(!probe.find("Fractional Text Scale").enabled);
    probe.press("Format", Left);
    probe.press("Fraction Horizontal", Left);
    assert!(probe.find("Fractional Text Scale").enabled);
    probe.press("OK", Left);
    let column = applied(&mut probe).columns.remove(0);
    assert!(!column.use_default_formatting);
    let format = column.unit_format;
    assert_eq!(format.format, GuiTableNumberFormat::FractionHorizontal);
}

#[test]
fn a_second_sort_key_waits_for_the_first() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    probe.press("Sort", Left);
    assert!(!probe.find("Then by").enabled);
    probe.press("Sort by", Left);
    probe.press("Column 1", Left);
    probe.frame(Vec::new());
    let widgets = probe.frame(Vec::new()).accessible_widgets;
    let keys = widgets.iter().filter(|it| it.label == "Then by");
    assert_eq!(keys.map(|it| it.enabled).collect::<Vec<_>>(), [true, false]);
}

#[test]
fn only_a_workbook_has_a_table_name_and_the_options_have_all_columns() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    probe.press("Export", Left);
    assert!(probe.find("Table Name").enabled);
    probe.press("Files of type", Left);
    probe.press("CSV (Comma delimited) (*.csv)", Left);
    assert!(!probe.find("Table Name").enabled);
    probe.press("Options...", Left);
    assert_eq!(probe.find("Column 4").checked, Some(true));
    assert!(probe.find("Include title").enabled);
    assert!(!probe.find("Autofit column width").enabled);
}

/// The window that the host took back held the mouse, and no click came to the sheet.
#[test]
fn a_window_that_the_host_takes_back_lets_go_of_the_mouse() {
    let _lease = crate::test_context::acquire();
    let mut probe = editor();
    probe.request.commands.table_source_folder = Some("/".into());
    probe.frame(Vec::new());
    probe.find("File name");
    probe.request.commands.table_source_folder = None;
    probe.frame(Vec::new());
    probe.press("Sort", Left);
    probe.find("Sort by");
    let editor = probe.request.commands.table_editor.take();
    probe.frame(Vec::new());
    probe.request.commands.table_editor = editor;
    probe.frame(Vec::new());
    probe.frame(Vec::new());
    probe.press("Column Chooser", Left);
    probe.find("Move Up");
}

#[test]
fn a_cancelled_source_window_answers_without_a_file() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    probe.request.commands.table_source_folder = Some("/".into());
    probe.frame(Vec::new());
    let answer = GuiShellAction::Table(GuiTableAction::Source(None));
    assert!(probe.press("Cancel", Left).contains(&answer));
}
