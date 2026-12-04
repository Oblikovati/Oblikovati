// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for v0.168.0 GUI add-in UI layout, environment, widget, modal, and legend contracts.

use super::*;
use oblikovati_api::{
    types::{
        COLORMAP_CATEGORICAL, COLORMAP_CIVIDIS, COLORMAP_COOL_WARM, COLORMAP_PLASMA,
        COLORMAP_TURBO, COLORMAP_VIRIDIS, DOCK_VIEWPORT_SPLIT, LEGEND_LOWER_RIGHT,
        LEGEND_UPPER_LEFT, MODAL_NAV_WIZARD, OVERLAY_ROLE_LOAD, OVERLAY_ROLE_SUPPORT,
        PANEL_ACCORDION, PANEL_CALLOUT, PANEL_CANVAS2_D, PANEL_LOG_VIEW, PANEL_PLOT,
        PANEL_PROGRESS_BAR, PANEL_READOUT, PANEL_SEGMENTED, THEME_DARK, THEME_LIGHT,
    },
    wire::{BreadcrumbItem, ModalPageSpec, PanelFooterSpec},
};

#[test]
fn parallel_environment_clamps_layout_and_restores_on_exit() {
    let mut state = GuiAddInUiState::default();
    state.set_workspace_layout(
        &WorkspaceLayoutSpec {
            right_width_px: 280,
            ..Default::default()
        },
        [1280, 720],
    );
    assert_eq!(state.workspace_layout().right_width_px, 280);

    state.register_parallel_environment(EnvironmentSpec {
        id: "com.vendor.fea".into(),
        display_name: "Structural FEA".into(),
        exit_label: "Finish FEA".into(),
        layout: Some(Box::new(WorkspaceLayoutSpec {
            left_width_px: 800,
            right_width_px: 800,
            bottom_height_px: 500,
            viewport_split_ratio: 0.95,
            ..Default::default()
        })),
        ..Default::default()
    });
    assert!(state.activate_parallel_environment("com.vendor.fea", [1280, 720]));
    assert_eq!(
        state
            .active_parallel_environment()
            .expect("active env")
            .exit_label,
        "Finish FEA"
    );
    let active = state.workspace_layout();
    assert!(active.left_width_px <= 576);
    assert!(active.right_width_px <= 576);
    assert!(active.left_width_px + active.right_width_px <= 896);
    assert_eq!(active.bottom_height_px, 252);
    assert!((active.viewport_split_ratio - 0.8).abs() < 1e-6);

    assert!(state.exit_parallel_environment());
    assert!(state.active_parallel_environment().is_none());
    assert_eq!(state.workspace_layout().right_width_px, 280);
    let events = state.drain_events();
    assert_eq!(events.len(), 2);
}

