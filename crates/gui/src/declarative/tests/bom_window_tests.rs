// SPDX-License-Identifier: GPL-2.0-only
//! The Bill of Materials window with a real pointer (#4433).

use super::browser_rows_tests::Probe;
use crate::{
    GuiAuthoringContext, GuiBillAction, GuiBillFormat, GuiBillNotice, GuiBillWindow,
    GuiCommandState, GuiInputEvent, GuiPointerButton, GuiShellAction,
};
use oblikovati_command_core::{BillChange, BillRow, BillTable, BillView, BillViewSettings};
use std::sync::Arc;

const LONG: &str = "BOM-Part-Long-01";

fn table(view: BillView, enabled: bool) -> BillTable {
    let columns: Vec<String> = view.columns().iter().map(|it| (*it).to_owned()).collect();
    let row = |key: &str, item: &str, number: &str| {
        let cell = |column: &String| match column.as_str() {
            "Item" => item.to_owned(),
            "Part Number" => number.to_owned(),
            _ => String::new(),
        };
        BillRow {
            key: key.into(),
            cells: columns.iter().map(cell).collect(),
            ..Default::default()
        }
    };
    let settings = || BillViewSettings {
        enabled,
        ..Default::default()
    };
    let rows = [row("a", "1", LONG), row("b", "2", "Pin")];
    BillTable {
        view,
        settings: [BillViewSettings::default(), settings(), settings()],
        rows: rows.into_iter().filter(|_| enabled).collect(),
        columns,
        ..Default::default()
    }
}

fn open(table: BillTable) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(12),
        authoring: GuiAuthoringContext::OtherDocument,
        bill_window: Some(GuiBillWindow {
            table: Arc::new(table),
            ..Default::default()
        }),
        ..Default::default()
    })
}

fn asked(probe: &mut Probe, label: &str, button: GuiPointerButton) -> Vec<GuiBillAction> {
    let actions = probe.press(label, button).into_iter();
    let actions = actions.filter_map(|action| match action {
        GuiShellAction::Bill(action) => Some(action),
        _ => None,
    });
    actions.collect()
}

fn left(probe: &mut Probe, label: &str) -> Vec<GuiBillAction> {
    asked(probe, label, GuiPointerButton::Left)
}

fn right(probe: &mut Probe, label: &str) {
    let _ = asked(probe, label, GuiPointerButton::Right);
}

fn changed_settings(actions: &[GuiBillAction]) -> &BillViewSettings {
    match actions {
        [GuiBillAction::Change(BillChange::Settings(_, settings))] => settings,
        other => panic!("{other:?}, expected one change of the settings"),
    }
}

fn drag(probe: &mut Probe, from: [f32; 2], to: [f32; 2]) {
    let button = GuiPointerButton::Left;
    let _ = probe.frame(vec![GuiInputEvent::PointerMoved(from)]);
    let _ = probe.frame(vec![GuiInputEvent::PointerMoved(from)]);
    let pressed = |pressed| GuiInputEvent::PointerButton { button, pressed };
    let _ = probe.frame(vec![pressed(true)]);
    let _ = probe.frame(vec![GuiInputEvent::PointerMoved(to)]);
    let _ = probe.frame(vec![pressed(false)]);
}

#[test]
fn a_narrow_column_cuts_the_text_and_the_field_has_all_of_it() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::ModelData, true));
    let [x, y, _, _] = probe.find("Part Number").bounds;
    let edge = probe.find("Thumbnail").bounds[0] - 6.;
    drag(&mut probe, [edge, y + 6.], [x + 60., y + 6.]);
    let labels = probe.labels();
    let short = labels
        .iter()
        .find(|it| it.starts_with("BOM-") && it.ends_with("..."));
    let short = short
        .unwrap_or_else(|| panic!("no cut text in {labels:?}"))
        .clone();
    let _ = left(&mut probe, &short);
    assert_eq!(probe.find("Cell Value:").value.as_deref(), Some(LONG));
    right(&mut probe, "Thumbnail");
    assert_eq!(probe.find("Best Fit (all columns)").checked, Some(false));
    let _ = left(&mut probe, "Best Fit (all columns)");
    assert!(probe.labels().contains(&LONG.to_owned()));
}

