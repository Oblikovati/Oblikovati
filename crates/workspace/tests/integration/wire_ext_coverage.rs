// SPDX-License-Identifier: GPL-2.0-only
//! Focused coverage tests for `WorkspaceWireExtensions` view-camera, client-graphics legends/scalars,
//! v0.168 dockable-window patching/logging/modals, and ANSI/imperial thread resolution (#4308).

use super::wire_ext_views_styles::part_workspace;
use oblikovati_api::{client::Caller, types::*, wire::*};
use oblikovati_workspace::{WorkspaceHost, WorkspaceWireExtensions};
use serde::{Serialize, de::DeserializeOwned};

fn call_ext<Req: Serialize, Res: DeserializeOwned>(
    ext: &mut WorkspaceWireExtensions,
    method: &str,
    req: &Req,
) -> Res {
    let payload = serde_json::to_vec(req).unwrap();
    let has_open = |id: u64| id == 1;
    let bytes = ext
        .dispatch_views_styles(Some(1), &has_open, method, &payload)
        .unwrap_or_else(|| panic!("unhandled method {method}"))
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&bytes).unwrap()
}

fn call_host<Req: Serialize, Res: DeserializeOwned>(
    host: &impl Caller,
    method: &str,
    req: &Req,
) -> Res {
    let payload = serde_json::to_vec(req).unwrap();
    let bytes = host
        .call(method, &payload)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&bytes).unwrap()
}

fn call_host_err<Req: Serialize>(host: &impl Caller, method: &str, req: &Req) {
    let payload = serde_json::to_vec(req).unwrap();
    assert!(
        host.call(method, &payload).is_err(),
        "expected {method} to reject invalid request"
    );
}

