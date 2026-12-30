// SPDX-License-Identifier: GPL-2.0-only
//! Headless coverage for origin folder rows, overlays, and view-click handling.
use super::*;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiAuthoringContext, GuiOriginPlane, GuiOriginPlaneKind};

#[test]
fn browser_origin_rows_and_viewport_overlays_render() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();

    let mut view = BrowserView::default();
    view.selected_origin_row = Some(0);
    view.focused_origin_row = Some(1);
    view.hovered_origin_row = Some(3);
    view.document_area = Some(WorkspaceArea {
        left: 0.,
        top: 0.,
        right: 1024.,
        bottom: 768.,
    });

    let browser = crate::GuiModelBrowser {
        selected_origin_rows: vec![6],
        ..Default::default()
    };
    let commands = GuiCommandState {
        document: Some(1),
        browser: Some(browser),
        authoring: GuiAuthoringContext::Part,
        origin_center: Some([400, 300]),
        origin_planes: vec![
            GuiOriginPlane {
                kind: GuiOriginPlaneKind::Xy,
                corners: [[100, 100], [200, 100], [200, 200], [100, 200]],
                automatic_corners: [[110, 110], [210, 110], [210, 210], [110, 210]],
                picker_corners: [[105, 105], [205, 105], [205, 205], [105, 205]],
            },
            GuiOriginPlane {
                kind: GuiOriginPlaneKind::Yz,
                corners: [[100, 100], [200, 100], [200, 200], [100, 200]],
                automatic_corners: [[110, 110], [210, 110], [210, 210], [110, 210]],
                picker_corners: [[105, 105], [205, 105], [205, 205], [105, 205]],
            },
            GuiOriginPlane {
                kind: GuiOriginPlaneKind::Xz,
                corners: [[100, 100], [200, 100], [200, 200], [100, 200]],
                automatic_corners: [[110, 110], [210, 110], [210, 210], [110, 210]],
                picker_corners: [[105, 105], [205, 105], [205, 205], [105, 205]],
            },
        ],
        origin_axes: vec![
            GuiOriginAxis {
                label: "X Axis",
                ends: [[100, 300], [500, 300]],
                automatic_ends: [[120, 300], [480, 300]],
            },
            GuiOriginAxis {
                label: "Y Axis",
                ends: [[300, 100], [300, 500]],
                automatic_ends: [[300, 120], [300, 480]],
            },
            GuiOriginAxis {
                label: "Z Axis",
                ends: [[200, 200], [400, 400]],
                automatic_ends: [[220, 220], [380, 380]],
            },
        ],
        ..Default::default()
    };
    let request = GuiFrameRequest {
        extent: [1024, 768],
        events: Vec::new(),
        commands: commands.clone(),
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    view.toggle_origin_auto_resize(1, 0);

    let mut actions = Vec::new();
    let ui = ctx.frame();
    ui.window("Origin Probe").build(|| {
        origin_branch_menu(ui, &mut view);
        for (idx, label) in ORIGIN_ROWS.iter().enumerate() {
            origin_row(ui, &commands, &mut view, idx, label, &mut actions);
        }
        draw_origin_items(ui, &request, 0..ORIGIN_ROWS.len(), &view);
        follow_view_click(ui, &commands, &mut view, false, false, &mut actions);
    });
    ctx.render();
}

/// The view shows the selected plane in the selection color, also below the pointer (#4404).
#[test]
fn a_selected_origin_item_has_no_second_surface_below_the_pointer() {
    let mut view = BrowserView::default();
    view.hovered_origin_row = Some(0);
    assert_eq!(highlighted_row(&view), Some(0));
    view.selected_origin_row = Some(0);
    assert_eq!(highlighted_row(&view), None);
    view.hovered_origin_row = Some(1);
    assert_eq!(highlighted_row(&view), Some(1));
}

/// The solid hid the part of a chosen axis that is inside it (#4404).
#[test]
fn a_selected_axis_is_drawn_over_the_model_and_a_plane_is_not() {
    let mut view = BrowserView::default();
    let chosen = [0, 2, 3, 5, 6].map(|row| {
        view.selected_origin_row = Some(row);
        selected_line(&view)
    });
    assert_eq!(chosen, [None, None, Some(3), Some(5), Some(6)]);
}

/// Right Arrow did nothing after a click on Origin, because the folder was never chosen (#4430).
#[test]
fn a_click_on_origin_chooses_the_folder_and_frees_the_row_below_it() {
    let (state, mut view, mut actions) = Default::default();
    choose_origin_folder(&state, &mut view, &mut actions);
    assert!(view.origin_folder_chosen && actions.is_empty());
    view.selected_origin_row = Some(5);
    choose_origin_folder(&state, &mut view, &mut actions);
    assert_eq!(view.selected_origin_row, None);
    let nothing = crate::GuiBrowserChoice::Nothing;
    let document = 0;
    let freed = GuiShellAction::BrowserChoice {
        document,
        choice: nothing,
    };
    assert_eq!(actions, [freed]);
}