#[test]
fn a_virtual_component_has_its_picture_and_no_picture_of_a_file() {
    let _lease = crate::test_context::acquire();
    let mut shown = table(BillView::ModelData, true);
    shown.rows[1].is_virtual = true;
    let mut probe = open(shown);
    let line = probe.find("Pin").bounds[1];
    for name in ["Virtual Component", "N/A"] {
        let top = probe.find(name).bounds[1];
        assert!((top - line).abs() < 8., "{name}: {top} and {line}");
    }
}

#[test]
fn a_window_that_opens_again_has_no_selected_cell() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::ModelData, true));
    let _ = left(&mut probe, "Pin");
    assert_eq!(probe.find("Cell Value:").value.as_deref(), Some("Pin"));
    let window = probe.request.commands.bill_window.take();
    let _ = probe.labels();
    probe.request.commands.bill_window = window;
    assert_eq!(probe.find("Cell Value:").value.as_deref(), Some(""));
}

#[test]
fn a_disabled_view_has_only_its_columns_and_its_menu_enables_it() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::Structured, false));
    assert!(!probe.labels().contains(&"Pin".to_owned()));
    let _ = probe.find("Part Number");
    assert!(!probe.find("Item Renumber").enabled);
    assert!(!probe.find("Export Bill of Materials").enabled);
    right(&mut probe, "Structured (Disabled)");
    assert_eq!(probe.find("Disable BOM View").checked, Some(true));
    assert!(!probe.find("View Properties").enabled);
    let actions = left(&mut probe, "Enable BOM View");
    assert!(changed_settings(&actions).enabled);
}

#[test]
fn the_tabs_ask_for_their_view() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::ModelData, true));
    let actions = left(&mut probe, "Parts Only");
    assert!(
        actions.contains(&GuiBillAction::Show(BillView::PartsOnly)),
        "{actions:?}"
    );
    let window = probe.request.commands.bill_window.as_mut().unwrap();
    window.table = Arc::new(table(BillView::Structured, true));
    assert_eq!(probe.find("Structured").checked, Some(true));
    let actions = left(&mut probe, "Structured");
    assert_eq!(actions, [], "the host shows this view already");
}

#[test]
fn a_delimiter_replaces_the_digits_when_all_levels_are_shown() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::Structured, true));
    right(&mut probe, "Structured");
    let _ = left(&mut probe, "View Properties");
    assert_eq!(probe.find("Level").value.as_deref(), Some("First Level"));
    assert_eq!(probe.find("Min. Digits").value.as_deref(), Some("1"));
    let _ = left(&mut probe, "Level");
    let _ = left(&mut probe, "All Levels");
    assert_eq!(probe.find("Delimiter").value.as_deref(), Some("."));
    assert!(!probe.labels().contains(&"Min. Digits".to_owned()));
    assert!(changed_settings(&left(&mut probe, "OK")).all_levels);
}

#[test]
fn a_renumber_takes_all_rows_or_the_selected_ones() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::PartsOnly, true));
    let _ = left(&mut probe, "Pin");
    let _ = left(&mut probe, "Item Renumber");
    assert_eq!(probe.find("Start value").value.as_deref(), Some("1"));
    let _ = left(&mut probe, "Selected Rows");
    let expected = BillChange::Renumber {
        view: BillView::PartsOnly,
        rows: Some(vec!["b".into()]),
        start: "1".into(),
        increment: "1".into(),
    };
    assert_eq!(left(&mut probe, "OK"), [GuiBillAction::Change(expected)]);
}

