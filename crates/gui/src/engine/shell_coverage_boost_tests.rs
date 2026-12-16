// SPDX-License-Identifier: GPL-2.0-only
//! Targeted headless coverage for user commands, drawing tables, dimension menus, and command bar.

use super::*;
use crate::declarative::view_models::drawing::{
    GuiDrawingGeneralTableDefinition, GuiTableLengthUnit, GuiTableNumberFormat, GuiTableSortKey,
};
use crate::ribbon::RibbonTab;
use crate::ribbon_panels::RibbonPanel;
use oblikovati_api::types::DOCUMENT_PART;

#[test]
fn user_commands_panel_and_expanded_flyout_render_every_command() {
    let mut engine = GuiFrameEngine::new().unwrap();
    engine
        .ribbon
        .customization
        .seed_all_commands_for_test(RibbonTab::Model);
    engine.ribbon.select_tab(RibbonTab::Model);
    engine
        .ribbon
        .panels
        .additional
        .open_test_panel(RibbonTab::Model, RibbonPanel::UserCommands);
    let req = GuiFrameRequest {
        extent: [1920, 1080],
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(1),
            document_type: Some(DOCUMENT_PART),
            authoring: crate::GuiAuthoringContext::Part,
            ..Default::default()
        },
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    for _ in 0..2 {
        assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    }
    engine.ribbon.display.appearance = crate::ribbon_command_layout::RibbonAppearance::Compact;
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
}

#[test]
fn drawing_general_table_operations_cover_formatting_sorting_and_mutation() {
    let mut table = GuiDrawingGeneralTableDefinition::empty("BOM", [10.0, 20.0], 3, 2);
    assert_eq!(table.browser_label(), "BOM");
    assert_eq!(table.source_filename(), None);
    assert_eq!(table.csv_path(), None);
    assert!(!table.move_column_up(0));
    assert!(table.move_column_down(0));
    assert!(table.move_column_up(1));
    table.insert_row_after(0);
    assert!(table.remove_row(0));
    table.rotate_by(90);
    table.rotate_by(-90);
    table.sort_rows(&[GuiTableSortKey {
        column_index: 0,
        ascending: true,
    }]);
    table.sort_rows(&[GuiTableSortKey {
        column_index: 0,
        ascending: false,
    }]);
    if let Some(col) = table.columns.first_mut() {
        let _ = col.unit_format.format_enabled();
        let _ = col.unit_format.fractional_scale_enabled();
        col.unit_format.set_format(GuiTableNumberFormat::Decimal);
        col.unit_format.set_units(GuiTableLengthUnit::Millimeters);
        col.unit_format
            .set_format(GuiTableNumberFormat::FractionDiagonal);
        col.unit_format.set_units(GuiTableLengthUnit::Inches);
        col.unit_format
            .set_format(GuiTableNumberFormat::FractionHorizontal);
        col.unit_format
            .set_format(GuiTableNumberFormat::FractionNotStacked);
    }
    let csv = GuiDrawingGeneralTableDefinition::from_csv(
        "Parts",
        [0.0, 0.0],
        "/tmp/parts.csv",
        "Item,Qty\nBolt,4\nNut,4",
        true,
    )
    .unwrap();
    assert_eq!(csv.source_filename().as_deref(), Some("parts.csv"));
    assert_eq!(csv.csv_path(), Some("/tmp/parts.csv"));
}

#[test]
fn dimension_linear_menus_and_command_bar_interactions_render() {
    let mut engine = GuiFrameEngine::new().unwrap();
    engine.command_bar.open();
    engine.workspace.tool_visibility.command_bar = true;
    let mut req = GuiFrameRequest {
        extent: [1600, 960],
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(1),
            document_type: Some(DOCUMENT_PART),
            authoring: crate::GuiAuthoringContext::Sketch,
            sketch_at_ready: true,
            dimension_tool_active: true,
            dimension_orientation: Some("aligned".into()),
            dimension_type: Some(crate::GuiDimensionTypeMenu {
                current: "diameter".into(),
                offers_arc_length: true,
            }),
            driven_style_error: Some("Over-constrained sketch".into()),
            ..Default::default()
        },
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    for _ in 0..2 {
        assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    }
    req.events
        .push(crate::GuiInputEvent::PointerMoved([800.0, 480.0]));
    req.events.push(crate::GuiInputEvent::PointerButton {
        button: crate::GuiPointerButton::Right,
        pressed: true,
    });
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    req.events.clear();
    req.events.push(crate::GuiInputEvent::PointerButton {
        button: crate::GuiPointerButton::Right,
        pressed: false,
    });
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
}

#[test]
fn home_workspace_grid_list_side_panels_and_orientation_zooms_render() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut req = GuiFrameRequest {
        extent: [1600, 960],
        events: Vec::new(),
        commands: GuiCommandState {
            recent_documents: vec![
                crate::GuiRecentDocument {
                    path: "/tmp/Bracket.opd".into(),
                    name: "Bracket.opd".into(),
                    location: "/tmp".into(),
                    kind: crate::GuiTemplateKind::Part,
                    modified: Some(1_700_000_000),
                    modified_text: "Today".into(),
                    modified_age_days: Some(0),
                    opened: 1_700_000_100,
                    opened_text: "Today".into(),
                    size_bytes: Some(4096),
                    size_text: "4 KB".into(),
                    pinned: true,
                    design_views: vec!["Default".into()],
                },
                crate::GuiRecentDocument {
                    path: "/tmp/Asm.oad".into(),
                    name: "Asm.oad".into(),
                    location: "/tmp".into(),
                    kind: crate::GuiTemplateKind::Assembly,
                    modified: Some(1_699_000_000),
                    modified_text: "Yesterday".into(),
                    modified_age_days: Some(1),
                    opened: 1_699_000_100,
                    opened_text: "Yesterday".into(),
                    size_bytes: Some(8192),
                    size_text: "8 KB".into(),
                    pinned: false,
                    design_views: Vec::new(),
                },
            ],
            ..Default::default()
        },
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    for grid in [false, true] {
        engine.home.grid = grid;
        assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    }

    // Switch to active Part and exercise OrientationControl zooms + FileProperties.
    req.commands.document = Some(1);
    req.commands.document_type = Some(DOCUMENT_PART);
    req.commands.authoring = crate::GuiAuthoringContext::Part;
    req.commands.view_axes = Some(crate::GuiViewAxes {
        right: [1.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        toward: [0.0, 0.0, 1.0],
    });
    req.commands.feature_edges = vec![[[100, 100], [300, 100]], [[300, 100], [300, 300]]];
    req.commands.selected_edge_outlines = vec![vec![[[120, 120], [280, 120]]]];
    req.commands.model_face_chosen = true;
    engine.home.active = false;
    engine
        .document_tabs
        .menu
        .properties
        .request_file("/tmp/Bracket.opd");
    let mut zoom_actions = Vec::new();
    for zoom in [
        crate::application::viewport_orientation::ZoomAction::Zoom,
        crate::application::viewport_orientation::ZoomAction::All,
        crate::application::viewport_orientation::ZoomAction::Window,
        crate::application::viewport_orientation::ZoomAction::Selected,
    ] {
        engine.orientation.run_zoom(zoom, &req, &mut zoom_actions);
        assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    }
}
