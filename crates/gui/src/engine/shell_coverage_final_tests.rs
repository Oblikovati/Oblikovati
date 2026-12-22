// SPDX-License-Identifier: GPL-2.0-only
//! Final headless coverage pass for Sketch3D ribbon, panel expansions, browser search, QAT, and parameters.

use super::*;
use crate::ribbon::RibbonTab;
use crate::ribbon_panels::RibbonPanel;
use oblikovati_api::types::DOCUMENT_PART;
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};

#[test]
fn sketch3d_ribbon_and_additional_panel_expansions_render_headlessly() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut req = GuiFrameRequest {
        extent: [1920, 1080],
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(1),
            document_type: Some(DOCUMENT_PART),
            authoring: crate::GuiAuthoringContext::Part,
            active_spatial_sketch: Some(DocumentSketchId(1)),
            extrude_available: true,
            fillet_available: true,
            sketch_delete_available: true,
            sketch_format_available: true,
            sketch_at_ready: true,
            look_at_available: true,
            ..Default::default()
        },
        status: Some("3D Sketch".into()),
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    // Frame 1 activates Sketch3D tab; frame 2 renders all Sketch3D panels.
    for _ in 0..3 {
        assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    }

    // Exercise additional panel expansions on Model, Sketch, Tools, and View tabs.
    req.commands.active_spatial_sketch = None;
    engine.ribbon.select_tab(RibbonTab::Model);
    for panel in [
        RibbonPanel::PartCreate,
        RibbonPanel::PartModify,
        RibbonPanel::PartWorkFeatures,
        RibbonPanel::PartPattern,
        RibbonPanel::PartSurface,
    ] {
        engine
            .ribbon
            .panels
            .additional
            .open_test_panel(RibbonTab::Model, panel);
    }
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());

    req.commands.authoring = crate::GuiAuthoringContext::Sketch;
    engine.ribbon.select_tab(RibbonTab::Sketch);
    for panel in [
        RibbonPanel::Create,
        RibbonPanel::Modify,
        RibbonPanel::Constrain,
        RibbonPanel::Format,
    ] {
        engine
            .ribbon
            .panels
            .additional
            .open_test_panel(RibbonTab::Sketch, panel);
    }
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());

    req.commands.authoring = crate::GuiAuthoringContext::Part;
    engine.ribbon.select_tab(RibbonTab::Tools);
    engine
        .ribbon
        .panels
        .additional
        .open_test_panel(RibbonTab::Tools, RibbonPanel::ToolOptions);
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
}

#[test]
fn quick_access_below_ribbon_browser_search_and_parameters_render_headlessly() {
    let mut engine = GuiFrameEngine::new().unwrap();
    engine.quick_access.below_ribbon = true;
    engine.workspace.view.set_search_for_test("Extrusion");
    engine.set_parameters_open(true);
    engine.workspace.tool_visibility.parameters = true;

    let req = GuiFrameRequest {
        extent: [1600, 960],
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(1),
            document_type: Some(DOCUMENT_PART),
            authoring: crate::GuiAuthoringContext::Part,
            documents: vec![
                oblikovati_api::wire::DocumentInfo {
                    id: 1,
                    name: "Part1.opd".into(),
                    type_: "part".into(),
                    sub_type: String::new(),
                    dirty: true,
                    active: true,
                    visible: true,
                    express: false,
                },
                oblikovati_api::wire::DocumentInfo {
                    id: 2,
                    name: "Part2.opd".into(),
                    type_: "part".into(),
                    sub_type: String::new(),
                    dirty: false,
                    active: false,
                    visible: true,
                    express: false,
                },
            ],
            browser: Some(crate::GuiModelBrowser {
                name: "Part1.opd".into(),
                kind: crate::GuiBrowserKind::Part,
                has_origin: true,
                features: vec![crate::GuiBrowserFeature {
                    id: DatumFeatureId(1),
                    name: "Extrusion1".into(),
                    suppressed: false,
                    extended: Some("10 mm".into()),
                    kind: "Extrusion",
                    perf_summary: None,
                }],
                ..Default::default()
            }),
            ..Default::default()
        },
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    for _ in 0..3 {
        assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    }
}
