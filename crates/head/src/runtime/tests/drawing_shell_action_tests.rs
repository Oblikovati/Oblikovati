// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for create-only drawing shell action → declarative panel routing (#4301).

use crate::runtime::drawing_canvas::drawing_panel_from_shell_action;
use oblikovati_gui::{
    DrawingPanelKind, GuiDrawingDimensionAction, GuiDrawingSheetAction, GuiShellAction,
};
use oblikovati_model::drawing::{
    DrawingDimensionDefinition, DrawingDimensionKind, DrawingGeneralTableDefinition,
    DrawingTextNoteDefinition,
};

fn sheet(action: GuiDrawingSheetAction) -> Option<DrawingPanelKind> {
    drawing_panel_from_shell_action(&GuiShellAction::DrawingSheet(action))
}

fn annotation(action: GuiDrawingDimensionAction) -> Option<DrawingPanelKind> {
    drawing_panel_from_shell_action(&GuiShellAction::DrawingDimension(action))
}

fn sample_table() -> Box<DrawingGeneralTableDefinition> {
    Box::new(DrawingGeneralTableDefinition::empty(
        "TABLE",
        [10.0, 10.0],
        2,
        2,
    ))
}

fn sample_dimension() -> Box<DrawingDimensionDefinition> {
    Box::new(DrawingDimensionDefinition::new(
        "Dim1",
        "VIEW1",
        DrawingDimensionKind::LinearHorizontal,
        [0.0, 0.0],
        [10.0, 0.0],
        [5.0, -8.0],
        10.0,
    ))
}

#[test]
fn new_sheet_opens_sheet_panel() {
    assert_eq!(
        sheet(GuiDrawingSheetAction::NewSheet { drawing: 1 }),
        Some(DrawingPanelKind::Sheet)
    );
}

#[test]
fn sheet_navigation_and_delete_keep_direct_dispatch() {
    let actions = [
        GuiDrawingSheetAction::Activate {
            drawing: 1,
            sheet_index: 0,
        },
        GuiDrawingSheetAction::PreviousSheet { drawing: 1 },
        GuiDrawingSheetAction::NextSheet { drawing: 1 },
        GuiDrawingSheetAction::DeleteSheet {
            drawing: 1,
            sheet_index: 0,
        },
    ];
    for action in actions {
        let label = format!("{action:?}");
        assert_eq!(sheet(action), None, "expected no panel for {label}");
    }
}

#[test]
fn create_dimension_opens_dimension_panel() {
    let action = GuiDrawingDimensionAction::Create {
        drawing: 1,
        dimension: sample_dimension(),
    };
    assert_eq!(annotation(action), Some(DrawingPanelKind::Dimension));
}

#[test]
fn create_general_table_opens_table_panel() {
    let action = GuiDrawingDimensionAction::CreateGeneralTable {
        drawing: 1,
        table: sample_table(),
    };
    assert_eq!(annotation(action), Some(DrawingPanelKind::Table));
}

#[test]
fn annotation_update_delete_and_text_note_keep_direct_dispatch() {
    let note = DrawingTextNoteDefinition::new("Note1", [5.0, 5.0], "HELLO");
    let actions = [
        GuiDrawingDimensionAction::Update {
            drawing: 1,
            dimension: sample_dimension(),
        },
        GuiDrawingDimensionAction::Delete {
            drawing: 1,
            name: "Dim1".into(),
        },
        GuiDrawingDimensionAction::UpdateGeneralTable {
            drawing: 1,
            table: sample_table(),
        },
        GuiDrawingDimensionAction::DeleteGeneralTable {
            drawing: 1,
            name: "TABLE".into(),
        },
        GuiDrawingDimensionAction::CreateTextNote {
            drawing: 1,
            text_note: Box::new(note),
        },
    ];
    for action in actions {
        let label = format!("{action:?}");
        assert_eq!(annotation(action), None, "expected no panel for {label}");
    }
}
