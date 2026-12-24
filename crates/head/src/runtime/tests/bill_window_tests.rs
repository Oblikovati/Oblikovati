// SPDX-License-Identifier: GPL-2.0-only
//! The user enables a view, numbers its rows, and exports it (#4433).

use super::{
    assembly_panel_picks_tests::{Runtime, runtime_over_two_boxes},
    part_panel_picks_tests::frame,
};
use oblikovati_command_core::{BillChange, BillView};
use oblikovati_gui::{
    GuiBillAction, GuiBillExport, GuiBillExportOptions, GuiBillFormat, GuiBillWindow,
    GuiShellAction,
};
use std::sync::Arc;

fn window(rt: &mut Runtime) -> GuiBillWindow {
    let window = rt.build_frame_commands().bill_window;
    window.unwrap_or_else(|| panic!("no window: {}", rt.status_message()))
}

fn ask(rt: &mut Runtime, action: GuiBillAction) {
    rt.handle_shell_action(&GuiShellAction::Bill(action));
    frame(rt);
}

fn enable(rt: &mut Runtime, view: BillView, alphabetic: bool) {
    ask(rt, GuiBillAction::Show(view));
    let mut settings = window(rt).table.settings_of(view).clone();
    settings.enabled = true;
    settings.alphabetic = alphabetic;
    let change = BillChange::Settings(view, Box::new(settings));
    ask(rt, GuiBillAction::Change(change));
}

fn opened() -> Runtime {
    let mut rt = runtime_over_two_boxes();
    rt.start_command("Assembly.BOM").expect("the window");
    frame(&mut rt);
    rt
}

fn items(rt: &mut Runtime) -> Vec<String> {
    let table = window(rt).table;
    let cells = table.rows.iter().map(|row| row.cells[0].clone());
    cells.collect()
}

#[test]
fn a_view_shows_its_rows_after_it_is_enabled_and_undo_takes_them_away() {
    let _guard = super::lock_gui_runtime();
    let mut rt = opened();
    assert_eq!(
        window(&mut rt).table.rows.len(),
        1,
        "both boxes are one part"
    );
    ask(&mut rt, GuiBillAction::Show(BillView::Structured));
    assert!(window(&mut rt).table.rows.is_empty());
    enable(&mut rt, BillView::Structured, false);
    assert_eq!(items(&mut rt), ["1"]);
    rt.start_command("Edit.Undo").unwrap();
    assert!(window(&mut rt).table.rows.is_empty());
}

#[test]
fn a_frame_without_a_change_keeps_the_table() {
    let _guard = super::lock_gui_runtime();
    let mut rt = opened();
    let before = window(&mut rt).table;
    assert!(Arc::ptr_eq(&before, &window(&mut rt).table));
    enable(&mut rt, BillView::ModelData, false);
    assert!(!Arc::ptr_eq(&before, &window(&mut rt).table));
}

#[test]
fn a_number_for_letters_is_refused_with_a_notice() {
    let _guard = super::lock_gui_runtime();
    let mut rt = opened();
    enable(&mut rt, BillView::PartsOnly, false);
    enable(&mut rt, BillView::PartsOnly, true);
    let change = BillChange::Renumber {
        view: BillView::PartsOnly,
        rows: None,
        start: "1".into(),
        increment: "1".into(),
    };
    ask(&mut rt, GuiBillAction::Change(change));
    let notice = window(&mut rt).notice.expect("a notice");
    assert_eq!(notice.title, "Item Renumber Warning");
    assert!(
        notice.text.contains("cannot be evaluated"),
        "{}",
        notice.text
    );
    ask(&mut rt, GuiBillAction::DismissNotice);
    assert_eq!(window(&mut rt).notice, None);
    assert_eq!(items(&mut rt), ["1"]);
}

#[test]
fn the_table_and_its_settings_go_to_files() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).display().to_string();
    let _guard = super::lock_gui_runtime();
    let mut rt = opened();
    ask(&mut rt, GuiBillAction::SaveCustomization(path("empty.xml")));
    enable(&mut rt, BillView::PartsOnly, false);
    let export = GuiBillExport {
        view: BillView::PartsOnly,
        format: GuiBillFormat::CommaText,
        path: path("parts.csv"),
        options: GuiBillExportOptions::default(),
    };
    ask(&mut rt, GuiBillAction::Export(Box::new(export)));
    let text = std::fs::read_to_string(path("parts.csv")).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert!(lines[0].starts_with("Item,Part Number,"), "{text}");
    assert!(lines[1].starts_with("1,"), "{text}");
    ask(&mut rt, GuiBillAction::LoadCustomization(path("empty.xml")));
    assert!(
        !window(&mut rt)
            .table
            .settings_of(BillView::PartsOnly)
            .enabled
    );
    ask(
        &mut rt,
        GuiBillAction::LoadCustomization(path("absent.xml")),
    );
    let notice = window(&mut rt).notice.expect("a notice");
    assert!(notice.text.contains("absent.xml"), "{}", notice.text);
}

#[test]
fn done_closes_the_window_and_a_part_has_none() {
    let _guard = super::lock_gui_runtime();
    let mut rt = opened();
    ask(&mut rt, GuiBillAction::Close);
    assert_eq!(rt.build_frame_commands().bill_window, None);
    let front = rt.workspace().active_document_id();
    let mut documents = rt.workspace().documents().keys().copied();
    let part = documents.find(|id| Some(*id) != front).expect("a part");
    rt.workspace_mut().set_active_document(part).unwrap();
    let refused = rt.start_command("Assembly.BOM").unwrap_err();
    assert!(refused.contains("expected an open assembly"), "{refused}");
}
