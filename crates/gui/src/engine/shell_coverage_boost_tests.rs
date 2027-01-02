// SPDX-License-Identifier: GPL-2.0-only
//! Targeted headless coverage for user commands, drawing tables, dimension menus, and command bar.

use super::*;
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
fn a_right_click_renders_with_the_dimension_tool_and_the_command_window() {
    let mut engine = GuiFrameEngine::new().unwrap();
    engine.command_window_mut().set_open(true);
    let mut req = GuiFrameRequest {
        extent: [1600, 960],
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(1),
            document_type: Some(DOCUMENT_PART),
            authoring: crate::GuiAuthoringContext::Sketch,
            sketch_at_ready: true,
            dimension_tool_active: true,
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
        engine.panels.home.grid = grid;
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
    req.commands.selection_corner = Some([100, 100]);
    req.commands.model_face_chosen = true;
    engine.panels.home.active = false;
    engine
        .panels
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
