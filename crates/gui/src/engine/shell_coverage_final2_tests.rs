// SPDX-License-Identifier: GPL-2.0-only
//! Targeted headless tests for shell enablement, customization, templates, and browser paths.
use super::*;
use crate::application::document_creation::templates::{
    GuiProjectTemplate, GuiTemplateFolder, GuiTemplateKind, GuiTemplateUnits,
};
use crate::application::ribbon_display::{RibbonDisplay, RibbonPlacement, TemporaryPanel};
use crate::ribbon::RibbonTab;
use crate::ribbon_panels::RibbonPanel;
use crate::{
    GuiAuthoringContext, GuiBrowserBody, GuiBrowserFeature, GuiBrowserKind, GuiBrowserSketch,
    GuiCommandState, GuiDocumentStorage, GuiFrameRequest, GuiInputEvent, GuiKey, GuiModelBrowser,
    GuiParameterGroup, GuiParameterRow, GuiParameterSnapshot, GuiShellAction, GuiSketchLineStyle,
    GuiTemplateSheet,
};
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART};
use oblikovati_api::wire::{
    ActivateDocumentArgs, CloseDocumentArgs, DocumentInfo, ParameterDetail, ParameterInfo,
    PlaceOccurrenceArgs, SaveDocumentAsArgs, SetColorSchemeArgs,
};
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};

fn frame_req(commands: GuiCommandState, events: Vec<GuiInputEvent>) -> GuiFrameRequest {
    GuiFrameRequest {
        extent: [1440, 900],
        events,
        commands,
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    }
}

fn doc_info(id: u64, name: &str, type_: &str, dirty: bool, active: bool) -> DocumentInfo {
    DocumentInfo {
        id,
        name: name.into(),
        type_: type_.into(),
        sub_type: String::new(),
        dirty,
        active,
        visible: true,
        express: false,
    }
}

fn rich_part_state() -> GuiCommandState {
    let mut state = GuiCommandState {
        document: Some(1),
        document_type: Some(DOCUMENT_PART),
        authoring: GuiAuthoringContext::Part,
        undo_label: Some("Extrude1".into()),
        redo_label: Some("Fillet1".into()),
        look_at_available: true,
        selected_body_keys: vec!["solid:1".into()],
        documents: vec![
            doc_info(1, "Part1.opd", "part", true, true),
            doc_info(2, "Asm1.oad", "assembly", false, false),
            doc_info(3, "Drw1.odd", "drawing", true, false),
            doc_info(4, "Part2.opd", "part", false, false),
        ],
        browser: Some(GuiModelBrowser {
            name: "Part1.opd".into(),
            kind: GuiBrowserKind::Part,
            has_origin: true,
            bodies: vec![GuiBrowserBody {
                name: "Solid1".into(),
                feature: DatumFeatureId(1),
                key: "solid:1".into(),
                index: 0,
                visible: true,
                faces: 6,
                appearance: "Steel".into(),
                physical: None,
            }],
            sketches: vec![GuiBrowserSketch {
                id: DocumentSketchId(1),
                inspection: Err(String::new()),
                name: "Sketch1".into(),
                visible: true,
                consumed_by: None,
                line_style: GuiSketchLineStyle::default(),
                dimensions_shown: true,
            }],
            features: vec![
                GuiBrowserFeature {
                    id: DatumFeatureId(1),
                    name: "Extrusion1".into(),
                    kind: "Extrusion",
                    suppressed: false,
                    extended: Some("10 mm".into()),
                    perf_summary: None,
                },
                GuiBrowserFeature {
                    id: DatumFeatureId(2),
                    name: "Fillet1".into(),
                    kind: "Fillet",
                    suppressed: true,
                    extended: Some("2 mm".into()),
                    perf_summary: None,
                },
                GuiBrowserFeature {
                    id: DatumFeatureId(3),
                    name: "Hole1".into(),
                    kind: "Hole",
                    suppressed: false,
                    extended: None,
                    perf_summary: None,
                },
                GuiBrowserFeature {
                    id: DatumFeatureId(4),
                    name: "Revolve1".into(),
                    kind: "Revolve",
                    suppressed: false,
                    extended: Some("360 deg".into()),
                    perf_summary: None,
                },
            ],
            ..Default::default()
        }),
        ..Default::default()
    };
    state.document_storage.insert(
        1,
        GuiDocumentStorage {
            path: Some("/tmp/Part1.opd".into()),
            ..Default::default()
        },
    );
    state.document_storage.insert(
        2,
        GuiDocumentStorage {
            path: Some("/tmp/Asm1.oad".into()),
            ..Default::default()
        },
    );
    state
}

