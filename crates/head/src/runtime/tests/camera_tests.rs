// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DesktopRuntime` isometric defaults and saved camera restore/save round-trips.

use super::{call_wire, lock_gui_runtime};
use crate::runtime::{DesktopRuntime, scene_upload};
use oblikovati_api::{
    types::{
        ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION,
    },
    wire::{
        METHOD_DOCUMENTS_CLOSE, METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_OPEN,
        METHOD_DOCUMENTS_SAVE_AS, METHOD_VIEW_SET_CAMERA, OpenDocumentArgs, SaveDocumentAsArgs,
    },
};
use oblikovati_gui::GuiShellAction;
use oblikovati_viewport::ViewportCamera;
use oblikovati_workspace::{CameraState, MemoryDocumentFiles};
use serde_json::json;
use std::path::{Path, PathBuf};

fn assert_vec3_close(actual: [f64; 3], expected: [f64; 3]) {
    for (a, e) in actual.into_iter().zip(expected) {
        assert!((a - e).abs() < 1e-6, "actual {actual:?} != {expected:?}");
    }
}

#[test]
fn new_and_camera_less_documents_default_to_isometric_in_desktop_runtime() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let expected_iso = scene_upload::build_viewport_camera(&CameraState::default());

    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    assert_eq!(rt.current_camera(), expected_iso);
    assert!(rt.take_camera_dirty());

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "IsoPart"}),
    );
    assert_eq!(rt.current_camera(), expected_iso);

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "assembly", "name": "IsoAsm"}),
    );
    assert_eq!(rt.current_camera(), expected_iso);

    let legacy_path = Path::new("/mem/legacy_no_camera.opd");
    rt.workspace_mut()
        .files_mut()
        .insert(
            legacy_path,
            b"schemaVersion: 2\ndocumentType: 1\ndisplayName: LegacyNoCamera\n".to_vec(),
        )
        .unwrap();
    rt.open_initial_paths(&[legacy_path.to_path_buf()]).unwrap();
    assert_eq!(rt.current_camera(), expected_iso);
    assert_eq!(rt.workspace().camera_projection(), ORTHOGRAPHIC_PROJECTION);
}

#[test]
fn desktop_runtime_stages_viewport_camera_on_save_and_restores_on_reopen() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let expected_iso = scene_upload::build_viewport_camera(&CameraState::default());

    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "CamPart"}),
    );
    let _ = rt.take_camera_dirty();

    // Simulate live viewport navigation, then persist via GuiShellAction::SaveDocumentAs.
    let first_pose = ViewportCamera {
        eye: [18.0, 6.0, 24.0],
        target: [1.0, 2.0, 3.0],
        up: [0.0, 1.0, 0.0],
        scale: 16.0,
        near: 0.2,
        far: 2000.0,
        perspective: true,
        ..ViewportCamera::default()
    };
    rt.sync_viewport_camera(first_pose);
    assert!(!rt.camera_dirty());
    rt.handle_shell_action(&GuiShellAction::SaveDocumentAs(SaveDocumentAsArgs {
        document: 0,
        new_full_document_name: "/mem/cam_roundtrip.opd".into(),
    }));

    // Navigate again and persist via built-in File.Save command.
    let latest_pose = ViewportCamera {
        eye: [-15.0, 12.0, 19.0],
        target: [2.0, -1.0, 0.5],
        up: [0.0, 1.0, 0.0],
        scale: 14.0,
        near: 0.2,
        far: 2000.0,
        perspective: true,
        ..ViewportCamera::default()
    };
    rt.sync_viewport_camera(latest_pose);
    rt.start_command("File.Save").unwrap();

    // Close and create a new Part to prove camera resets back to isometric.
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CLOSE, json!({"force": true}));
    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "ResetPart"}),
    );
    assert_eq!(rt.current_camera(), expected_iso);
    let _ = rt.take_camera_dirty();

    // Reopen via GuiShellAction::OpenDocument and confirm the latest saved camera is restored.
    rt.handle_shell_action(&GuiShellAction::OpenDocument(OpenDocumentArgs {
        full_document_name: "/mem/cam_roundtrip.opd".into(),
        visible: true,
        defer_content: false,
        express: false,
    }));
    assert!(rt.take_camera_dirty());
    assert_vec3_close(rt.current_camera().eye, latest_pose.eye);
    assert_vec3_close(rt.current_camera().target, latest_pose.target);
    assert_vec3_close(rt.current_camera().up, latest_pose.up);
    assert!(rt.current_camera().perspective);
    assert_eq!(rt.workspace().camera_projection(), PERSPECTIVE_PROJECTION);

    // Also verify a fresh DesktopRuntime opening via open_initial_paths restores the saved camera.
    let saved_bytes = rt
        .workspace()
        .files()
        .get("/mem/cam_roundtrip.opd")
        .unwrap();
    drop(rt);
    let mut files = MemoryDocumentFiles::default();
    files.insert("/mem/cam_roundtrip.opd", saved_bytes).unwrap();
    let mut fresh = DesktopRuntime::new(files, "0.170.0").unwrap();
    let _ = fresh.take_camera_dirty();
    fresh
        .open_initial_paths(&[PathBuf::from("/mem/cam_roundtrip.opd")])
        .unwrap();
    assert!(fresh.take_camera_dirty());
    assert_vec3_close(fresh.current_camera().eye, latest_pose.eye);
    assert_vec3_close(fresh.current_camera().target, latest_pose.target);
    assert!(fresh.current_camera().perspective);
}

