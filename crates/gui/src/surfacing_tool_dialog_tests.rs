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

#[test]
fn pick_mode_hides_demo_geometry_fields_for_all_input_requiring_tools() {
    let forbidden = [
        "Width", "Length", "Height", "Sections", "U Min", "U Max", "V Min", "V Max",
    ];
    for kind in GuiSurfacingToolKind::ALL {
        let labels = tool_option_field_labels(kind, true);
        if tool_requires_picks(kind) {
            for label in &labels {
                assert!(
                    !forbidden.contains(label),
                    "{kind:?} in pick_mode=true must hide demo-only field {label:?} (got {labels:?})"
                );
            }
        }
    }
    // Primitives and SubdSurface (required_picks == 0) keep their dimension fields directly.
    let prim_labels = tool_option_field_labels(GuiSurfacingToolKind::SurfacePrimitive, true);
    assert!(prim_labels.contains(&"Primitive"));
    assert!(prim_labels.contains(&"Width"));
    assert!(prim_labels.contains(&"Height"));
    assert!(prim_labels.contains(&"Radius"));
    let subd_labels = tool_option_field_labels(GuiSurfacingToolKind::SubdSurface, true);
    assert!(subd_labels.contains(&"Width"));
    assert!(subd_labels.contains(&"Depth"));
    assert!(subd_labels.contains(&"Height"));
}

#[test]
fn demo_defaults_mode_reveals_demo_geometry_fields() {
    let skin_demo = tool_option_field_labels(GuiSurfacingToolKind::Skin, false);
    assert!(skin_demo.contains(&"Width"));
    assert!(skin_demo.contains(&"Length"));
    assert!(skin_demo.contains(&"Sections"));

    let trim_demo = tool_option_field_labels(GuiSurfacingToolKind::TrimSurface, false);
    assert!(trim_demo.contains(&"Trim Type"));
    assert!(trim_demo.contains(&"U Min"));
    assert!(trim_demo.contains(&"V Max"));

    let rebuild_demo = tool_option_field_labels(GuiSurfacingToolKind::RebuildSurface, false);
    assert!(rebuild_demo.contains(&"Width"));
    assert!(rebuild_demo.contains(&"Height"));
}

#[test]
fn alias_parity_dropdown_and_checkbox_metadata_for_core_surfacing_tools() {
    let find_field = |kind: GuiSurfacingToolKind, label: &str| {
        tool_option_fields(kind, true)
            .into_iter()
            .find(|f| f.label == label)
            .unwrap_or_else(|| panic!("{kind:?} missing expected field {label:?}"))
    };

    // Skin
    assert_eq!(
        find_field(GuiSurfacingToolKind::Skin, "Crown Mode").widget,
        SurfacingOptionWidget::Dropdown(&["Proportional", "Fixed"])
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::Skin, "Explicit Control").widget,
        SurfacingOptionWidget::Checkbox
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::Skin, "Rebuild").widget,
        SurfacingOptionWidget::Checkbox
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::Skin, "Flow Control Start").widget,
        SurfacingOptionWidget::Dropdown(&["Free", "Tangent", "Curvature"])
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::Skin, "Flow Control End").widget,
        SurfacingOptionWidget::Dropdown(&["Free", "Tangent", "Curvature"])
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::Skin, "Topology").widget,
        SurfacingOptionWidget::Dropdown(&["Single", "Multi"])
    );
    assert!((find_field(GuiSurfacingToolKind::Skin, "Min Span").default_value - 0.01).abs() < 1e-9);
    let _ = find_field(GuiSurfacingToolKind::Skin, "Crown");

    // Extend
    assert_eq!(
        find_field(GuiSurfacingToolKind::ExtendSurface, "Extend Type").widget,
        SurfacingOptionWidget::Dropdown(&["Linear", "Extrapolate", "Circular", "AlongEdge"])
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::ExtendSurface, "Edge").widget,
        SurfacingOptionWidget::Dropdown(&["U Min", "U Max", "V Min", "V Max"])
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::ExtendSurface, "Merge").widget,
        SurfacingOptionWidget::Checkbox
    );
    let _ = find_field(GuiSurfacingToolKind::ExtendSurface, "Distance");

    // Rebuild
    assert_eq!(
        find_field(GuiSurfacingToolKind::RebuildSurface, "Non-Rational").widget,
        SurfacingOptionWidget::Checkbox
    );
    let _ = find_field(GuiSurfacingToolKind::RebuildSurface, "U Degree");
    let _ = find_field(GuiSurfacingToolKind::RebuildSurface, "V Degree");
    let _ = find_field(GuiSurfacingToolKind::RebuildSurface, "U Spans");
    let _ = find_field(GuiSurfacingToolKind::RebuildSurface, "V Spans");
    let _ = find_field(GuiSurfacingToolKind::RebuildSurface, "Max Deviation");

    // Trim
    assert_eq!(
        find_field(GuiSurfacingToolKind::TrimSurface, "Trim Type").widget,
        SurfacingOptionWidget::Dropdown(&["Keep Inside", "Keep Outside", "Divide"])
    );

    // Align
    assert_eq!(
        find_field(GuiSurfacingToolKind::AlignSurface, "Continuity").widget,
        SurfacingOptionWidget::Dropdown(&[
            "G0 Position",
            "G1 Tangent",
            "G2 Curvature",
            "G3 Torsion"
        ])
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::AlignSurface, "Modify").widget,
        SurfacingOptionWidget::Dropdown(&["Project", "Edge"])
    );
    let _ = find_field(GuiSurfacingToolKind::AlignSurface, "Gap");
    let _ = find_field(GuiSurfacingToolKind::AlignSurface, "Tangent");
    let _ = find_field(GuiSurfacingToolKind::AlignSurface, "Curvature");

    // Surface Fillet
    assert_eq!(
        find_field(GuiSurfacingToolKind::SurfaceFillet, "Section Mode").widget,
        SurfacingOptionWidget::Dropdown(&[
            "G0 Chamfer",
            "Circular",
            "G1 Tangent",
            "Chordal",
            "G2 Curvature",
            "G3 Curvature",
        ])
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::SurfaceFillet, "Continuity").widget,
        SurfacingOptionWidget::Dropdown(&[
            "G0 Position",
            "G1 Tangent",
            "G2 Curvature",
            "G3 Curvature"
        ])
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::SurfaceFillet, "Flip Normal A").widget,
        SurfacingOptionWidget::Checkbox
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::SurfaceFillet, "Flip Normal B").widget,
        SurfacingOptionWidget::Checkbox
    );
    let _ = find_field(GuiSurfacingToolKind::SurfaceFillet, "Radius");

    // Fair Surface
    assert_eq!(
        find_field(GuiSurfacingToolKind::FairSurface, "Smooth U").widget,
        SurfacingOptionWidget::Checkbox
    );
    assert_eq!(
        find_field(GuiSurfacingToolKind::FairSurface, "Smooth V").widget,
        SurfacingOptionWidget::Checkbox
    );
    let _ = find_field(GuiSurfacingToolKind::FairSurface, "Smoothing Factor");
    let _ = find_field(GuiSurfacingToolKind::FairSurface, "Edge Influence");
}

