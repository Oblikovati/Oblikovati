// SPDX-License-Identifier: GPL-2.0-only
//! Headless rendering coverage for model browser, file dialogs, home, and drawing browser trees.

use super::*;
use crate::declarative::view_models::drawing::{
    GuiDrawingBaseViewDefinition, GuiDrawingDocument, GuiDrawingSheetRecipe,
};
use oblikovati_api::types::{
    DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DRAWING_VIEW_DETAIL,
    DRAWING_VIEW_PROJECTED, DRAWING_VIEW_SECTION,
};
use oblikovati_foundation::DatumFeatureId;

fn part_browser() -> crate::GuiModelBrowser {
    crate::GuiModelBrowser {
        name: "Bracket.opd".into(),
        kind: crate::GuiBrowserKind::Part,
        has_origin: true,
        bodies: vec![crate::GuiBrowserBody {
            name: "Solid1".into(),
            feature: DatumFeatureId(1),
            key: "body-1".into(),
            index: 0,
            visible: true,
            faces: 6,
            appearance: "Steel".into(),
            physical: None,
        }],
        ..Default::default()
    }
}

#[test]
fn model_browser_renders_part_assembly_and_drawing_trees_with_dialogs() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut req = GuiFrameRequest {
        extent: [1600, 960],
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(1),
            document_type: Some(DOCUMENT_PART),
            authoring: crate::GuiAuthoringContext::Part,
            browser: Some(part_browser()),
            origin_center: Some([150, 150]),
            ..Default::default()
        },
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    engine.workspace.view.show_extended_names = true;
    engine.workspace.view.find.request();
    for _ in 0..2 {
        assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    }
    let widgets = engine.frame(&req).unwrap().accessible_widgets;
    let mut folders = widgets.iter().filter(|it| it.label == "Solid Bodies (1)");
    let folder = folders.next().expect("the folder of the solids");
    assert_eq!(folder.role, crate::GuiAccessibleRole::TreeItem);

    req.commands.document_type = Some(DOCUMENT_ASSEMBLY);
    req.commands.authoring = crate::GuiAuthoringContext::OtherDocument;
    if let Some(browser) = req.commands.browser.as_mut() {
        browser.kind = crate::GuiBrowserKind::Assembly;
        browser.assembly_relationships = vec![crate::GuiBrowserRelationship {
            id: crate::GuiRelationshipId::Constraint(1),
            name: "Mate:1".into(),
            value: "5.000 mm".into(),
            suppressed: false,
            shown: true,
            moves: true,
            drives: true,
            healthy: true,
            other_half: None,
            guards: None,
            lock_rotation: None,
        }];
    }
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());

    let mut drw = GuiDrawingDocument::new();
    drw.set_model_reference("Bracket.opd").unwrap();
    let base = GuiDrawingBaseViewDefinition::new("VIEW1", 1.0, [100.0, 100.0]).unwrap();
    drw.add_base_view_definition(0, base).unwrap();
    let mut proj = GuiDrawingBaseViewDefinition::new("VIEW2", 1.0, [200.0, 100.0]).unwrap();
    proj.kind = DRAWING_VIEW_PROJECTED;
    proj.parent_view = Some("VIEW1".into());
    drw.add_base_view_definition(0, proj).unwrap();
    let mut sec = GuiDrawingBaseViewDefinition::new("A", 1.0, [200.0, 200.0]).unwrap();
    sec.kind = DRAWING_VIEW_SECTION;
    sec.parent_view = Some("VIEW1".into());
    drw.add_base_view_definition(0, sec).unwrap();
    let mut det = GuiDrawingBaseViewDefinition::new("B", 2.0, [300.0, 200.0]).unwrap();
    det.kind = DRAWING_VIEW_DETAIL;
    det.parent_view = Some("VIEW1".into());
    drw.add_base_view_definition(0, det).unwrap();
    drw.add_sheet(GuiDrawingSheetRecipe::a3_landscape("Sheet:2"))
        .unwrap();

    req.commands.document_type = Some(DOCUMENT_DRAWING);
    req.commands.authoring = crate::GuiAuthoringContext::OtherDocument;
    req.commands.drawing_documents.insert(1, drw);
    if let Some(browser) = req.commands.browser.as_mut() {
        browser.kind = crate::GuiBrowserKind::Drawing;
    }
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
}

#[test]
fn home_recent_documents_file_menu_and_save_open_dialogs_render() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut req = GuiFrameRequest {
        extent: [1440, 900],
        events: Vec::new(),
        commands: GuiCommandState {
            recent_documents: vec![crate::GuiRecentDocument {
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
                design_views: Vec::new(),
            }],
            ..Default::default()
        },
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());

    engine.panels.document_files.request_new();
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    engine.panels.document_files.request_open();
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    engine.panels.document_files.request_menu();
    req.commands.document = Some(1);
    req.commands.document_type = Some(DOCUMENT_PART);
    req.commands.authoring = crate::GuiAuthoringContext::Part;
    engine.panels.home.active = false;
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    let _ = engine
        .panels
        .document_files
        .request_save_path(1, "Part1", Some(DOCUMENT_PART));
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
}
