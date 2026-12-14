// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART};

#[test]
fn surface_pick_filter_presets_have_unique_labels_and_command_ids() {
    let mut labels = std::collections::BTreeSet::new();
    let mut ids = std::collections::BTreeSet::new();
    for preset in GuiSurfacePickFilter::ALL {
        assert!(labels.insert(preset.label()));
        assert!(ids.insert(preset.command_id()));
    }
    assert_eq!(labels.len(), 7);
}

#[test]
fn diagnostic_shader_and_cplane_modes_have_unique_labels() {
    let shader_labels: std::collections::BTreeSet<&str> = GuiDiagnosticShaderMode::ALL
        .into_iter()
        .map(GuiDiagnosticShaderMode::label)
        .collect();
    assert_eq!(shader_labels.len(), 11);

    let plane_labels: std::collections::BTreeSet<&str> = GuiConstructionPlaneMode::ALL
        .into_iter()
        .map(GuiConstructionPlaneMode::label)
        .collect();
    assert_eq!(plane_labels.len(), 5);
}

#[test]
fn surfacing_actions_are_enabled_only_on_idle_part_documents() {
    let mut state = GuiCommandState::default();
    let action = GuiAdvancedSurfacingAction::SetPickFilter(GuiSurfacePickFilter::Cv);
    assert!(!action.enabled(&state));

    state.document = Some(1);
    state.document_type = Some(DOCUMENT_ASSEMBLY);
    assert!(!action.enabled(&state));

    state.document_type = Some(DOCUMENT_PART);
    assert!(action.enabled(&state));

    state.authoring = crate::GuiAuthoringContext::Sketch;
    assert!(!action.enabled(&state));
}

#[test]
fn pick_filter_and_surfacing_actions_ignore_legacy_workspace_enabled_toggle() {
    let mut state = GuiCommandState {
        document: Some(1),
        document_type: Some(DOCUMENT_PART),
        authoring: crate::GuiAuthoringContext::Part,
        ..Default::default()
    };
    state.advanced_surfacing.workspace_enabled = false;
    for preset in GuiSurfacePickFilter::ALL {
        assert!(GuiAdvancedSurfacingAction::SetPickFilter(preset).enabled(&state));
    }
    assert!(GuiAdvancedSurfacingAction::ClearSelection.enabled(&state));
    assert!(GuiAdvancedSurfacingAction::CreateSkin.enabled(&state));

    state.transaction_open = true;
    assert!(!GuiAdvancedSurfacingAction::SetPickFilter(GuiSurfacePickFilter::Cv).enabled(&state));
    assert!(GuiAdvancedSurfacingAction::SetSymmetryOptionsOpen(false).enabled(&state));
}

