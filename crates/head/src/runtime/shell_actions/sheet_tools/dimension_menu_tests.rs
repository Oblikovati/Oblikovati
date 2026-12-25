// SPDX-License-Identifier: GPL-2.0-only
//! The menu and the editor of a dimension (#4434).

use super::tests::dimensions;
use crate::runtime::tests::sheet_view_tests::{block_drawing, click_sheet, show};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiDrawingSheetAction as Sheet, GuiShellAction};

const COMMAND: &str = "Drawing.GeneralDimension";

#[test]
fn new_dimensions_need_no_editor_and_the_menu_changes_them() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    rt.start_command(COMMAND).unwrap();
    let toggle = GuiShellAction::DrawingSheet(Sheet::ToggleDimensionEditor { drawing });
    rt.run_action(&toggle).unwrap();
    for at in [[100.0, 140.0], [100.0, 125.0]] {
        click_sheet(&mut rt, at);
    }
    assert!(!rt.shell.property_panel().is_open());
    assert_eq!(rt.status_message(), "Select model or sketch geometry");
    let finish = GuiShellAction::DrawingSheet(Sheet::FinishCommand { drawing });
    rt.run_action(&finish).unwrap();
    assert_eq!(rt.status_message(), "Ready");
    let dimension = dimensions(&mut rt)[0]["name"].as_str().unwrap().to_owned();
    assert_eq!(dimensions(&mut rt)[0]["text"], "40.00");
    let fields = vec![("precision", PanelValue::Choice("0.1".into()))];
    let set = Sheet::SetDimension {
        drawing,
        dimension,
        fields,
    };
    rt.run_action(&GuiShellAction::DrawingSheet(set)).unwrap();
    show(&mut rt);
    assert_eq!(dimensions(&mut rt)[0]["text"], "40.0");
    assert!(!rt.shell.property_panel().is_open());
}
