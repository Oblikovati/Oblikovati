// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::DrawingBaseViewDefinition;
use oblikovati_api::types::{
    BASE_VIEW_FRONT, BOTTOM_RIGHT_TITLE_BLOCK, SHEET_LANDSCAPE, SHEET_PORTRAIT, SHEET_SIZE_A4,
    TOP_LEFT_TITLE_BLOCK,
};

#[test]
fn exclude_from_count_updates_numbers_and_browser_labels() {
    let mut doc = DrawingDocument::new();
    doc.edit_sheet(
        0,
        DrawingSheetEdit {
            name: "Sheet:1".into(),
            size: SHEET_SIZE_A4,
            size_preset: String::new(),
            orientation: SHEET_PORTRAIT,
            width_mm: 0.0,
            height_mm: 0.0,
            revision: String::new(),
            title_block_at: BOTTOM_RIGHT_TITLE_BLOCK,
            exclude_from_count: false,
            exclude_from_printing: false,
        },
    )
    .unwrap();
    let second = doc.add_sheet_like_active().unwrap();
    assert_eq!(second, 1);
    assert_eq!(doc.sheet_count_label(1), "Sheet 2 of 2");
    doc.set_active_sheet(0).unwrap();
    assert_eq!(doc.sheet_count_label(0), "Sheet 1 of 2");

    doc.edit_sheet(
        0,
        DrawingSheetEdit {
            name: "Sheet:1".into(),
            size: SHEET_SIZE_A4,
            size_preset: String::new(),
            orientation: SHEET_PORTRAIT,
            width_mm: 0.0,
            height_mm: 0.0,
            revision: String::new(),
            title_block_at: TOP_LEFT_TITLE_BLOCK,
            exclude_from_count: true,
            exclude_from_printing: false,
        },
    )
    .unwrap();
    assert_eq!(doc.counted_sheet_total(), 1);
    assert_eq!(doc.sheet_number(0), None);
    assert_eq!(doc.sheet_count_label(0), "Sheet of 1");
    assert_eq!(doc.sheet_browser_label(0), "Sheet");
    assert_eq!(doc.sheet_number(1), Some(1));
    assert_eq!(doc.sheet_count_label(1), "Sheet 1 of 1");
}

#[test]
fn paste_sheet_copy_preserves_active_sheet_and_counts_copy() {
    let mut doc = DrawingDocument::new();
    doc.edit_sheet(
        0,
        DrawingSheetEdit {
            name: "Sheet:1".into(),
            size: SHEET_SIZE_CUSTOM,
            size_preset: "Custom Size (mm)".into(),
            orientation: SHEET_PORTRAIT,
            width_mm: 210.0,
            height_mm: 297.0,
            revision: String::new(),
            title_block_at: TOP_LEFT_TITLE_BLOCK,
            exclude_from_count: true,
            exclude_from_printing: false,
        },
    )
    .unwrap();
    doc.add_sheet_like_active().unwrap();
    assert_eq!(doc.active_sheet(), 1);
    let source = doc.sheets()[0].clone();
    let copied_idx = doc.paste_sheet_copy(&source).unwrap();
    assert_eq!(copied_idx, 2);
    assert_eq!(doc.active_sheet(), 1);
    assert_eq!(doc.sheets()[copied_idx].name, "Copy of Sheet");
    assert!(!doc.sheets()[copied_idx].exclude_from_count);
    assert_eq!(doc.sheets()[copied_idx].orientation, SHEET_PORTRAIT);
    assert_eq!(
        doc.sheets()[copied_idx].title_block_at,
        TOP_LEFT_TITLE_BLOCK
    );
    assert_eq!(doc.sheet_count_label(copied_idx), "Sheet 2 of 2");

    assert!(doc.activate_previous_sheet());
    assert_eq!(doc.active_sheet(), 0);
    assert!(!doc.activate_previous_sheet());
    assert!(doc.activate_next_sheet());
    assert_eq!(doc.active_sheet(), 1);
    assert_eq!(doc.sheets()[0].display_size_label(), "Custom Size (mm)");
    assert_eq!(doc.sheets()[0].orientation, SHEET_PORTRAIT);
    assert_ne!(doc.sheets()[0].orientation, SHEET_LANDSCAPE);
}

#[test]
fn a_pasted_sheet_keeps_its_content_and_its_model() {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("block.opd").unwrap();
    let view = DrawingBaseViewDefinition::new("Front", BASE_VIEW_FRONT, 1.0, [100.0, 150.0]);
    doc.add_base_view_definition(0, view.unwrap()).unwrap();
    doc.add_note("N1", [20.0, 20.0], "DEBURR", [0.0, 0.0])
        .unwrap();
    let copied = doc.clone();
    let index = doc.paste_sheet_from(&copied, 0).unwrap();
    assert_eq!(doc.sheets()[index].views, copied.sheets()[0].views);
    assert_eq!(
        doc.sheets()[index].annotations,
        copied.sheets()[0].annotations
    );

    let mut empty = DrawingDocument::new();
    let index = empty.paste_sheet_from(&copied, 0).unwrap();
    assert_eq!(empty.model_reference(), "block.opd");
    assert_eq!(empty.sheets()[index].views, copied.sheets()[0].views);

    let mut other = DrawingDocument::new();
    other.set_model_reference("plate.opd").unwrap();
    let index = other.paste_sheet_from(&copied, 0).unwrap();
    let views = &other.sheets()[index].views;
    let shown = views[0].resolved_model_reference(views, "plate.opd");
    assert_eq!(shown, "block.opd");
}
