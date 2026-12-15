// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for canonical `GuiCommandState` projection (`command_state.rs`) and
//! `GuiShellAction` / `GuiParameterAction` dispatch (`shell_actions.rs`) (`#4308`, `#4326`).

use super::{DesktopRuntime, dummy_capture};
use oblikovati_api::wire::{
    ActivateDocumentArgs, CloseDocumentArgs, ExecuteCommandArgs, METHOD_COMMANDS_EXECUTE,
    METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
    METHOD_SKETCH_EXIT_EDIT, ParameterSetArgs, SaveDocumentAsArgs, SetColorSchemeArgs,
    SetDocumentUnitsArgs, SetMarkingMenuArgs, SetPropertyArgs,
};
use oblikovati_command_core::KeymapPreferences;
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};
use oblikovati_gui::{
    GuiAuthoringContext, GuiBrowserChoice, GuiBrowserKind, GuiCommandBarAction, GuiCubeFace,
    GuiDocumentTemplate, GuiExtrudeDirection, GuiFilletRequest, GuiOrientCommand,
    GuiOriginPlaneKind, GuiParameterAction, GuiParameterCreation, GuiParameterInitialValue,
    GuiParameterMutation, GuiShellAction, GuiTemplateKind, GuiTemplateUnits, GuiViewCommand,
    GuiViewProjection, GuiWindowChrome,
};
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn build_command_state_projects_home_part_assembly_drawing_and_presentation() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.17.0").expect("runtime");
    rt.set_window_chrome(GuiWindowChrome::Browser);
    let home = rt.build_command_state();
    assert_eq!(home.window_chrome, GuiWindowChrome::Browser);
    assert_eq!(home.authoring, GuiAuthoringContext::NoDocument);
    assert!(home.theme.is_some());
    assert!(home.color_scheme.is_some());
    assert!(home.keymap.is_some());
    assert!(home.marking_menus.is_some());

    // Create a Part document and verify Part browser state.
    rt.handle_shell_action(&GuiShellAction::NewPart);
    let part_state = rt.build_command_state();
    assert_eq!(part_state.authoring, GuiAuthoringContext::Part);
    assert_eq!(
        part_state.browser.as_ref().map(|b| b.kind),
        Some(GuiBrowserKind::Part)
    );
    assert!(part_state.extrude_available);

    // Start sketch via shell action -> Sketch authoring context.
    rt.handle_shell_action(&GuiShellAction::StartSketchOn(GuiOriginPlaneKind::Xy));
    let sketch_state = rt.build_command_state();
    assert_eq!(sketch_state.authoring, GuiAuthoringContext::Sketch);
    assert!(sketch_state.active_sketch.is_some());
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    assert_eq!(
        rt.build_command_state().authoring,
        GuiAuthoringContext::Part
    );

    // Create Assembly, Drawing, Presentation, and SheetMetal templates.
    for (kind, expected_browser) in [
        (GuiTemplateKind::Assembly, GuiBrowserKind::Assembly),
        (GuiTemplateKind::Drawing, GuiBrowserKind::Drawing),
        (GuiTemplateKind::Presentation, GuiBrowserKind::Presentation),
        (GuiTemplateKind::SheetMetal, GuiBrowserKind::Part),
    ] {
        rt.handle_shell_action(&GuiShellAction::CreateDocument(GuiDocumentTemplate {
            kind,
            units: GuiTemplateUnits::Metric,
        }));
        let st = rt.build_command_state();
        assert_eq!(st.browser.as_ref().map(|b| b.kind), Some(expected_browser));
    }
    assert!(!rt.build_command_state().drawing_documents.is_empty());

    // ShowHome returns to Zero-Doc Home without closing documents.
    rt.handle_shell_action(&GuiShellAction::ShowHome);
    assert_eq!(
        rt.build_command_state().authoring,
        GuiAuthoringContext::NoDocument
    );
}

