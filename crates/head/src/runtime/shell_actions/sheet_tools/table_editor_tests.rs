// SPDX-License-Identifier: GPL-2.0-only
//! The editor and the browser change a table that is on the sheet, and a table goes to a file (#4399).

use super::{Format, GuiTableAction, GuiTableExport, Sheet, Table, export_contents};
use crate::runtime::shell_actions::sheet_tools::{table::tests::cuts_drawing, tests::annotations};
use crate::runtime::tests::{
    sheet_view_tests::{click_sheet, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_gui::GuiBillExportOptions;

const ON_TABLE: [f64; 2] = [210.0, 238.0];

fn texts(rt: &mut Runtime) -> Vec<String> {
    show(rt);
    let sheet = rt.active_sheet().expect("a sheet");
    sheet.texts.iter().map(|text| text.text.clone()).collect()
}

fn run(rt: &mut Runtime, action: impl FnOnce(u64, String) -> Sheet) {
    let drawing = rt.workspace.active_document_id().expect("a drawing");
    rt.run_table_action(&action(drawing.raw(), "TABLE".into()))
        .unwrap();
    show(rt);
}

#[test]
fn a_double_click_opens_the_editor_and_apply_changes_the_sheet() {
    let _lease = crate::test_context::acquire();
    let mut rt = cuts_drawing();
    click_sheet(&mut rt, ON_TABLE);
    let marks = rt.shown_sheet_tool().marks;
    let handles = marks.iter().filter(|mark| mark.name == "Table Handle");
    assert_eq!(handles.count(), 8);
    click_sheet(&mut rt, ON_TABLE);
    let shown = rt.shown_table_editor().expect("an editor");
    let mut table = Table::clone(&shown.table);
    assert_eq!(table.source_filename().as_deref(), Some("cuts.csv"));
    table.set_cell(0, 0, "Beam");
    rt.table_action(&GuiTableAction::Apply(Box::new(table.clone())));
    assert!(texts(&mut rt).contains(&"Beam".to_owned()));
    assert_eq!(*rt.shown_table_editor().expect("an editor").table, table);
    table.line_spacing = 0.0;
    rt.table_action(&GuiTableAction::Accept(Box::new(table)));
    let notice = rt.frame.sheet_notice.take().expect("a notice");
    assert!(notice.text.contains("line spacing"), "{}", notice.text);
    assert!(rt.close_table_editor() && !rt.close_table_editor());
    assert_eq!(annotations(&mut rt), 1);
}

#[test]
fn the_browser_updates_and_turns_a_table() {
    let _lease = crate::test_context::acquire();
    let mut rt = cuts_drawing();
    let select = |drawing, table| Sheet::SelectTable { drawing, table };
    let is_outdated = |rt: &Runtime| rt.shown_sheet_tool().table.expect("a table").is_outdated;
    run(&mut rt, select);
    assert!(!is_outdated(&rt));
    let newer = b"Item,Length\nRail,40\nPost,90\nBrace,60\n".to_vec();
    rt.workspace.files_mut().insert("cuts.csv", newer).unwrap();
    run(&mut rt, select);
    assert!(is_outdated(&rt));
    run(&mut rt, |drawing, table| Sheet::UpdateTable {
        drawing,
        table,
    });
    assert!(!is_outdated(&rt));
    assert!(texts(&mut rt).contains(&"Brace".to_owned()));
    let size = |rt: &Runtime| {
        let [low, high] = rt.workspace.sheet_table_bounds("TABLE").expect("bounds");
        [0, 1].map(|k| (high[k] - low[k]).round())
    };
    let [width, height] = size(&rt);
    run(&mut rt, |drawing, table| Sheet::TurnTable {
        drawing,
        table,
        clockwise: true,
    });
    assert_eq!(size(&rt), [height, width]);
}

fn export(format: Format, options: GuiBillExportOptions) -> Result<Vec<u8>, String> {
    let mut table = Table::empty("TABLE", [0.0; 2], 2, 2);
    for (index, cell) in ["Rail", "Post"].into_iter().enumerate() {
        table.set_cell(index, 0, cell);
    }
    table.rows[1].visible = false;
    export_contents(&GuiTableExport {
        table,
        format,
        path: "cuts.xls".into(),
        options,
    })
}

#[test]
fn a_file_has_the_title_the_headings_and_the_visible_rows() {
    let options = |includes_title| GuiBillExportOptions {
        includes_title,
        ..Default::default()
    };
    let comma = export(Format::CommaText, options(true)).unwrap();
    let comma = String::from_utf8(comma).unwrap();
    assert_eq!(comma, "TABLE,\r\nColumn 1,Column 2\r\nRail,\r\n");
    let mut chosen = options(false);
    chosen.left_out.insert("Column 2".into());
    let tab = export(Format::TabText, chosen.clone()).unwrap();
    assert_eq!(tab, b"Column 1\r\nRail\r\n");
    chosen.left_out.insert("Column 1".into());
    let refused = export(Format::Workbook, chosen).unwrap_err();
    assert!(refused.contains("no column"), "{refused}");
    let refused = export(Format::OldWorkbook, options(true)).unwrap_err();
    assert!(refused.contains("cuts.xls"), "{refused}");
    let plain = export(Format::Workbook, options(true)).unwrap();
    let with_macros = export(Format::MacroWorkbook, options(true)).unwrap();
    assert!(plain.starts_with(b"PK") && plain != with_macros);
}
