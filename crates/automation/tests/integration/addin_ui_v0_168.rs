// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for all `Oblikovati.API` v0.168.0 add-in UI contracts (#4261).

use oblikovati_api::{
    client::Client,
    types::{
        CALLOUT_WARNING, DOCK_MERGE_SPLIT_VERTICAL, DOCK_VIEWPORT_SPLIT, DOCUMENT_PART,
        MODAL_NAV_SIDEBAR, MODAL_NAV_WIZARD, PANEL_ACCORDION, PANEL_CALLOUT, PANEL_CANVAS2_D,
        PANEL_LOG_VIEW, PANEL_PLOT, PANEL_PROGRESS_BAR, PANEL_READOUT, PANEL_SEGMENTED,
        PART_RIBBON, PLACEMENT_PANEL_ACTION, PLOT_SCALE_LOG10, PLOT_SERIES_LINE,
        STARTUP_WITH_ENVIRONMENT,
    },
    wire::*,
};
use oblikovati_automation::{FileHost, file_host_methods};
use oblikovati_model::{
    history::DocumentSnapshot,
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::path::Path;

#[path = "addin_ui_v0_168/graphics.rs"]
mod graphics;

#[derive(Default)]
struct SilentObserver;
impl TransactionObserver for SilentObserver {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}
impl WorkspaceObserver for SilentObserver {
    fn interest_client_present(&self, _: &str) -> bool {
        false
    }
    fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
    fn created(&mut self, _: u64, _: IdentityRegistration) {}
    fn opened(&mut self, _: u64, _: IdentityRegistration) {}
    fn activated(&mut self, _: u64) {}
    fn closed(&mut self, _: u64, _: Option<u64>) {}
    fn saved(&mut self, _: u64) {}
    fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
    fn before_open(&mut self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
}

struct SequenceGuids(u64);
impl GuidSource for SequenceGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("guid"))
    }
}

fn part_workspace(
    path: &str,
) -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    SequenceGuids,
) {
    let mut guids = SequenceGuids(0);
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let package = DocumentPackage::empty(DOCUMENT_PART, "Part1");
    let _ = files
        .create(Path::new(path), package, SilentObserver, "test", &mut guids)
        .expect("create part");
    (files, guids)
}

#[test]
fn file_host_inventory_includes_all_v0_168_methods() {
    let methods = file_host_methods();
    for expected in [
        METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT,
        METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT,
        METHOD_UI_EXIT_PARALLEL_ENVIRONMENT,
        METHOD_UI_SET_WORKSPACE_LAYOUT,
        METHOD_UI_GET_WORKSPACE_LAYOUT,
        METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS,
        METHOD_DOCKABLE_WINDOWS_APPEND_LOG,
        METHOD_TASK_PANEL_UPDATE,
        METHOD_DIALOGS_SHOW_MODAL,
        METHOD_DIALOGS_UPDATE_MODAL,
        METHOD_DIALOGS_CLOSE_MODAL,
        METHOD_CLIENT_GRAPHICS_SET_LEGEND,
        METHOD_CLIENT_GRAPHICS_DELETE_LEGEND,
        METHOD_CLIENT_GRAPHICS_LIST_LEGENDS,
        METHOD_CLIENT_GRAPHICS_UPDATE_SCALARS,
    ] {
        assert!(
            methods.iter().any(|m| m == expected),
            "file_host_methods missing {expected}"
        );
    }
}