#[test]
fn shell_and_parameter_actions_drive_camera_theme_preferences_and_features() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.17.0").expect("runtime");
    rt.handle_shell_action(&GuiShellAction::NewPart);

    // Camera orientations & projection.
    for face in [
        GuiCubeFace::Front,
        GuiCubeFace::Back,
        GuiCubeFace::Left,
        GuiCubeFace::Right,
        GuiCubeFace::Top,
        GuiCubeFace::Bottom,
    ] {
        rt.handle_shell_action(&GuiShellAction::OrientView {
            command: GuiOrientCommand::Face(face),
            fit: false,
            animate: false,
        });
    }
    rt.handle_shell_action(&GuiShellAction::Home);
    rt.handle_shell_action(&GuiShellAction::SetViewProjection(
        GuiViewProjection::Orthographic,
    ));
    assert!(rt.workspace().camera().orthographic);
    rt.handle_shell_action(&GuiShellAction::SetViewProjection(
        GuiViewProjection::Perspective,
    ));
    assert!(!rt.workspace().camera().orthographic);

    // Theme, color scheme, keymap, marking menu, units, iProperty, view prompt, command bar.
    rt.handle_shell_action(&GuiShellAction::SetTheme("NonExistentTheme".into()));
    assert!(rt.status_message().contains("unknown theme"));
    rt.handle_shell_action(&GuiShellAction::SetColorScheme(SetColorSchemeArgs {
        name: "Light".into(),
    }));
    rt.handle_shell_action(&GuiShellAction::SetKeymap(KeymapPreferences::default()));
    rt.handle_shell_action(&GuiShellAction::SetMarkingMenu(
        SetMarkingMenuArgs::default(),
    ));
    rt.handle_shell_action(&GuiShellAction::SetDocumentUnits {
        document: 1,
        request: SetDocumentUnitsArgs {
            length_unit: Some(Box::new("mm".into())),
            ..SetDocumentUnitsArgs::default()
        },
    });
    rt.handle_shell_action(&GuiShellAction::SetDocumentProperty(SetPropertyArgs {
        set: "Summary".into(),
        name: "Title".into(),
        ..SetPropertyArgs::default()
    }));
    rt.handle_shell_action(&GuiShellAction::ViewCommand(GuiViewCommand::Prompt(Some(
        "Ready",
    ))));
    assert_eq!(rt.status_message(), "Ready");
    rt.handle_shell_action(&GuiShellAction::CommandBar(GuiCommandBarAction::Submit(
        "help".into(),
    )));

    // Parameters + undo/redo + save + browser choices + sketch blocks + extrude/fillet/chamfer.
    rt.handle_parameter_action(&GuiParameterAction::Add(GuiParameterCreation {
        document: 1,
        request: 1,
        name: "w".into(),
        value: GuiParameterInitialValue::Numeric("40 mm".into()),
    }));
    rt.handle_parameter_action(&GuiParameterAction::Add(GuiParameterCreation {
        document: 1,
        request: 2,
        name: "flag".into(),
        value: GuiParameterInitialValue::Boolean(true),
    }));
    rt.handle_shell_action(&GuiShellAction::Parameter {
        mutation: GuiParameterMutation::Set,
        request: ParameterSetArgs {
            name: "w".into(),
            expression: "50 mm".into(),
            ..ParameterSetArgs::default()
        },
    });
    rt.handle_parameter_action(&GuiParameterAction::ExportXml {
        document: 1,
        filename: "/mem/params.xml".into(),
        key_only: false,
    });

    rt.handle_shell_action(&GuiShellAction::StartSketchOn(GuiOriginPlaneKind::Xz));
    rt.handle_shell_action(&GuiShellAction::EditSketch {
        document: 1,
        sketch: DocumentSketchId(0),
    });
    rt.handle_shell_action(&GuiShellAction::SetSketchVisibility {
        document: 1,
        sketch: DocumentSketchId(0),
        visible: false,
    });
    rt.handle_shell_action(&GuiShellAction::CreateSketchBlock("Blk1".into()));
    rt.handle_shell_action(&GuiShellAction::PlaceSketchBlock("Blk1".into()));
    rt.handle_shell_action(&GuiShellAction::ExplodeSketchBlock {
        document: 1,
        sketch: DocumentSketchId(0),
        instance: SketchLocalEntityId(1),
    });
    rt.handle_shell_action(&GuiShellAction::OpenExtrude);
    rt.handle_shell_action(&GuiShellAction::Extrude {
        document: 1,
        sketch: DocumentSketchId(0),
        profile: 0,
        distance: "10 mm".into(),
        direction: GuiExtrudeDirection::Positive,
        second_distance: None,
    });
    rt.handle_shell_action(&GuiShellAction::CreateFillet(GuiFilletRequest {
        document: 1,
        generation: 1,
        edges: Vec::new(),
        radius: "1 mm".into(),
    }));
    rt.handle_shell_action(&GuiShellAction::CreateChamfer(GuiFilletRequest {
        document: 1,
        generation: 1,
        edges: Vec::new(),
        radius: "1 mm".into(),
    }));
    rt.handle_shell_action(&GuiShellAction::BrowserChoice {
        document: 1,
        choice: GuiBrowserChoice::CopyPartView(1),
    });
    rt.handle_shell_action(&GuiShellAction::BrowserChoice {
        document: 1,
        choice: GuiBrowserChoice::RenamePartView {
            id: 1,
            name: "V1".into(),
        },
    });
    rt.handle_shell_action(&GuiShellAction::BrowserChoice {
        document: 1,
        choice: GuiBrowserChoice::ActivatePartView(1),
    });
    rt.handle_shell_action(&GuiShellAction::UpdatePart);
    rt.handle_shell_action(&GuiShellAction::Undo);
    rt.handle_shell_action(&GuiShellAction::Redo);
    rt.handle_shell_action(&GuiShellAction::JumpHistoryTo {
        document: 1,
        position: 0,
    });
    rt.handle_shell_action(&GuiShellAction::Save);
    rt.handle_shell_action(&GuiShellAction::SaveDocumentAs(SaveDocumentAsArgs {
        document: 1,
        new_full_document_name: "/mem/part_save.opd".into(),
    }));
    rt.handle_shell_action(&GuiShellAction::ActivateDocument(ActivateDocumentArgs {
        id: 1,
    }));
    rt.handle_shell_action(&GuiShellAction::ActivateWindow(1));
    rt.handle_shell_action(&GuiShellAction::CloseDocument(CloseDocumentArgs {
        id: 1,
        force: true,
    }));
    rt.handle_shell_action(&GuiShellAction::CloseDocumentWindow(1));
    rt.handle_shell_action(&GuiShellAction::Exit);
    assert!(rt.exit_requested());
}