#[test]
fn commands_enabled_covers_part_assembly_and_sketch_variants() {
    let part = rich_part_state();
    let mut asm = rich_part_state();
    asm.document = Some(2);
    asm.document_type = Some(DOCUMENT_ASSEMBLY);
    let mut sketch = rich_part_state();
    sketch.authoring = GuiAuthoringContext::Sketch;
    sketch.sketch_at_ready = true;
    let empty = GuiCommandState::default();

    let actions = [
        GuiShellAction::Command("Part.Extrude"),
        GuiShellAction::OpenTeamWebInBrowser("https://example.com"),
        GuiShellAction::OpenDocumentFolder(1),
        GuiShellAction::DismissConstraintDialog,
        GuiShellAction::PreviewDrawingBaseView(None),
        GuiShellAction::PreviewDrawingAuxiliaryView(None),
        GuiShellAction::PlaceComponent {
            assembly: 2,
            request: PlaceOccurrenceArgs {
                document: 1,
                name: "Part1:1".into(),
                ..Default::default()
            },
        },
        GuiShellAction::PlaceComponentFile {
            assembly: 2,
            path: "/tmp/Part1.opd".into(),
            name: "Part1:2".into(),
        },
        GuiShellAction::OpenAssemblyBom,
        GuiShellAction::PreviewComponent(None),
        GuiShellAction::PreviewComponent(Some((2, 1))),
        GuiShellAction::PreviewComponentFile {
            assembly: 2,
            path: "/tmp/Part1.opd".into(),
        },
        GuiShellAction::SetUiScale(oblikovati_command_core::UiScaleOptions::default()),
        GuiShellAction::ShowHome,
        GuiShellAction::ActivateWindow(1),
        GuiShellAction::CloseDocumentWindow(1),
        GuiShellAction::NewDocumentWindow,
        GuiShellAction::SetSketchIsolation(true),
        GuiShellAction::SetSketchIsolation(false),
        GuiShellAction::ToggleCenterPointFormat,
        GuiShellAction::CaptureIsometricPreview { document: 1 },
        GuiShellAction::ActivateDocument(ActivateDocumentArgs { id: 1 }),
        GuiShellAction::SetColorScheme(SetColorSchemeArgs {
            name: "Light".into(),
        }),
        GuiShellAction::SetTheme("Dark".into()),
        GuiShellAction::LoadFullDocument(1),
        GuiShellAction::CloseDocument(CloseDocumentArgs {
            id: 1,
            force: false,
        }),
        GuiShellAction::SaveDocumentAs(SaveDocumentAsArgs {
            document: 1,
            new_full_document_name: "/tmp/out.opd".into(),
        }),
        GuiShellAction::SetOrientationSelectionLock(true),
        GuiShellAction::ClearSelectedBodyAppearance {
            document: 1,
            keys: vec!["solid:1".into()],
        },
        GuiShellAction::OpenClearBodyAppearance { document: 1 },
        GuiShellAction::SetSketchLineStyle {
            document: 1,
            sketch: DocumentSketchId(1),
            style: GuiSketchLineStyle::default(),
        },
        GuiShellAction::SelectBrowserFeature {
            document: 1,
            feature: DatumFeatureId(1),
        },
        GuiShellAction::SelectBrowserSketch {
            document: 1,
            sketch: DocumentSketchId(1),
            toggle: false,
        },
        GuiShellAction::EditSketch {
            document: 1,
            sketch: DocumentSketchId(1),
        },
        GuiShellAction::OpenOffsetPlane,
        GuiShellAction::LookAtSelection,
        GuiShellAction::OpenMoveBody,
        GuiShellAction::OpenShellFeature,
        GuiShellAction::OpenFillet,
        GuiShellAction::OpenChamfer,
        GuiShellAction::OpenExtrude,
        GuiShellAction::OpenIProperties,
        GuiShellAction::UpdatePart,
        GuiShellAction::OpenHistoryBrowser,
        GuiShellAction::JumpHistoryTo {
            document: 1,
            position: 0,
        },
        GuiShellAction::OpenSelectionFilter,
        GuiShellAction::ResetSelectionFilter,
        GuiShellAction::Undo,
        GuiShellAction::Redo,
        GuiShellAction::Save,
        GuiShellAction::ChooseSketchPlane,
        GuiShellAction::FinishSketch,
        GuiShellAction::Exit,
    ];
    for action in &actions {
        let _ = action.enabled(&part);
        let _ = action.enabled(&asm);
        let _ = action.enabled(&sketch);
        let _ = action.enabled(&empty);
    }
    assert!(GuiShellAction::OpenAssemblyBom.enabled(&asm));
    assert!(!GuiShellAction::OpenAssemblyBom.enabled(&part));
    assert!(GuiShellAction::UpdatePart.enabled(&part));
    assert!(GuiShellAction::FinishSketch.enabled(&sketch));
}

