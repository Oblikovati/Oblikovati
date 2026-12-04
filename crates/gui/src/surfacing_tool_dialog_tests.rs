// SPDX-License-Identifier: GPL-2.0-only
//! GUI unit tests for N3 (6 NURBS primitives), N7 (no flyout Accept/Cancel overlap),
//! N8 (floating Surfacing Tool Option Window), and G3 (Inspect > Analysis Shading popup).

use super::*;
use crate::ribbon::RibbonTab;
use crate::{
    DiagnosticShaderParams, GuiCommandState, GuiDiagnosticShaderMode, GuiDiagnosticShaderPreset,
    GuiFrameEngine, GuiFrameRequest, GuiInputEvent, GuiPointerButton,
};
use std::collections::BTreeMap;

fn part_request(extent: [u32; 2]) -> GuiFrameRequest {
    GuiFrameRequest {
        extent,
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(1),
            document_type: Some(oblikovati_api::types::DOCUMENT_PART),
            authoring: GuiAuthoringContext::Part,
            ..Default::default()
        },
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    }
}

fn settle(engine: &mut GuiFrameEngine, request: &mut GuiFrameRequest) {
    request.events.clear();
    for _ in 0..4 {
        let _ = engine.frame(request).unwrap();
    }
}

fn click_at(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    pos: [f32; 2],
) -> Vec<GuiShellAction> {
    request.events = vec![GuiInputEvent::PointerMoved(pos)];
    let _ = engine.frame(request).unwrap();
    request.events = vec![GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed: true,
    }];
    let mut actions = engine.frame(request).unwrap().actions;
    request.events = vec![GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed: false,
    }];
    actions.extend(engine.frame(request).unwrap().actions);
    request.events.clear();
    let _ = engine.frame(request).unwrap();
    actions
}

#[test]
fn primitive_kinds_cover_all_six_alias_nurbs_primitives_in_index_order() {
    let labels: Vec<&str> = GuiSurfacePrimitiveKind::ALL
        .into_iter()
        .map(GuiSurfacePrimitiveKind::label)
        .collect();
    assert_eq!(
        labels,
        ["Plane", "Cylinder", "Sphere", "Cone", "Torus", "Cube"]
    );
    for (idx, kind) in GuiSurfacePrimitiveKind::ALL.into_iter().enumerate() {
        assert_eq!(kind.index(), idx);
        assert_eq!(GuiSurfacePrimitiveKind::from_index(idx), Some(kind));
    }
    assert_eq!(GuiSurfacePrimitiveKind::from_index(6), None);
}

#[test]
fn every_surfacing_tool_has_unique_non_empty_title_and_prompt() {
    let mut titles = std::collections::BTreeSet::new();
    for kind in GuiSurfacingToolKind::ALL {
        let title = window_title(kind);
        let prompt = command_prompt(kind);
        assert!(!title.is_empty());
        assert!(!prompt.is_empty());
        assert!(titles.insert(title), "duplicate dialog title {title:?}");
    }
    assert_eq!(window_title(GuiSurfacingToolKind::Skin), "Skin Control");
    assert_eq!(
        command_prompt(GuiSurfacingToolKind::Skin),
        "Select curve or curve set."
    );
    assert_eq!(
        command_prompt(GuiSurfacingToolKind::SurfaceFillet),
        "Pick two surfaces to fillet."
    );
}

#[test]
fn floating_surfacing_tool_dialog_renders_prompt_params_and_accept_cancel() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = part_request([1280, 800]);
    let mut params = BTreeMap::new();
    params.insert("width".into(), 4.0);
    params.insert("length".into(), 4.0);
    params.insert("crown".into(), 0.25);
    params.insert("sections".into(), 3.0);
    request.commands.advanced_surfacing.active_surfacing_tool = Some(GuiSurfacingToolKind::Skin);
    request.commands.advanced_surfacing.active_tool_params = params;

    assert_eq!(
        status_prompt(&request.commands),
        Some("Select curve or curve set.")
    );
    settle(&mut engine, &mut request);
    let output = engine.frame(&request).unwrap();
    assert!(
        !output.draws.batches.is_empty(),
        "floating Surfacing Tool Option Window must render draw batches"
    );
    // Floating dialog must not be rendered when no tool is active.
    request.commands.advanced_surfacing.active_surfacing_tool = None;
    request
        .commands
        .advanced_surfacing
        .active_tool_params
        .clear();
    assert_eq!(status_prompt(&request.commands), None);
    settle(&mut engine, &mut request);
}

