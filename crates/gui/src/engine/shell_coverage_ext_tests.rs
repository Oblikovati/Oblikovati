// SPDX-License-Identifier: GPL-2.0-only
//! Extended headless coverage for plane selection, orientation, browser dialogs, and actions.

use super::*;
use crate::application::model_browser::relationships::RelatedRow;
use crate::declarative::view_models::drawing::{
    GuiDrawingGeneralTableDefinition, GuiDrawingSheetRecipe,
};
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART};
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};

fn full_part_browser() -> crate::GuiModelBrowser {
    let sketch = crate::GuiBrowserSketch {
        id: DocumentSketchId(1),
        inspection: Err("uninspected".into()),
        name: "Sketch1".into(),
        visible: true,
        consumed_by: Some(DatumFeatureId(1)),
        line_style: Default::default(),
        dimensions_shown: true,
    };
    let feature = crate::GuiBrowserFeature {
        id: DatumFeatureId(1),
        name: "Extrusion1".into(),
        suppressed: false,
        extended: Some("10 mm".into()),
        kind: "Extrusion",
        perf_summary: None,
    };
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
        sketches: vec![sketch],
        features: vec![feature],
        selected_feature: Some(DatumFeatureId(1)),
        selected_features: vec![DatumFeatureId(1)],
        selected_body: Some(DatumFeatureId(1)),
        ..Default::default()
    }
}

#[test]
fn plane_selection_orientation_and_browser_dialogs_render_headlessly() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let browser = full_part_browser();
    let feature = browser.features[0].clone();
    let mut req = GuiFrameRequest {
        extent: [1600, 960],
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(1),
            document_type: Some(DOCUMENT_PART),
            authoring: crate::GuiAuthoringContext::Part,
            browser: Some(browser),
            view_axes: Some(crate::GuiViewAxes {
                right: [1.0, 0.0, 0.0],
                up: [0.0, 1.0, 0.0],
                toward: [0.0, 0.0, 1.0],
            }),
            origin_planes: vec![
                crate::GuiOriginPlane {
                    kind: crate::GuiOriginPlaneKind::Xy,
                    corners: [[200, 200], [400, 200], [400, 400], [200, 400]],
                    automatic_corners: [[200, 200], [400, 200], [400, 400], [200, 400]],
                    picker_corners: [[200, 200], [400, 200], [400, 400], [200, 400]],
                },
                crate::GuiOriginPlane {
                    kind: crate::GuiOriginPlaneKind::Yz,
                    corners: [[250, 200], [450, 200], [450, 400], [250, 400]],
                    automatic_corners: [[250, 200], [450, 200], [450, 400], [250, 400]],
                    picker_corners: [[250, 200], [450, 200], [450, 400], [250, 400]],
                },
                crate::GuiOriginPlane {
                    kind: crate::GuiOriginPlaneKind::Xz,
                    corners: [[220, 220], [420, 220], [420, 420], [220, 420]],
                    automatic_corners: [[220, 220], [420, 220], [420, 420], [220, 420]],
                    picker_corners: [[220, 220], [420, 220], [420, 420], [220, 420]],
                },
            ],
            origin_axes: vec![
                crate::GuiOriginAxis {
                    label: "X Axis",
                    ends: [[200, 300], [500, 300]],
                    automatic_ends: [[200, 300], [500, 300]],
                },
                crate::GuiOriginAxis {
                    label: "Y Axis",
                    ends: [[300, 200], [300, 500]],
                    automatic_ends: [[300, 200], [300, 500]],
                },
            ],
            origin_center: Some([300, 300]),
            ..Default::default()
        },
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    engine.plane_selection.active = true;
    engine.orientation.open_test_dialogs();
    engine
        .workspace
        .view
        .body_properties
        .request(DatumFeatureId(1));
    engine.workspace.view.feature_properties.request(&feature);
    engine
        .workspace
        .view
        .geometry
        .request(DocumentSketchId(1), Default::default());
    engine
        .workspace
        .view
        .relationships
        .request(RelatedRow::Feature(DatumFeatureId(1)));

    for _ in 0..3 {
        assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
    }
    // Move pointer over the plane picker to exercise hover/selection branches.
    req.events
        .push(crate::GuiInputEvent::PointerMoved([300.0, 300.0]));
    assert!(!engine.frame(&req).unwrap().draws.batches.is_empty());
}

#[test]
fn template_previews_and_shell_action_enablement_cover_active_variants() {
    let sheet = GuiDrawingSheetRecipe::a3_landscape("Sheet:1");
    let preview =
        crate::application::document_creation::template_previews::GuiTemplateSheet::from_recipe(
            &sheet,
        );
    assert!(preview.is_some());

    let table = GuiDrawingGeneralTableDefinition::empty("Notes", [10.0, 20.0], 2, 2);
    assert_eq!(table.browser_label(), "Notes");
    let csv =
        GuiDrawingGeneralTableDefinition::from_csv("CSV", [0.0, 0.0], "a.csv", "A,B\n1,2", true);
    assert!(csv.is_ok());

    let mut state = GuiCommandState {
        document: Some(1),
        document_type: Some(DOCUMENT_PART),
        authoring: crate::GuiAuthoringContext::Part,
        undo_label: Some("Undo".into()),
        redo_label: Some("Redo".into()),
        extrude_available: true,
        fillet_available: true,
        sketch_delete_available: true,
        sketch_format_available: true,
        sketch_at_ready: true,
        look_at_available: true,
        orientation_selection_available: true,
        ..Default::default()
    };
    for action in [
        GuiShellAction::Command("Create.Revolve"),
        GuiShellAction::NewPart,
        GuiShellAction::Save,
        GuiShellAction::Undo,
        GuiShellAction::Redo,
        GuiShellAction::Home,
        GuiShellAction::UpdatePart,
        GuiShellAction::OpenIProperties,
        GuiShellAction::OpenExtrude,
        GuiShellAction::OpenFillet,
        GuiShellAction::OpenChamfer,
        GuiShellAction::OpenShellFeature,
        GuiShellAction::OpenMoveBody,
        GuiShellAction::OpenOffsetPlane,
        GuiShellAction::OpenHistoryBrowser,
        GuiShellAction::OpenSelectionFilter,
        GuiShellAction::OpenAssemblyBom,
        GuiShellAction::LookAtSelection,
        GuiShellAction::ChooseSketchPlane,
        GuiShellAction::FinishSketch,
        GuiShellAction::DeleteSketchSelection,
        GuiShellAction::ToggleCenterPointFormat,
        GuiShellAction::ShowHome,
        GuiShellAction::Exit,
        GuiShellAction::NewDocumentWindow,
    ] {
        let _ = action.enabled(&state);
        let _ = action.dispatchable(&state);
    }
    state.document_type = Some(DOCUMENT_ASSEMBLY);
    assert!(GuiShellAction::OpenAssemblyBom.enabled(&state));
    state.document_type = Some(DOCUMENT_DRAWING);
    assert!(!GuiShellAction::OpenAssemblyBom.enabled(&state));
}