#[test]
fn customize_and_ribbon_display_placements_render() {
    let mut engine = GuiFrameEngine::new().expect("engine");
    engine.home.active = false;
    let state = rich_part_state();

    engine.ribbon.customization.open(RibbonTab::Model);
    let _ = engine
        .frame(&frame_req(state.clone(), Vec::new()))
        .expect("customize open");

    for placement in [
        RibbonPlacement::Top,
        RibbonPlacement::Left,
        RibbonPlacement::Right,
        RibbonPlacement::Floating,
    ] {
        engine.ribbon.display.placement = placement;
        engine.ribbon.display.mode = RibbonDisplay::PanelButtons;
        engine.ribbon.display.temporary = Some(TemporaryPanel::Group(RibbonPanel::Create));
        let _ = engine
            .frame(&frame_req(state.clone(), Vec::new()))
            .expect("ribbon placement");
    }
    engine.ribbon.display.placement = RibbonPlacement::Top;
    engine.ribbon.display.mode = RibbonDisplay::Tabs;
    engine.ribbon.display.temporary = Some(TemporaryPanel::WholeTab);
    let _ = engine
        .frame(&frame_req(state.clone(), Vec::new()))
        .expect("whole tab");
    engine.ribbon.display.mode = RibbonDisplay::PanelTitles;
    engine.ribbon.display.temporary = None;
    let _ = engine
        .frame(&frame_req(state, Vec::new()))
        .expect("panel titles");
}

#[test]
fn template_chooser_command_bar_and_parameters_render() {
    let mut engine = GuiFrameEngine::new().expect("engine");
    engine.home.active = false;
    let mut state = rich_part_state();
    state.project_templates = std::sync::Arc::from([GuiProjectTemplate {
        title: "ISO A3 Drawing".into(),
        path: std::path::PathBuf::from("/tmp/iso_a3.odd"),
        folder: GuiTemplateFolder::Units(GuiTemplateUnits::Metric),
        kind: GuiTemplateKind::Drawing,
        length_unit: "mm",
        size: 2048,
        material: None,
        sheet_preview: GuiTemplateSheet::from_recipe(
            &crate::declarative::view_models::drawing::GuiDrawingSheetRecipe::a3_landscape(
                "Sheet:1",
            ),
        )
        .map(std::sync::Arc::new),
    }]);

    engine.document_files.request_new();
    let _ = engine
        .frame(&frame_req(state.clone(), Vec::new()))
        .expect("new modal 1");
    let _ = engine
        .frame(&frame_req(state.clone(), Vec::new()))
        .expect("new modal 2");

    engine.workspace.tool_visibility.command_bar = true;
    engine.command_bar.open();
    let events = vec![
        GuiInputEvent::Text("LI".into()),
        GuiInputEvent::Key {
            key: GuiKey::Tab,
            pressed: true,
        },
        GuiInputEvent::Key {
            key: GuiKey::Enter,
            pressed: true,
        },
    ];
    let _ = engine
        .frame(&frame_req(state.clone(), events))
        .expect("command bar");

    engine.workspace.tool_visibility.parameters = true;
    engine.set_parameters_open(true);
    let _ = engine
        .parameter_editor
        .set_snapshot(Some(GuiParameterSnapshot {
            document: 1,
            rows: vec![
                GuiParameterRow {
                    parameter: 1,
                    detail: ParameterDetail {
                        parameter_info: ParameterInfo {
                            name: "d0".into(),
                            expression: "25 mm".into(),
                            value: "25.000".into(),
                            kind: "model".into(),
                            ..Default::default()
                        },
                        model_value: 25.0,
                        ..Default::default()
                    },
                    tolerance_text: String::new(),
                    model_value_text: "25.000 mm".into(),
                    has_groups: true,
                    is_length: true,
                    feature_consumers: vec![(DatumFeatureId(1), "Extrusion1".into())],
                    engineering: None,
                },
                GuiParameterRow {
                    parameter: 2,
                    detail: ParameterDetail {
                        parameter_info: ParameterInfo {
                            name: "Width".into(),
                            expression: "d0 * 2".into(),
                            value: "50.000".into(),
                            kind: "user".into(),
                            ..Default::default()
                        },
                        model_value: 50.0,
                        ..Default::default()
                    },
                    tolerance_text: String::new(),
                    model_value_text: "50.000 mm".into(),
                    has_groups: true,
                    is_length: true,
                    feature_consumers: Vec::new(),
                    engineering: None,
                },
            ],
            linked_tables: Vec::new(),
            link_sources: Vec::new(),
            groups: vec![GuiParameterGroup {
                key: "g1".into(),
                display_name: "Dimensions".into(),
                client_id: "user".into(),
                members: vec![1, 2],
            }],
        }));
    let _ = engine
        .frame(&frame_req(state.clone(), Vec::new()))
        .expect("params open");

    state.document = Some(3);
    state.document_type = Some(DOCUMENT_DRAWING);
    let _ = engine
        .frame(&frame_req(state, Vec::new()))
        .expect("drawing shell");
}