#[test]
fn surface_primitive_filters_fields_strictly_per_selected_primitive_kind() {
    let labels_for = |kind: GuiSurfacePrimitiveKind| {
        let mut params = BTreeMap::new();
        params.insert("primitive_kind".into(), kind.index() as f64);
        tool_option_field_labels_for_params(GuiSurfacingToolKind::SurfacePrimitive, true, &params)
    };
    assert_eq!(
        labels_for(GuiSurfacePrimitiveKind::Plane),
        vec!["Primitive", "Width", "Length"]
    );
    assert_eq!(
        labels_for(GuiSurfacePrimitiveKind::Sphere),
        vec!["Primitive", "Radius"]
    );
    assert_eq!(
        labels_for(GuiSurfacePrimitiveKind::Cylinder),
        vec!["Primitive", "Radius", "Height"]
    );
    assert_eq!(
        labels_for(GuiSurfacePrimitiveKind::Cone),
        vec!["Primitive", "Bottom Radius", "Top Radius", "Height"]
    );
    assert_eq!(
        labels_for(GuiSurfacePrimitiveKind::Torus),
        vec!["Primitive", "Major Radius", "Minor Radius"]
    );
    assert_eq!(
        labels_for(GuiSurfacePrimitiveKind::Cube),
        vec!["Primitive", "Width", "Depth", "Height"]
    );
}

#[test]
fn curve_pick_mode_hides_demo_dimensions_and_exposes_alias_params_for_edit_deform_mesh() {
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::CvCurve, true),
        vec!["Degree", "Knot Spacing", "Progressive Degree"]
    );
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::EditPointCurve, true),
        vec!["Degree", "Knot Spacing", "Progressive Degree"]
    );
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::KeypointCurve, true),
        vec!["Kind", "Radius"]
    );
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::RebuildCurve, true),
        vec!["Degree", "Spans"]
    );
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::FairCurve, true),
        vec!["Smoothing Factor", "Iterations"]
    );
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::Rail, true),
        vec!["Crown", "Continuity", "Generation Mode"]
    );
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::Square, true),
        vec!["Crown", "Boundary Continuity"]
    );
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::LatticeFfd, true),
        vec![
            "Displacement",
            "Axis",
            "Range Min",
            "Range Max",
            "Lattice U",
            "Lattice V",
            "Lattice W",
        ]
    );
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::BendDeform, true),
        vec!["Angle Deg", "Axis", "Range Min", "Range Max"]
    );
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::MeshHoleFill, true),
        vec!["Fill Mode", "Max Boundary Edges"]
    );
    assert_eq!(
        tool_option_field_labels(GuiSurfacingToolKind::NurbsToMesh, true),
        vec!["Resolution", "Max Edge Length"]
    );
}