#[test]
fn a_refused_change_shows_its_reason() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::PartsOnly, true));
    let window = probe.request.commands.bill_window.as_mut().unwrap();
    window.notice = Some(GuiBillNotice {
        title: "Item Renumber Warning".into(),
        text: "The expression cannot be evaluated".into(),
    });
    let _ = probe.find("The expression cannot be evaluated");
    assert_eq!(left(&mut probe, "OK"), [GuiBillAction::DismissNotice]);
}

#[test]
fn a_new_property_column_gets_a_name_and_a_type() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::PartsOnly, true));
    let _ = left(&mut probe, "Add Custom Property Columns");
    let _ = left(&mut probe, "<Click to add iProperty Column>");
    assert_eq!(probe.find("Data Type").value.as_deref(), Some("Text"));
    let _ = left(&mut probe, "Property Name");
    let _ = probe.frame(vec![GuiInputEvent::Text("Coat".into())]);
    let expected = BillChange::Columns {
        custom: vec![("Coat".into(), "Text".into())],
        hidden: Vec::new(),
    };
    assert_eq!(left(&mut probe, "OK"), [GuiBillAction::Change(expected)]);
}

#[test]
fn a_sort_has_a_column_and_a_direction() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::PartsOnly, true));
    let _ = left(&mut probe, "Sort");
    assert_eq!(probe.find("Then by").value.as_deref(), Some("None"));
    assert!(!probe.find("Descending").enabled);
    let _ = left(&mut probe, "Sort by");
    let _ = left(&mut probe, "Stock Number");
    let widgets = probe.frame(Vec::new()).accessible_widgets;
    let descending = widgets.iter().find(|it| it.label == "Descending").unwrap();
    let [x, y, right, bottom] = descending.bounds;
    let at = [(x + right) / 2., (y + bottom) / 2.];
    drag(&mut probe, at, at);
    let actions = left(&mut probe, "OK");
    let sort = [("Stock Number".to_owned(), true)];
    assert_eq!(changed_settings(&actions).sort, sort);
}

#[test]
fn the_menu_of_a_column_sorts_the_rows() {
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::PartsOnly, true));
    right(&mut probe, "Part Number");
    assert_eq!(probe.find("Best Fit (all columns)").checked, Some(true));
    assert!(!probe.find("Best Fit").enabled);
    assert!(!probe.find("Clear Sort").enabled);
    let actions = left(&mut probe, "Sort Descending");
    assert_eq!(
        changed_settings(&actions).sort,
        [("Part Number".to_owned(), true)]
    );
}

#[test]
fn an_export_goes_from_the_view_to_the_file() {
    let folder = tempfile::tempdir().unwrap();
    let _lease = crate::test_context::acquire();
    let mut probe = open(table(BillView::PartsOnly, true));
    probe.request.commands.bill_window.as_mut().unwrap().folder =
        folder.path().display().to_string();
    let _ = left(&mut probe, "Export Bill of Materials");
    assert_eq!(
        probe.find("View to Export").value.as_deref(),
        Some("Parts Only")
    );
    assert!(!probe.find("Export all levels").enabled);
    let _ = left(&mut probe, "OK");
    let _ = left(&mut probe, "Options");
    assert!(probe.find("Starting cell").enabled);
    let _ = left(&mut probe, "Thumbnail");
    let _ = left(&mut probe, "OK");
    let _ = left(&mut probe, "File name");
    let _ = probe.frame(vec![GuiInputEvent::Text("parts".into())]);
    let actions = left(&mut probe, "Save");
    let [GuiBillAction::Export(export)] = &actions[..] else {
        panic!("{actions:?}, expected one export");
    };
    assert_eq!(export.format, GuiBillFormat::Workbook);
    assert_eq!(
        export.path,
        folder.path().join("parts.xlsx").display().to_string()
    );
    assert!(export.options.left_out.contains("Thumbnail"));
}