#[test]
fn views_styles_camera_display_mode_and_shadows_dispatch() {
    let mut ext = WorkspaceWireExtensions::default();
    let cam: CameraView = call_ext(
        &mut ext,
        METHOD_VIEW_GET_CAMERA,
        &GetCameraArgs { document: 0 },
    );
    assert!(cam.fov > 0.0);

    let updated: CameraView = call_ext(
        &mut ext,
        METHOD_VIEW_SET_CAMERA,
        &SetCameraArgs {
            document: 0,
            eye: Point {
                x: 10.0,
                y: 20.0,
                z: 30.0,
            },
            target: Point {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            up: Vector {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            fov: 0.7,
            projection: PERSPECTIVE_PROJECTION,
        },
    );
    assert_eq!(updated.projection, PERSPECTIVE_PROJECTION);

    for orientation in [
        TOP_VIEW_ORIENTATION,
        BOTTOM_VIEW_ORIENTATION,
        FRONT_VIEW_ORIENTATION,
        BACK_VIEW_ORIENTATION,
        LEFT_VIEW_ORIENTATION,
        RIGHT_VIEW_ORIENTATION,
        ISO_TOP_RIGHT_VIEW_ORIENTATION,
        ISO_TOP_LEFT_VIEW_ORIENTATION,
        ISO_BOTTOM_RIGHT_VIEW_ORIENTATION,
        ISO_BOTTOM_LEFT_VIEW_ORIENTATION,
        DEFAULT_VIEW_ORIENTATION,
    ] {
        let oriented: CameraView = call_ext(
            &mut ext,
            METHOD_VIEW_SET_ORIENTATION,
            &SetOrientationArgs {
                document: 0,
                orientation,
                fit: true,
            },
        );
        assert!(oriented.eye.x.is_finite() && oriented.eye.y.is_finite());
    }

    let mode: DisplayModeView = call_ext(
        &mut ext,
        METHOD_VIEW_SET_DISPLAY_MODE,
        &SetDisplayModeArgs {
            mode: SHADED_RENDERING,
        },
    );
    assert_eq!(mode.mode, SHADED_RENDERING);
    let got: DisplayModeView = call_ext(
        &mut ext,
        METHOD_VIEW_GET_DISPLAY_MODE,
        &serde_json::json!({}),
    );
    assert_eq!(got.mode, SHADED_RENDERING);
    let modes: ListDisplayModesResult = call_ext(
        &mut ext,
        METHOD_VIEW_LIST_DISPLAY_MODES,
        &serde_json::json!({}),
    );
    assert!(modes.modes.unwrap_or_default().len() >= 10);

    let shadows: ShadowSettings = call_ext(
        &mut ext,
        METHOD_VIEW_SET_SHADOWS,
        &ShadowSettings {
            ground_shadow: GROUND_SHADOW,
            object_shadows: true,
            ambient_shadows: true,
            density: 0.6,
            softness: 0.3,
        },
    );
    assert_eq!(shadows.ground_shadow, GROUND_SHADOW);
    let read_shadows: ShadowSettings =
        call_ext(&mut ext, METHOD_VIEW_GET_SHADOWS, &serde_json::json!({}));
    assert_eq!(read_shadows.ground_shadow, GROUND_SHADOW);

    // Invalid camera and shadows are declined cleanly.
    let has_open = |id: u64| id == 1;
    let bad_cam = serde_json::to_vec(&SetCameraArgs {
        document: 0,
        eye: Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        target: Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov: 0.7,
        projection: PERSPECTIVE_PROJECTION,
    })
    .unwrap();
    assert!(
        ext.dispatch_views_styles(Some(1), &has_open, METHOD_VIEW_SET_CAMERA, &bad_cam)
            .unwrap()
            .is_err()
    );
    let bad_mode = serde_json::to_vec(&SetDisplayModeArgs {
        mode: DisplayModeEnum(999_999),
    })
    .unwrap();
    assert!(
        ext.dispatch_views_styles(Some(1), &has_open, METHOD_VIEW_SET_DISPLAY_MODE, &bad_mode)
            .unwrap()
            .is_err()
    );
    for style in [
        "Default",
        "Cool Light",
        "Warm Light",
        "Three Point",
        "Sun",
        "Outdoors",
    ] {
        let _: LightingStyleView = call_ext(
            &mut ext,
            METHOD_LIGHTING_SET_STYLE,
            &SetLightingStyleArgs { name: style.into() },
        );
    }
    let spot: serde_json::Value = call_ext(
        &mut ext,
        METHOD_LIGHTING_ADD_LIGHT,
        &AddLightArgs {
            definition_type: SPOT_LIGHT,
        },
    );
    assert!(spot.is_object());
}

#[test]
fn client_graphics_legends_scalars_and_declines() {
    let (mut ws, mut guids, _) = part_workspace("gfx-ext");
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");

    let _: OKResult = call_host(
        &host,
        METHOD_CLIENT_GRAPHICS_REGISTER_MAPPER,
        &RegisterColorMapperArgs {
            name: "viridis".into(),
            mapper: GraphicsColorMapper {
                values: Some(vec![0.0, 1.0]),
                colors: Some(vec![0.1, 0.2, 0.3, 1.0, 0.9, 0.8, 0.2, 1.0]),
            },
        },
    );
    let _: ClientGraphicsInfo = call_host(
        &host,
        METHOD_CLIENT_GRAPHICS_SET,
        &SetClientGraphicsArgs {
            client_id: "fea".into(),
            lane: "document".into(),
            visible: Some(std::boxed::Box::new(true)),
            nodes: Some(vec![GraphicsNode {
                id: "mesh".into(),
                primitives: Some(vec![GraphicsPrimitive {
                    kind: "triangles".into(),
                    coordinates: Some(vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]),
                    scalars: Some(vec![0.0, 0.5, 1.0]),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
    );
    let _: OKResult = call_host(
        &host,
        METHOD_CLIENT_GRAPHICS_UPDATE_SCALARS,
        &UpdateClientGraphicsScalarsArgs {
            client_id: "fea".into(),
            node_id: "mesh".into(),
            primitive_index: 0,
            scalars: Some(vec![0.2, 0.4, 0.8]),
            mapper_name: "viridis".into(),
        },
    );
    let _: OKResult = call_host(
        &host,
        METHOD_CLIENT_GRAPHICS_SET_LEGEND,
        &SetViewportLegendArgs {
            legend: ViewportLegendSpec {
                id: "leg.stress".into(),
                title: "Von Mises".into(),
                unit: "MPa".into(),
                mapper_name: "viridis".into(),
                min: 0.0,
                max: 250.0,
                visible: Some(std::boxed::Box::new(true)),
                ..Default::default()
            },
        },
    );
    let legends: ListViewportLegendsResult = call_host(
        &host,
        METHOD_CLIENT_GRAPHICS_LIST_LEGENDS,
        &serde_json::json!({}),
    );
    assert_eq!(legends.legends.unwrap_or_default().len(), 1);
    let _: OKResult = call_host(
        &host,
        METHOD_CLIENT_GRAPHICS_DELETE_LEGEND,
        &DeleteViewportLegendArgs {
            id: "leg.stress".into(),
        },
    );

    call_host_err(
        &host,
        METHOD_CLIENT_GRAPHICS_DELETE_LEGEND,
        &DeleteViewportLegendArgs {
            id: "missing".into(),
        },
    );
    call_host_err(
        &host,
        METHOD_CLIENT_GRAPHICS_SET_LEGEND,
        &SetViewportLegendArgs {
            legend: ViewportLegendSpec {
                id: "bad".into(),
                title: "Bad".into(),
                min: 10.0,
                max: 2.0,
                ..Default::default()
            },
        },
    );
}

#[test]
fn dockable_patch_log_task_panel_update_and_modals_round_trip() {
    let (mut ws, mut guids, _) = part_workspace("surf-ext");
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");

    let _: OKResult = call_host(
        &host,
        METHOD_DOCKABLE_WINDOWS_SET,
        &SetDockableWindowArgs {
            window: DockableWindowSpec {
                id: "sim.dock".into(),
                title: "Simulation".into(),
                visible: true,
                controls: Some(vec![PanelControlSpec {
                    id: "sec".into(),
                    kind: PANEL_GROUP,
                    text: "Status".into(),
                    children: Some(vec![
                        PanelControlSpec {
                            id: "iter".into(),
                            kind: PANEL_LABEL,
                            value: "10".into(),
                            ..Default::default()
                        },
                        PanelControlSpec {
                            id: "log".into(),
                            kind: PANEL_LOG_VIEW,
                            ..Default::default()
                        },
                    ]),
                    ..Default::default()
                }]),
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_host(
        &host,
        METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS,
        &PatchDockableWindowControlsArgs {
            window_id: "sim.dock".into(),
            controls: Some(vec![PanelControlSpec {
                id: "iter".into(),
                value: "25".into(),
                text: "Iterations".into(),
                enabled: Some(std::boxed::Box::new(false)),
                visible: Some(std::boxed::Box::new(true)),
                ..Default::default()
            }]),
        },
    );
    let _: OKResult = call_host(
        &host,
        METHOD_DOCKABLE_WINDOWS_APPEND_LOG,
        &AppendDockableWindowLogArgs {
            window_id: "sim.dock".into(),
            control_id: "log".into(),
            clear: false,
            lines: Some(vec![LogLineSpec {
                text: "Converged".into(),
                severity: SEVERITY_INFO,
                timestamp: "00:01".into(),
            }]),
        },
    );
    let _: OKResult = call_host(
        &host,
        METHOD_DOCKABLE_WINDOWS_APPEND_LOG,
        &AppendDockableWindowLogArgs {
            window_id: "sim.dock".into(),
            control_id: "log".into(),
            clear: true,
            lines: Some(vec![]),
        },
    );

    let _: OKResult = call_host(
        &host,
        METHOD_TASK_PANEL_SHOW,
        &ShowTaskPanelArgs {
            panel: TaskPanelSpec {
                id: "tp.mesh".into(),
                title: "Mesh".into(),
                width_px: 500,
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_host(
        &host,
        METHOD_TASK_PANEL_UPDATE,
        &UpdateTaskPanelArgs {
            panel: TaskPanelSpec {
                id: "tp.mesh".into(),
                title: "Mesh Updated".into(),
                width_px: 200,
                ..Default::default()
            },
        },
    );

    let _: OKResult = call_host(
        &host,
        METHOD_DIALOGS_SHOW_MODAL,
        &ShowModalDialogArgs {
            dialog: ModalDialogSpec {
                id: "dlg.wiz".into(),
                title: "Setup Wizard".into(),
                navigation: MODAL_NAV_WIZARD,
                width_px: 640,
                height_px: 480,
                pages: Some(vec![ModalPageSpec {
                    id: "step1".into(),
                    title: "Step 1".into(),
                    controls: Some(vec![PanelControlSpec {
                        id: "name".into(),
                        kind: PANEL_LABEL,
                        value: "Study1".into(),
                        ..Default::default()
                    }]),
                    ..Default::default()
                }]),
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_host(
        &host,
        METHOD_DIALOGS_UPDATE_MODAL,
        &UpdateModalDialogArgs {
            dialog: ModalDialogSpec {
                id: "dlg.wiz".into(),
                title: "Setup Wizard v2".into(),
                navigation: MODAL_NAV_TABS,
                ..Default::default()
            },
        },
    );
    let _: OKResult = call_host(
        &host,
        METHOD_DIALOGS_CLOSE_MODAL,
        &CloseModalDialogArgs {
            id: "dlg.wiz".into(),
        },
    );
    call_host_err(
        &host,
        METHOD_DIALOGS_SHOW_MODAL,
        &ShowModalDialogArgs {
            dialog: ModalDialogSpec {
                id: String::new(),
                title: String::new(),
                ..Default::default()
            },
        },
    );
}