#[test]
fn parallel_environment_layout_clamping_and_command_placement_round_trip() {
    let (mut files, mut guids) = part_workspace("/tmp/v0168-env.ipt");
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));

    client
        .ui()
        .set_workspace_layout(&SetWorkspaceLayoutArgs {
            layout: WorkspaceLayoutSpec {
                right_width_px: 310,
                ..Default::default()
            },
        })
        .expect("set baseline layout");
    let baseline = client.ui().workspace_layout().expect("get baseline layout");
    assert_eq!(baseline.right_width_px, 310);

    client
        .ui()
        .register_parallel_environment(&RegisterParallelEnvironmentArgs {
            environment: EnvironmentSpec {
                id: "com.vendor.fea".into(),
                display_name: "Structural FEA".into(),
                exit_label: "Finish FEA".into(),
                icon_svg: "<svg viewBox='0 0 24 24'/>".into(),
                ribbons: Some(vec![PART_RIBBON]),
                layout: Some(Box::new(WorkspaceLayoutSpec {
                    left_width_px: 700,
                    right_width_px: 700,
                    bottom_height_px: 480,
                    viewport_split_window_id: "fea.plot".into(),
                    viewport_split_ratio: 0.95,
                    ..Default::default()
                })),
                ..Default::default()
            },
        })
        .expect("register parallel environment");

    client
        .ui()
        .activate_parallel_environment(&ActivateParallelEnvironmentArgs {
            id: "com.vendor.fea".into(),
        })
        .expect("activate parallel environment");

    let active_layout = client.ui().workspace_layout().expect("get clamped layout");
    assert_eq!(active_layout.environment_id, "com.vendor.fea");
    assert!(active_layout.left_width_px <= 576);
    assert!(active_layout.right_width_px <= 576);
    assert!(active_layout.left_width_px + active_layout.right_width_px <= 896);
    assert_eq!(active_layout.bottom_height_px, 252);
    assert!((active_layout.viewport_split_ratio - 0.8).abs() < 1e-6);

    let envs = client
        .ribbon()
        .environments()
        .expect("list environments")
        .environments
        .expect("env list");
    let fea = envs
        .iter()
        .find(|e| e.id == "com.vendor.fea")
        .expect("fea env");
    assert!(fea.active);
    assert_eq!(fea.exit_label, "Finish FEA");

    client
        .ui()
        .exit_parallel_environment()
        .expect("exit parallel environment");
    let restored = client.ui().workspace_layout().expect("restored layout");
    assert_eq!(restored.right_width_px, 310);

    client
        .commands()
        .create(&CreateCommandArgs {
            id: "fea.solve".into(),
            display_name: "Solve".into(),
            ribbon: PART_RIBBON,
            placement: PLACEMENT_PANEL_ACTION,
            ribbons: Some(vec![PART_RIBBON]),
            environment_id: "com.vendor.fea".into(),
            icon_small_svg: "<svg viewBox='0 0 16 16'/>".into(),
            ..Default::default()
        })
        .expect("create panel-action command");
    let hits = client
        .ui()
        .search(&SearchCommandsArgs {
            query: "fea.solve".into(),
        })
        .expect("search")
        .commands
        .expect("commands");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].placement, PLACEMENT_PANEL_ACTION);
    assert_eq!(hits[0].environment_id, "com.vendor.fea");
}