#[test]
fn dispatch_wire_routes_builtin_commands_and_syncs_sketch_exit_on_extrude() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.17.0").expect("runtime");
    let mut cap = dummy_capture;

    let help = serde_json::to_vec(&ExecuteCommandArgs {
        id: "Help.CheckForUpdates".into(),
    })
    .unwrap();
    assert!(
        rt.dispatch_wire(METHOD_COMMANDS_EXECUTE, &help, &mut cap)
            .is_ok()
    );
    let home = serde_json::to_vec(&ExecuteCommandArgs {
        id: "View.Home".into(),
    })
    .unwrap();
    assert!(
        rt.dispatch_wire(METHOD_COMMANDS_EXECUTE, &home, &mut cap)
            .is_ok()
    );

    // Create part -> create sketch -> add rectangle -> extrude -> active_sketch clears.
    let _ = rt
        .dispatch_wire(
            METHOD_DOCUMENTS_CREATE,
            br#"{"type":"part","name":"P"}"#,
            &mut cap,
        )
        .expect("part");
    let sk_bytes = rt
        .dispatch_wire(METHOD_SKETCH_CREATE, br#"{"plane":"xy"}"#, &mut cap)
        .expect("sketch");
    let sk: oblikovati_api::wire::CreateSketchResult =
        serde_json::from_slice(&sk_bytes).expect("sketch result");
    assert_eq!(
        rt.build_command_state().authoring,
        GuiAuthoringContext::Sketch
    );
    let rect_req = format!(
        r#"{{"sketchIndex":{},"kind":"rectangle","points":[[0,0],[20,10]]}}"#,
        sk.sketch_index
    );
    let _ = rt
        .dispatch_wire(METHOD_SKETCH_ADD_ENTITY, rect_req.as_bytes(), &mut cap)
        .expect("rect");
    let ext_req = format!(
        r#"{{"kind":"extrude","args":{{"sketchIndex":{},"profileIndex":0,"distance":15,"operation":"new"}}}}"#,
        sk.sketch_index
    );
    let _ = rt
        .dispatch_wire(METHOD_FEATURES_ADD, ext_req.as_bytes(), &mut cap)
        .expect("extrude");
    let st = rt.build_command_state();
    assert_eq!(st.authoring, GuiAuthoringContext::Part);
    assert!(st.active_sketch.is_none());

    // Step frame end-to-end through GuiFrameEngine::frame.
    let out = rt
        .step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0)
        .expect("frame");
    assert!(!out.draws.batches.is_empty());

    let _ = rt.dispatch_wire(METHOD_SKETCH_EXIT_EDIT, br#"{"sketchIndex":0}"#, &mut cap);
}