#[test]
fn studio_shell_state_defaults_and_actions_enablement() {
    let defaults = GuiAdvancedSurfacingState::default();
    assert!(defaults.workspace_enabled);
    assert_eq!(defaults.pick_filter, GuiSurfacePickFilter::All);
    assert!(defaults.active_construction_plane.is_none());
    assert!(defaults.active_diagnostic_shader.is_none());
    assert_eq!(
        defaults.diagnostic_shader_params,
        DiagnosticShaderParams::default()
    );
    assert!(!defaults.symmetry_active);
    assert!(!defaults.symmetry_display_suspended);
    assert!(defaults.symmetry_plane_name.is_none());
    assert_eq!(defaults.symmetric_geometry_count, 0);
    assert!(defaults.show_isoparms);
    assert_eq!(
        defaults.isoparm_display_spans,
        DEFAULT_ISOPARM_DISPLAY_SPANS
    );
    assert!(!defaults.show_cvs);
    assert!(!defaults.show_hulls);
    assert!(!defaults.control_panel_open);
    assert!(defaults.active_surface_info.is_none());
    assert_eq!(defaults.layer_count, 0);
    assert_eq!(defaults.active_pivot_origin, [0.0; 3]);
    assert!(defaults.active_surfacing_tool.is_none());

    let state = GuiCommandState {
        document: Some(1),
        document_type: Some(DOCUMENT_PART),
        ..Default::default()
    };
    for action in [
        GuiAdvancedSurfacingAction::ToggleSymmetry,
        GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay,
        GuiAdvancedSurfacingAction::SetSymmetryPlane(GuiSymmetryPlanePreset::Xz),
        GuiAdvancedSurfacingAction::CreateSymmetricGeometry,
        GuiAdvancedSurfacingAction::CreateConstructionPlane(GuiConstructionPlaneMode::View),
        GuiAdvancedSurfacingAction::ToggleIsoparmDisplay,
        GuiAdvancedSurfacingAction::SetIsoparmDisplaySpans(6),
        GuiAdvancedSurfacingAction::ToggleSurfacingControlPanel,
        GuiAdvancedSurfacingAction::ToggleCvDisplay,
        GuiAdvancedSurfacingAction::ToggleHullDisplay,
        GuiAdvancedSurfacingAction::SetDiagnosticShader(Some(GuiDiagnosticShaderMode::Zebra)),
        GuiAdvancedSurfacingAction::SetDiagnosticShader(None),
        GuiAdvancedSurfacingAction::SetDiagnosticShaderParams(DiagnosticShaderParams::default()),
        GuiAdvancedSurfacingAction::ApplyDiagnosticShaderPreset(
            GuiDiagnosticShaderPreset::FineZebra,
        ),
        GuiAdvancedSurfacingAction::CreateCvCurve,
        GuiAdvancedSurfacingAction::ReverseCurve,
        GuiAdvancedSurfacingAction::DeformLatticeFfd,
        GuiAdvancedSurfacingAction::MeshSmooth,
        GuiAdvancedSurfacingAction::FitNurbsFromMesh,
        GuiAdvancedSurfacingAction::AcceptSurfacingTool,
        GuiAdvancedSurfacingAction::CancelSurfacingTool,
    ] {
        assert!(action.enabled(&state));
    }
    let tool_labels: std::collections::BTreeSet<&str> = GuiSurfacingToolKind::ALL
        .into_iter()
        .map(GuiSurfacingToolKind::label)
        .collect();
    assert_eq!(tool_labels.len(), 36);
    assert!(defaults.active_tool_params.is_empty());
}

#[test]
fn escape_key_cancels_active_surfacing_tool_dialog_and_select_filter_shows_active_indicator() {
    use crate::{
        GuiAdvancedSurfacingAction, GuiFrameEngine, GuiInputEvent, GuiKey, GuiShellAction,
        GuiSurfacePickFilter, GuiSurfacingToolKind, tool_requires_picks,
    };

    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = crate::GuiFrameRequest {
        extent: [1280, 800],
        events: Vec::new(),
        commands: crate::GuiCommandState {
            document: Some(1),
            document_type: Some(oblikovati_api::types::DOCUMENT_PART),
            authoring: crate::GuiAuthoringContext::Part,
            ..Default::default()
        },
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    request.commands.advanced_surfacing.active_surfacing_tool =
        Some(GuiSurfacingToolKind::BendDeform);
    request
        .commands
        .advanced_surfacing
        .active_tool_params
        .insert("angle_deg".into(), 20.0);
    for _ in 0..3 {
        let _ = engine.frame(&request).unwrap();
    }

    request.events = vec![GuiInputEvent::Key {
        key: GuiKey::Escape,
        pressed: true,
    }];
    let output = engine.frame(&request).unwrap();
    assert!(
        output.actions.contains(&GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::CancelSurfacingTool
        )),
        "Escape key must cancel active surfacing tool dialog (got {:?})",
        output.actions
    );

    assert!(tool_requires_picks(GuiSurfacingToolKind::BlendCurve));
    assert!(tool_requires_picks(GuiSurfacingToolKind::CurveFillet));
    assert_eq!(
        crate::ribbon_advanced_surfacing::select_panel_button_label(
            GuiSurfacePickFilter::Curve,
            true
        ),
        "[x] Curve"
    );
    assert_eq!(
        crate::ribbon_advanced_surfacing::select_panel_button_label(
            GuiSurfacePickFilter::Surface,
            false
        ),
        "Surface"
    );
}
