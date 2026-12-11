// SPDX-License-Identifier: GPL-2.0-only
//! Focused GUI unit tests for Wave 2B Unified Surfacing & Parametric CAD UX (#4248-#4261).

use crate::surfacing_pick_filter::tool_dialog::{
    SurfacingFieldGroup, SurfacingPropertiesPanel, field_group,
};
use crate::{
    GuiActiveSurfaceInfo, GuiAdvancedSurfacingAction, GuiAuthoringContext, GuiBrowserFeature,
    GuiBrowserLayer, GuiCommandState, GuiFrameEngine, GuiFrameRequest, GuiModelBrowser,
    GuiShellAction, GuiSurfacingToolKind, SURFACING_OPTION_BUTTONS, TrimSurfaceOptionsWindow,
    viewport_display_bar_summary,
};
use oblikovati_foundation::DatumFeatureId as FeatureId;

#[test]
fn unified_properties_panel_buttons_sections_and_zero_demo_defaults() {
    assert_eq!(
        SURFACING_OPTION_BUTTONS,
        ["OK", "Apply and create new", "Cancel", "Reset"]
    );
    assert!(
        !TrimSurfaceOptionsWindow::SETTINGS.contains(&"Create History"),
        "TrimSurfaceOptionsWindow::SETTINGS must remove detached Create History"
    );
    assert_eq!(field_group("radius"), SurfacingFieldGroup::Standard);
    assert_eq!(field_group("distance"), SurfacingFieldGroup::Standard);
    assert_eq!(field_group("crown"), SurfacingFieldGroup::ClassAStructure);
    assert_eq!(
        field_group("explicit_control"),
        SurfacingFieldGroup::ClassAStructure
    );
    assert_eq!(
        field_group("u_degree"),
        SurfacingFieldGroup::ClassAStructure
    );

    let panel = SurfacingPropertiesPanel::default();
    let mut registry = crate::dockable_lifecycle::DockRegistry::default();
    panel.register_dockable(&mut registry).unwrap();

    let dialog_src = include_str!("surfacing_tool_dialog.rs");
    let sections_src = include_str!("surfacing_tool_dialog_sections.rs");
    for src in [dialog_src, sections_src] {
        assert!(!src.contains("Use Demo Defaults"));
        assert!(!src.contains("Require Picks"));
    }
}

#[test]
fn viewport_display_bar_and_browser_collections_layers_render_cleanly() {
    let mut state = GuiCommandState {
        document: Some(1),
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        authoring: GuiAuthoringContext::Part,
        ..Default::default()
    };
    assert_eq!(viewport_display_bar_summary(&state), "Deg -- | Spans --");
    state.advanced_surfacing.active_surface_info = Some(GuiActiveSurfaceInfo {
        name: "Skin1".into(),
        u_degree: 3,
        v_degree: 2,
        u_spans: 4,
        v_spans: 2,
        patch_count: 1,
    });
    assert_eq!(viewport_display_bar_summary(&state), "Deg 3x2 | Spans 4x2");

    let mut browser = GuiModelBrowser {
        name: "Part1".into(),
        has_origin: true,
        ..Default::default()
    };
    browser.surfacing_edits.insert(FeatureId(42));
    browser.features.push(GuiBrowserFeature {
        id: FeatureId(42),
        name: "Skin1".into(),
        suppressed: false,
        extended: None,
        kind: "Skin",
        perf_summary: None,
    });
    browser.layers.push(GuiBrowserLayer {
        id: 0,
        name: "Default Layer".into(),
        visible: true,
        pick_state_label: "Pickable".into(),
        is_reference: false,
        is_locked: false,
        active: true,
        member_count: 1,
    });
    browser.layers.push(GuiBrowserLayer {
        id: 1,
        name: "Reference Curves".into(),
        visible: true,
        pick_state_label: "Reference".into(),
        is_reference: true,
        is_locked: false,
        active: false,
        member_count: 2,
    });

    // Model Browser Edit Feature dispatches EditSurfacingFeature for surfacing_edits.
    let edit_action =
        crate::application::workspace_layout::browser_feature::edit::feature_edit_action(
            &browser,
            &browser.features[0],
        );
    assert_eq!(
        edit_action,
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::EditSurfacingFeature(
            FeatureId(42)
        ))
    );

    state.browser = Some(browser);
    state.advanced_surfacing.active_surfacing_tool = Some(GuiSurfacingToolKind::EditCvs);
    state.advanced_surfacing.active_tool_required_picks = 1;
    state.advanced_surfacing.active_tool_required_label = "target surface".into();
    state.advanced_surfacing.active_tool_can_accept = false;

    let mut engine = GuiFrameEngine::new().unwrap();
    let request = GuiFrameRequest {
        extent: [1280, 800],
        events: Vec::new(),
        commands: state,
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    let output = engine.frame(&request).unwrap();
    assert!(!output.draws.batches.is_empty());
}

#[test]
fn properties_panel_renders_typed_curve_coords_and_unbounded_skin_and_blend_fields() {
    let skin_labels = crate::tool_option_field_labels(GuiSurfacingToolKind::Skin, true);
    assert!(skin_labels.contains(&"Crown Flip"));
    assert!(skin_labels.contains(&"Crown Shape"));
    assert!(skin_labels.contains(&"Crown Position"));

    let blend_labels = crate::tool_option_field_labels(GuiSurfacingToolKind::BlendCurve, true);
    assert!(blend_labels.contains(&"Start Continuity"));
    assert!(blend_labels.contains(&"End Continuity"));
    assert!(blend_labels.contains(&"Start Scale"));
    assert!(blend_labels.contains(&"End Scale"));
    assert!(blend_labels.contains(&"Flip Start"));
    assert!(blend_labels.contains(&"Flip End"));

    let mut state = GuiCommandState {
        document: Some(1),
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        authoring: GuiAuthoringContext::Part,
        ..Default::default()
    };
    state.advanced_surfacing.active_surfacing_tool = Some(GuiSurfacingToolKind::EditPointCurve);
    state.advanced_surfacing.active_tool_pick_mode = true;
    state.advanced_surfacing.active_tool_required_picks = 2;
    state.advanced_surfacing.active_tool_max_picks = None;
    state.advanced_surfacing.active_tool_required_label = "edit points".into();
    state.advanced_surfacing.active_tool_picked_labels = vec!["Point 1: (0.00, 0.00, 0.00)".into()];

    let mut engine = GuiFrameEngine::new().unwrap();
    let request = GuiFrameRequest {
        extent: [1280, 800],
        events: Vec::new(),
        commands: state,
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    let output = engine.frame(&request).unwrap();
    assert!(!output.draws.batches.is_empty());
}
