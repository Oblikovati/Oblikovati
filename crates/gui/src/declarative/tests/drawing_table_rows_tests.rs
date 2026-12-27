// SPDX-License-Identifier: GPL-2.0-only
//! The row of a general table in the browser marks its table, and its menu changes it (#4399).

use super::browser_rows_tests::{Probe, assembly};
use crate::declarative::view_models::drawing::{
    GuiDrawingAnnotationDefinition as Annotation, GuiDrawingDocument,
    GuiDrawingGeneralTableDefinition as Table, GuiTableDataSource,
};
use crate::{GuiDrawingSheetAction as Sheet, *};
use GuiPointerButton::{Left, Right};
use oblikovati_api::types::DOCUMENT_DRAWING;

const ROW: &str = "TABLE (cuts.csv)";

/// A drawing with one table from the file "cuts.csv".
fn drawing() -> Probe {
    let mut commands = assembly().request.commands;
    let mut table = Table::empty("TABLE", [80., 220.], 2, 1);
    table.source = GuiTableDataSource::Csv {
        path: "/data/cuts.csv".into(),
        use_first_row_as_headers: true,
        first_row_is_data: false,
        last_snapshot: Vec::new(),
    };
    let mut drawing = GuiDrawingDocument::new();
    drawing.sheets[0].annotations = vec![Annotation::GeneralTable(Box::new(table))];
    let document = commands.document.expect("a document");
    commands.document_type = Some(DOCUMENT_DRAWING);
    commands.authoring = GuiAuthoringContext::OtherDocument;
    commands.drawing_documents.insert(document, drawing);
    commands.browser.as_mut().expect("a browser").kind = GuiBrowserKind::Drawing;
    Probe::new(commands)
}

fn tables(actions: Vec<GuiShellAction>) -> Vec<Sheet> {
    let sheet = |action| match action {
        GuiShellAction::DrawingSheet(action) => Some(action),
        _ => None,
    };
    actions.into_iter().filter_map(sheet).collect()
}

#[test]
fn a_click_on_the_row_selects_the_table_and_the_menu_opens_the_editor() {
    let _lease = crate::test_context::acquire();
    let mut probe = drawing();
    let drawing = probe.request.commands.document.unwrap();
    let table = String::from("TABLE");
    assert_eq!(probe.find(ROW).checked, Some(false));
    let selected = Sheet::SelectTable {
        drawing,
        table: table.clone(),
    };
    assert_eq!(
        tables(probe.press(ROW, Left)),
        std::slice::from_ref(&selected)
    );
    assert_eq!(tables(probe.press(ROW, Right)), [selected]);
    assert!(!probe.find("Update").enabled, "its file is the same");
    let edited = Sheet::EditTable { drawing, table };
    assert_eq!(tables(probe.press("Edit", Left)), [edited]);
}

#[test]
fn a_changed_file_enables_update() {
    let _lease = crate::test_context::acquire();
    let mut probe = drawing();
    let drawing = probe.request.commands.document.unwrap();
    let table = String::from("TABLE");
    probe.request.commands.sheet_tool.table = Some(GuiSelectedTable {
        name: table.clone(),
        is_outdated: true,
    });
    assert_eq!(probe.find(ROW).checked, Some(true));
    probe.press(ROW, Right);
    let updated = Sheet::UpdateTable { drawing, table };
    assert_eq!(tables(probe.press("Update", Left)), [updated]);
}

#[test]
fn the_sub_menus_turn_the_table_and_offer_no_split() {
    let _lease = crate::test_context::acquire();
    let mut probe = drawing();
    let drawing = probe.request.commands.document.unwrap();
    probe.press(ROW, Right);
    probe.press("Table", Left);
    for label in ["Split Table", "Un-split Table"] {
        assert!(!probe.find(label).enabled, "{label}");
    }
    probe.press("Rotate", Left);
    let turned = Sheet::TurnTable {
        drawing,
        table: "TABLE".into(),
        clockwise: false,
    };
    assert_eq!(tables(probe.press("Rotate 90 CCW", Left)), [turned]);
}