#[test]
fn dockable_patch_log_breadcrumbs_task_panel_and_modal_events() {
    let mut state = GuiAddInUiState::default();
    state.set_dockable_window(DockableWindowSpec {
        id: "sim.monitor".into(),
        title: "Solver Monitor".into(),
        dock: DOCK_VIEWPORT_SPLIT,
        visible: true,
        breadcrumbs: Some(vec![BreadcrumbItem {
            id: "job1".into(),
            label: "Job 1".into(),
        }]),
        controls: Some(vec![
            PanelControlSpec {
                id: "acc".into(),
                kind: PANEL_ACCORDION,
                title: "Summary".into(),
                children: Some(vec![PanelControlSpec {
                    id: "mass".into(),
                    kind: PANEL_READOUT,
                    value: "1.0".into(),
                    unit: "kg".into(),
                    ..Default::default()
                }]),
                ..Default::default()
            },
            PanelControlSpec {
                id: "log".into(),
                kind: PANEL_LOG_VIEW,
                max_log_lines: 2,
                ..Default::default()
            },
        ]),
        footer: Some(Box::new(PanelFooterSpec {
            primary_label: "Solve".into(),
            primary_command_id: "sim.solve".into(),
            ..Default::default()
        })),
        ..Default::default()
    });
    state.patch_dockable_controls(
        "sim.monitor",
        &[PanelControlSpec {
            id: "mass".into(),
            value: "1.84".into(),
            ..Default::default()
        }],
    );
    assert!(state.append_dockable_log(
        "sim.monitor",
        "log",
        &[
            LogLineSpec {
                text: "step 1".into(),
                ..Default::default()
            },
            LogLineSpec {
                text: "step 2".into(),
                ..Default::default()
            },
            LogLineSpec {
                text: "step 3".into(),
                ..Default::default()
            },
        ],
        false,
    ));
    let win = &state.dockable_windows()[0];
    let controls = win.controls.as_ref().expect("controls");
    assert_eq!(
        controls[0].children.as_ref().expect("children")[0].value,
        "1.84"
    );
    let log_lines = controls[1].log_lines.as_ref().expect("log lines");
    assert_eq!(log_lines.len(), 2);
    assert_eq!(log_lines[0].text, "step 2");
    assert_eq!(log_lines[1].text, "step 3");

    state.click_breadcrumb("sim.monitor", "job1");
    state.upsert_task_panel(TaskPanelSpec {
        id: "bc.fixed".into(),
        title: "Fixed Support".into(),
        apply_new_label: "+".into(),
        width_px: 500,
        ..Default::default()
    });
    assert_eq!(state.task_panels()[0].width_px, 360);
    state.apply_task_panel("bc.fixed");

    state.upsert_modal_dialog(ModalDialogSpec {
        id: "wiz.mesh".into(),
        title: "Mesh Wizard".into(),
        navigation: MODAL_NAV_WIZARD,
        active_page_id: "step1".into(),
        pages: Some(vec![
            ModalPageSpec {
                id: "step1".into(),
                title: "Geometry".into(),
                ..Default::default()
            },
            ModalPageSpec {
                id: "step2".into(),
                title: "Sizing".into(),
                ..Default::default()
            },
        ]),
        ..Default::default()
    });
    state.trigger_modal_action("wiz.mesh", "pageChanged", "step2");
    assert_eq!(state.modal_dialogs()[0].active_page_id, "step2");
    state.close_modal_dialog("wiz.mesh", true);
    assert!(state.modal_dialogs().is_empty());

    state.notify_theme_changed(ThemeView {
        name: "Light".into(),
        kind: "light".into(),
        colors: None,
    });
    assert_eq!(state.drain_events().len(), 5);
}

#[test]
fn legends_colormaps_widgets_and_overlay_roles_resolve() {
    for name in [
        COLORMAP_VIRIDIS,
        COLORMAP_CIVIDIS,
        COLORMAP_PLASMA,
        COLORMAP_COOL_WARM,
        COLORMAP_TURBO,
        COLORMAP_CATEGORICAL,
    ] {
        assert!(
            sample_builtin_colormap(name, 0.5).is_some(),
            "missing {name}"
        );
    }
    for kind in [
        PANEL_ACCORDION,
        PANEL_SEGMENTED,
        PANEL_CALLOUT,
        PANEL_READOUT,
        PANEL_PLOT,
        PANEL_CANVAS2_D,
        PANEL_LOG_VIEW,
        PANEL_PROGRESS_BAR,
    ] {
        assert!(is_v0_168_panel_widget(kind));
    }
    assert!(is_valid_docking_state(DOCK_VIEWPORT_SPLIT));
    assert_ne!(
        overlay_role_rgba(&OVERLAY_ROLE_SUPPORT, THEME_DARK),
        overlay_role_rgba(&OVERLAY_ROLE_SUPPORT, THEME_LIGHT)
    );
    assert!(overlay_role_rgba(&OVERLAY_ROLE_LOAD, THEME_DARK).is_some());

    let mut state = GuiAddInUiState::default();
    state.set_legend(ViewportLegendSpec {
        id: "fea.stress".into(),
        title: "Von Mises".into(),
        mapper_name: COLORMAP_VIRIDIS.into(),
        min: 1.0,
        max: 1000.0,
        tick_count: 4,
        log_scale: true,
        placement: LEGEND_LOWER_RIGHT,
        ..Default::default()
    });
    state.set_legend(ViewportLegendSpec {
        id: "fea.temp".into(),
        title: "Temp".into(),
        mapper_name: COLORMAP_PLASMA.into(),
        min: 20.0,
        max: 120.0,
        placement: LEGEND_UPPER_LEFT,
        ..Default::default()
    });
    let cards = state.legend_layouts([1280.0, 720.0]);
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].ticks.len(), 4);
    assert!((cards[0].ticks[1] - 10.0).abs() < 1e-6);
    assert!(cards[1].x < cards[0].x);
    state.delete_legend("fea.stress");
    assert_eq!(state.legend_layouts([1280.0, 720.0]).len(), 1);
}