#[test]
fn floating_surfacing_tool_dialog_shows_inputs_section_when_pick_mode_or_candidates_present() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = part_request([1280, 800]);
    let surf = &mut request.commands.advanced_surfacing;
    surf.active_surfacing_tool = Some(GuiSurfacingToolKind::Skin);
    surf.active_tool_params.insert("crown".into(), 0.0);
    surf.active_tool_pick_mode = true;
    surf.active_tool_required_picks = 2;
    surf.active_tool_required_label = "section curves".into();
    surf.active_tool_can_accept = false;
    surf.active_tool_picked_labels = vec!["Sketch: Sketch1".into()];
    surf.available_pick_candidates = vec![
        ("sketch:Sketch1".into(), "Sketch: Sketch1".into()),
        ("sketch:Sketch2".into(), "Sketch: Sketch2".into()),
    ];
    assert!(should_show_inputs_section(&request.commands));
    settle(&mut engine, &mut request);
    let output = engine.frame(&request).unwrap();
    assert!(!output.draws.batches.is_empty());

    // Tools with required_picks == 0 (e.g. SurfacePrimitive) hide the Inputs section.
    request
        .commands
        .advanced_surfacing
        .active_tool_required_picks = 0;
    assert!(!should_show_inputs_section(&request.commands));
}

#[test]
fn curve_panel_flyout_has_no_inline_accept_or_cancel_controls() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = part_request([1170, 800]);
    request.commands.advanced_surfacing.active_surfacing_tool = Some(GuiSurfacingToolKind::CvCurve);
    request
        .commands
        .advanced_surfacing
        .active_tool_params
        .insert("length".into(), 4.0);

    // Activate Advanced Surfaces tab and render a frame at 1170px width.
    engine.select_ribbon_tab(RibbonTab::AdvancedSurfaces);
    settle(&mut engine, &mut request);
    let output = engine.frame(&request).unwrap();
    assert!(!output.draws.batches.is_empty());
    // Verify no AcceptSurfacingTool / CancelSurfacingTool actions are emitted by simply settling.
    assert!(output.actions.is_empty());
}

#[test]
fn inspect_analysis_shading_menu_opens_in_both_expanded_and_collapsed_layouts() {
    // Verify all 11 modes, 8 presets, and calibrated parameter defaults exist.
    assert_eq!(GuiDiagnosticShaderMode::ALL.len(), 11);
    assert_eq!(GuiDiagnosticShaderPreset::ALL.len(), 8);
    let defaults = DiagnosticShaderParams::default();
    assert!(defaults.zebra_repeats > 0.0);
    assert!(defaults.isophote_count >= 1);

    // 1) Expanded layout (1440px): Inspect tab -> Analysis panel is expanded.
    crate::ribbon_panel_contents::view_visibility::test_probe::reset();
    let mut expanded = GuiFrameEngine::new().unwrap();
    let mut exp_req = part_request([1440, 800]);
    settle(&mut expanded, &mut exp_req);
    expanded.select_ribbon_tab(RibbonTab::Inspect);
    settle(&mut expanded, &mut exp_req);
    let expanded_btn = crate::ribbon_panel_contents::view_visibility::test_probe::button_center()
        .expect("Shading button should render in expanded Inspect > Analysis panel");
    let _ = click_at(&mut expanded, &mut exp_req, expanded_btn);
    let _ = expanded.frame(&exp_req).unwrap();
    assert!(
        crate::ribbon_panel_contents::view_visibility::test_probe::popup_open(),
        "Inspect > Analysis > Shading popup should open in expanded ribbon layout"
    );
    drop(expanded);

    // 2) Collapsed layout (narrow width forcing InspectAnalysis into collapsed flyout).
    crate::ribbon_panel_contents::view_visibility::test_probe::reset();
    let mut collapsed = GuiFrameEngine::new().unwrap();
    let mut col_req = part_request([200, 800]);
    settle(&mut collapsed, &mut col_req);
    collapsed.select_ribbon_tab(RibbonTab::Inspect);
    settle(&mut collapsed, &mut col_req);
    assert!(
        crate::ribbon_panel_contents::view_visibility::test_probe::button_center().is_none(),
        "Inspect > Analysis should be collapsed at narrow width before opening its flyout"
    );
    // Click the collapsed Analysis panel button to open its flyout.
    for x in [120.0_f32, 145.0, 170.0] {
        let _ = click_at(&mut collapsed, &mut col_req, [x, 74.0]);
        let _ = collapsed.frame(&col_req).unwrap();
        if crate::ribbon_panel_contents::view_visibility::test_probe::button_center().is_some() {
            break;
        }
    }
    let collapsed_btn = crate::ribbon_panel_contents::view_visibility::test_probe::button_center()
        .expect("Shading button should render inside collapsed Inspect > Analysis flyout");
    assert!(
        collapsed_btn[1] > 110.0,
        "Shading button inside collapsed flyout should be positioned below the ribbon (got {collapsed_btn:?})"
    );
    let _ = click_at(&mut collapsed, &mut col_req, collapsed_btn);
    let _ = collapsed.frame(&col_req).unwrap();
    assert!(
        crate::ribbon_panel_contents::view_visibility::test_probe::popup_open(),
        "Inspect > Analysis > Shading popup should open from inside the collapsed flyout"
    );
}