#[test]
fn desktop_runtime_falls_back_to_part_design_view_camera_when_display_camera_missing() {
    use oblikovati_api::types::{
        FRONT_VIEW_ORIENTATION, ISO_TOP_RIGHT_VIEW_ORIENTATION, RIGHT_VIEW_ORIENTATION,
        TOP_VIEW_ORIENTATION,
    };

    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut files = MemoryDocumentFiles::default();
    let yaml = format!(
        "\
schemaVersion: 2
documentType: 1
displayName: FallbackPart
partDesignViews:
  views:
    - id: 1
      name: Primary
      built_in: true
      active: true
      locked: false
      published: true
      autosave_camera: true
      annotation_scale: {{ mode: auto, numerator: 0, denominator: 0 }}
      standard_orientation: 0
      camera:
        eye: [9.0, 14.0, 21.0]
        target: [1.0, 2.0, 3.0]
        up: [0.0, 1.0, 0.0]
        scale: 15.0
        near: 0.1
        far: 500.0
        projection: {}
      hidden_body_keys: []
    - id: 2
      name: Isometric
      built_in: true
      active: false
      locked: false
      published: true
      autosave_camera: true
      annotation_scale: {{ mode: auto, numerator: 0, denominator: 0 }}
      standard_orientation: {}
      camera: null
      hidden_body_keys: []
    - id: 3
      name: Front
      built_in: true
      active: false
      locked: false
      published: true
      autosave_camera: true
      annotation_scale: {{ mode: auto, numerator: 0, denominator: 0 }}
      standard_orientation: {}
      camera: null
      hidden_body_keys: []
    - id: 4
      name: Top
      built_in: true
      active: false
      locked: false
      published: true
      autosave_camera: true
      annotation_scale: {{ mode: auto, numerator: 0, denominator: 0 }}
      standard_orientation: {}
      camera: null
      hidden_body_keys: []
    - id: 5
      name: Right
      built_in: true
      active: false
      locked: false
      published: true
      autosave_camera: true
      annotation_scale: {{ mode: auto, numerator: 0, denominator: 0 }}
      standard_orientation: {}
      camera: null
      hidden_body_keys: []
",
        PERSPECTIVE_PROJECTION.0,
        ISO_TOP_RIGHT_VIEW_ORIENTATION.0,
        FRONT_VIEW_ORIENTATION.0,
        TOP_VIEW_ORIENTATION.0,
        RIGHT_VIEW_ORIENTATION.0
    );
    files
        .insert("/mem/fallback_view.opd", yaml.into_bytes())
        .unwrap();
    let mut rt = DesktopRuntime::new(files, "0.170.0").unwrap();
    let _ = rt.take_camera_dirty();
    rt.open_initial_paths(&[PathBuf::from("/mem/fallback_view.opd")])
        .unwrap();
    assert!(rt.take_camera_dirty());
    assert_vec3_close(rt.current_camera().eye, [9.0, 14.0, 21.0]);
    assert_vec3_close(rt.current_camera().target, [1.0, 2.0, 3.0]);
    assert!(rt.current_camera().perspective);
    assert_eq!(rt.workspace().camera_projection(), PERSPECTIVE_PROJECTION);
}