#[test]
fn dockable_patch_append_log_task_panel_update_and_modal_lifecycle() {
    let (mut files, mut guids) = part_workspace("/tmp/v0168-surfaces.ipt");
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));

    client
        .dockable_windows()
        .set(&SetDockableWindowArgs {
            window: DockableWindowSpec {
                id: "sim.panel".into(),
                title: "Simulation".into(),
                dock: DOCK_VIEWPORT_SPLIT,
                placement: Some(Box::new(DockPlacementSpec {
                    slot: DOCK_VIEWPORT_SPLIT,
                    merge: DOCK_MERGE_SPLIT_VERTICAL,
                    startup: STARTUP_WITH_ENVIRONMENT,
                    environment_id: "com.vendor.fea".into(),
                    ..Default::default()
                })),
                visible: true,
                breadcrumbs: Some(vec![BreadcrumbItem {
                    id: "study1".into(),
                    label: "Study 1".into(),
                }]),
                controls: Some(vec![
                    PanelControlSpec {
                        id: "sec".into(),
                        kind: PANEL_ACCORDION,
                        title: "Metrics".into(),
                        children: Some(vec![
                            PanelControlSpec {
                                id: "mass".into(),
                                kind: PANEL_READOUT,
                                value: "1.00".into(),
                                unit: "kg".into(),
                                ..Default::default()
                            },
                            PanelControlSpec {
                                id: "warn".into(),
                                kind: PANEL_CALLOUT,
                                callout_severity: CALLOUT_WARNING,
                                text: "Coarse mesh".into(),
                                ..Default::default()
                            },
                            PanelControlSpec {
                                id: "mode".into(),
                                kind: PANEL_SEGMENTED,
                                options: Some(vec!["Static".into(), "Modal".into()]),
                                value: "Static".into(),
                                ..Default::default()
                            },
                            PanelControlSpec {
                                id: "conv".into(),
                                kind: PANEL_PLOT,
                                plot: Some(Box::new(PanelPlotSpec {
                                    title: "Residuals".into(),
                                    y_axis: PlotAxisSpec {
                                        scale: PLOT_SCALE_LOG10,
                                        ..Default::default()
                                    },
                                    series: Some(vec![PlotSeriesSpec {
                                        id: "r".into(),
                                        kind: PLOT_SERIES_LINE,
                                        x: Some(vec![1.0, 2.0]),
                                        y: Some(vec![1e-2, 1e-4]),
                                        ..Default::default()
                                    }]),
                                    ..Default::default()
                                })),
                                ..Default::default()
                            },
                            PanelControlSpec {
                                id: "slice".into(),
                                kind: PANEL_CANVAS2_D,
                                ..Default::default()
                            },
                            PanelControlSpec {
                                id: "prog".into(),
                                kind: PANEL_PROGRESS_BAR,
                                progress: 0.25,
                                ..Default::default()
                            },
                        ]),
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
                    primary_label: "Run".into(),
                    primary_command_id: "fea.solve".into(),
                    ..Default::default()
                })),
                ..Default::default()
            },
        })
        .expect("set dockable window");

    client
        .dockable_windows()
        .patch_controls(&PatchDockableWindowControlsArgs {
            window_id: "sim.panel".into(),
            controls: Some(vec![
                PanelControlSpec {
                    id: "mass".into(),
                    value: "1.84".into(),
                    unit: "kg".into(),
                    ..Default::default()
                },
                PanelControlSpec {
                    id: "prog".into(),
                    progress: 0.9,
                    ..Default::default()
                },
            ]),
        })
        .expect("patch controls");

    client
        .dockable_windows()
        .append_log(&AppendDockableWindowLogArgs {
            window_id: "sim.panel".into(),
            control_id: "log".into(),
            lines: Some(vec![
                LogLineSpec {
                    text: "iter 1".into(),
                    ..Default::default()
                },
                LogLineSpec {
                    text: "iter 2".into(),
                    ..Default::default()
                },
                LogLineSpec {
                    text: "iter 3".into(),
                    ..Default::default()
                },
            ]),
            clear: false,
        })
        .expect("append log");

    let windows = client
        .dockable_windows()
        .list()
        .expect("list dockables")
        .windows
        .expect("windows");
    let controls = windows[0].controls.as_ref().expect("controls");
    let children = controls[0].children.as_ref().expect("children");
    assert_eq!(children[0].value, "1.84");
    assert_eq!(children[0].kind, PANEL_READOUT);
    assert!((children[5].progress - 0.9).abs() < 1e-6);
    let log_lines = controls[1].log_lines.as_ref().expect("log lines");
    assert_eq!(log_lines.len(), 2);
    assert_eq!(log_lines[0].text, "iter 2");
    assert_eq!(log_lines[1].text, "iter 3");

    client
        .task_panels()
        .show(&ShowTaskPanelArgs {
            panel: TaskPanelSpec {
                id: "bc.fixed".into(),
                title: "Fixed Support".into(),
                ok_disabled: true,
                width_px: 420,
                ..Default::default()
            },
        })
        .expect("show task panel");
    client
        .task_panels()
        .update(&UpdateTaskPanelArgs {
            panel: TaskPanelSpec {
                id: "bc.fixed".into(),
                title: String::new(),
                ok_disabled: false,
                apply_new_label: "+".into(),
                ..Default::default()
            },
        })
        .expect("update task panel");
    client
        .task_panels()
        .close(&CloseTaskPanelArgs {
            id: "bc.fixed".into(),
        })
        .expect("close task panel");

    client
        .dialogs()
        .show_modal(&ShowModalDialogArgs {
            dialog: ModalDialogSpec {
                id: "sim.settings".into(),
                title: "Solver Settings".into(),
                navigation: MODAL_NAV_SIDEBAR,
                pages: Some(vec![ModalPageSpec {
                    id: "general".into(),
                    title: "General".into(),
                    ..Default::default()
                }]),
                ..Default::default()
            },
        })
        .expect("show modal");
    client
        .dialogs()
        .update_modal(&UpdateModalDialogArgs {
            dialog: ModalDialogSpec {
                id: "sim.settings".into(),
                navigation: MODAL_NAV_WIZARD,
                ok_disabled: true,
                ..Default::default()
            },
        })
        .expect("update modal");
    client
        .dialogs()
        .close_modal(&CloseModalDialogArgs {
            id: "sim.settings".into(),
        })
        .expect("close modal");
    assert!(
        client
            .dialogs()
            .close_modal(&CloseModalDialogArgs {
                id: "sim.settings".into(),
            })
            .is_err()
    );
}