#[test]
fn desktop_runtime_wire_camera_save_and_reopen_round_trip() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "WireCam"}),
    );
    let _ = call_wire(
        &mut rt,
        METHOD_VIEW_SET_CAMERA,
        json!({
            "eye": [21.0, 9.0, 13.0],
            "target": [1.0, 1.0, 1.0],
            "up": [0.0, 1.0, 0.0],
            "fov": 0.7,
            "projection": PERSPECTIVE_PROJECTION.0
        }),
    );
    assert!(rt.take_camera_dirty());
    assert_vec3_close(rt.current_camera().eye, [21.0, 9.0, 13.0]);
    assert!(rt.current_camera().perspective);

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"newFullDocumentName": "/mem/wire_cam.opd"}),
    );
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CLOSE, json!({"force": true}));
    let _ = rt.take_camera_dirty();

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": "/mem/wire_cam.opd", "visible": true}),
    );
    assert!(rt.take_camera_dirty());
    assert_vec3_close(rt.current_camera().eye, [21.0, 9.0, 13.0]);
    assert_vec3_close(rt.current_camera().target, [1.0, 1.0, 1.0]);
    assert!(rt.current_camera().perspective);
}

#[test]
fn desktop_runtime_preserves_perspective_with_ortho_faces_across_sync_and_reopen() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "OrthoFacesPart"}),
    );
    let _ = call_wire(
        &mut rt,
        METHOD_VIEW_SET_CAMERA,
        json!({
            "eye": [15.0, 10.0, 20.0],
            "target": [0.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0],
            "fov": 0.7,
            "projection": PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION.0
        }),
    );
    assert!(rt.take_camera_dirty());
    assert_eq!(
        rt.workspace().camera_projection(),
        PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION
    );

    let orbited_pose = ViewportCamera {
        eye: [24.0, 8.0, 18.0],
        target: [1.0, 0.5, -1.0],
        up: [0.0, 1.0, 0.0],
        scale: 15.0,
        near: 0.2,
        far: 2000.0,
        perspective: true,
        ..ViewportCamera::default()
    };
    rt.sync_viewport_camera(orbited_pose);
    assert_eq!(
        rt.workspace().camera_projection(),
        PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION
    );

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"newFullDocumentName": "/mem/ortho_faces_cam.opd"}),
    );
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CLOSE, json!({"force": true}));
    let _ = rt.take_camera_dirty();

    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": "/mem/ortho_faces_cam.opd", "visible": true}),
    );
    assert!(rt.take_camera_dirty());
    assert_vec3_close(rt.current_camera().eye, orbited_pose.eye);
    assert_vec3_close(rt.current_camera().target, orbited_pose.target);
    assert!(rt.current_camera().perspective);
    assert_eq!(
        rt.workspace().camera_projection(),
        PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION
    );

    // Explicitly switching to orthographic clears PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION.
    let mut ortho_pose = rt.current_camera();
    ortho_pose.perspective = false;
    rt.sync_viewport_camera(ortho_pose);
    assert_eq!(rt.workspace().camera_projection(), ORTHOGRAPHIC_PROJECTION);
}
