// SPDX-License-Identifier: GPL-2.0-only
//! Scene edits must not leave parts clipped against an old camera depth range (#4044).
use super::*;
use oblikovati_martensite::{
    PrismMeshOptions, PrismProbeDefinition, PrismProbeLoop, retain_planar_prism,
};
use oblikovati_viewport::{ViewportCamera, ViewportNavigation, ViewportScene};

#[test]
fn native_scene_refreshes_depth_after_geometry_edit() {
    let (mut window, before_home, fitted) = fitted_window();
    let first = capture_native_scene(&mut window);
    let pixel = window.view.model_pixel([4., 0., 0.]).unwrap();
    window.submit_scene(update(2.)).unwrap();
    assert_same_pose(window.view.camera_state().unwrap(), fitted);
    assert_eq!(window.view.model_pixel([4., 0., 0.]).unwrap(), pixel);
    assert_fitted_edit(&mut window, first.camera_generation);
    assert!(window.view.previous_view().unwrap());
    assert_eq!(window.view.camera_state().unwrap(), before_home);
    window.finish().unwrap();
}

#[test]
fn empty_native_scene_preserves_camera_depth_and_generation() {
    let (mut window, _, camera) = fitted_window();
    let first = capture_native_scene(&mut window);
    let mut empty = update(1.);
    empty.scene.triangles.clear();
    window.submit_scene(empty).unwrap();
    let after = capture_native_scene(&mut window);
    assert_eq!(window.view.camera_state().unwrap(), camera);
    assert_eq!(after.camera_generation, first.camera_generation);
    assert!(after.scene_generation > first.scene_generation);
    window.finish().unwrap();
}

#[test]
fn native_scene_depth_refresh_survives_a_resize() {
    let (mut window, _, _) = fitted_window();
    window.view.resize([800, 600]).unwrap();
    window.view.poll_events(64).unwrap();
    let first = capture_native_scene(&mut window);
    let camera = window.view.camera_state().unwrap();
    window.submit_scene(update(2.)).unwrap();
    assert_same_pose(window.view.camera_state().unwrap(), camera);
    assert_fitted_edit(&mut window, first.camera_generation);
    window.finish().unwrap();
}

#[test]
fn native_scene_refreshes_depth_for_negative_extrusion() {
    let (mut window, _, camera) = fitted_window();
    let first = capture_native_scene(&mut window);
    window.submit_scene(update(-2.)).unwrap();
    assert_same_pose(window.view.camera_state().unwrap(), camera);
    assert_fitted_edit(&mut window, first.camera_generation);
    window.finish().unwrap();
}

fn fitted_window() -> (NativeHeadWindow, ViewportCamera, ViewportCamera) {
    let mut window = NativeHeadWindow::open().unwrap();
    window.submit_scene(update(1.)).unwrap();
    let previous = window.view.camera_state().unwrap();
    window
        .view
        .navigate(ViewportNavigation::Home { margin: 0.1 })
        .unwrap();
    let fitted = window.view.camera_state().unwrap();
    (window, previous, fitted)
}

fn assert_same_pose(actual: ViewportCamera, expected: ViewportCamera) {
    assert_eq!(
        (actual.eye, actual.target, actual.up, actual.scale),
        (expected.eye, expected.target, expected.up, expected.scale)
    );
}

fn assert_fitted_edit(window: &mut NativeHeadWindow, previous_generation: u64) {
    let edited = capture_native_scene(window);
    assert!(edited.camera_generation > previous_generation);
    assert!(!window.view.navigate(ViewportNavigation::FitDepth).unwrap());
    assert_eq!(edited.rgba, capture_native_scene(window).rgba);
}

fn update(depth: f64) -> crate::HeadSceneUpdate {
    let mesh = prism(depth)
        .presentation(PrismMeshOptions {
            chord_error: 0.05,
            angular_error: 0.5,
        })
        .unwrap();
    let scene =
        ViewportScene::from_prism(&mesh, [0.2, 0.21, 0.24], [0.702, 0.722, 0.741, 1.]).unwrap();
    crate::HeadSceneUpdate {
        scene,
        status: status(),
    }
}

fn prism(depth: f64) -> oblikovati_martensite::PrismProbeSnapshot {
    retain_planar_prism(&PrismProbeDefinition {
        outer: PrismProbeLoop::polygon(
            vec![1, 2, 3, 4],
            vec![
                [0.8888889, -2.4666667],
                [7.5555553, -2.4666667],
                [7.5555553, 1.5333333],
                [0.8888889, 1.5333333],
            ],
        ),
        holes: Vec::new(),
        displacement: [0., 0., depth],
    })
    .unwrap()
}

fn status() -> crate::HeadSceneStatus {
    crate::HeadSceneStatus {
        source: None,
        cached_assembly: false,
        visible_bodies: 1,
        health: Vec::new(),
        presentation_declines: Vec::new(),
        scene_errors: Vec::new(),
    }
}

#[test]
fn previous_view_refreshes_depth_for_changed_scene_without_new_history() {
    let (mut window, before_home, fitted) = fitted_window();
    window
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.2 })
        .unwrap();
    window.submit_scene(update(2.)).unwrap();
    assert!(window.previous_view().unwrap());
    assert_same_pose(window.view.camera_state().unwrap(), fitted);
    let restored = capture_native_scene(&mut window);
    assert!(!window.view.navigate(ViewportNavigation::FitDepth).unwrap());
    assert_eq!(capture_native_scene(&mut window).rgba, restored.rgba);
    assert!(window.previous_view().unwrap());
    assert_same_pose(window.view.camera_state().unwrap(), before_home);
    assert!(!window.previous_view().unwrap());
    window.finish().unwrap();
}

#[test]
fn marked_view_refreshes_depth_for_changed_scene() {
    let (mut window, _, fitted) = fitted_window();
    window.mark_view().unwrap();
    window.submit_scene(update(2.)).unwrap();
    assert!(window.restore_marked_view().unwrap());
    assert_same_pose(window.view.camera_state().unwrap(), fitted);
    let restored = capture_native_scene(&mut window);
    assert!(!window.view.navigate(ViewportNavigation::FitDepth).unwrap());
    assert_eq!(capture_native_scene(&mut window).rgba, restored.rgba);
    window.finish().unwrap();
}

#[test]
fn large_datum_plane_extending_past_camera_eye_renders_unclipped_across_orbits() {
    let mut window = NativeHeadWindow::open().unwrap();
    window.submit_scene(update(2.)).unwrap();
    let plane = large_orange_workplane();
    let datum_update = crate::HeadDatumPlaneUpdate {
        planes: vec![plane.clone()],
        axes: Vec::new(),
        declines: Vec::new(),
    };
    assert!(window.set_datum_planes(&datum_update).unwrap());
    assert_corners_unclipped(window.view.camera_state().unwrap(), &plane.corners);

    window
        .view
        .navigate(ViewportNavigation::Home { margin: 0.15 })
        .unwrap();
    assert_corners_unclipped(window.view.camera_state().unwrap(), &plane.corners);

    for (yaw, pitch) in [(0.35, -0.2), (-0.6, 0.25), (0.25, -0.05)] {
        window
            .view
            .navigate(ViewportNavigation::Orbit { yaw, pitch })
            .unwrap();
        assert_corners_unclipped(window.view.camera_state().unwrap(), &plane.corners);
    }

    window
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.15 })
        .unwrap();
    assert_corners_unclipped(window.view.camera_state().unwrap(), &plane.corners);
    let rendered = capture_native_scene(&mut window);
    assert_workplane_corners_visible(&window, &rendered, &plane.corners);
    window.finish().unwrap();
}

fn large_orange_workplane() -> oblikovati_viewport::ViewportDatumPlane {
    // Extends past default camera eye [0, 0, 20] along +Z and across X/Y (#4348).
    oblikovati_viewport::ViewportDatumPlane {
        corners: [
            [-28., -20., 34.],
            [36., -20., 34.],
            [36., 20., -24.],
            [-28., 20., -24.],
        ],
        fill: oblikovati_model::theme::Rgba {
            r: 0.96,
            g: 0.52,
            b: 0.10,
            a: 0.65,
        },
        border: oblikovati_model::theme::Rgba {
            r: 1.0,
            g: 0.62,
            b: 0.15,
            a: 1.0,
        },
    }
}

fn assert_corners_unclipped(camera: ViewportCamera, corners: &[[f64; 3]; 4]) {
    assert!(camera.near > 0. && camera.far > camera.near, "{camera:?}");
    let dir: [f64; 3] = std::array::from_fn(|i| camera.target[i] - camera.eye[i]);
    let length = dir[0].hypot(dir[1]).hypot(dir[2]);
    for &corner in corners {
        let depth: f64 = (0..3)
            .map(|i| (corner[i] - camera.eye[i]) * (dir[i] / length))
            .sum();
        assert!(
            depth > camera.near && depth < camera.far,
            "corner {corner:?} depth {depth} outside {}..{} (camera={camera:?})",
            camera.near,
            camera.far
        );
    }
}

fn assert_workplane_corners_visible(
    window: &NativeHeadWindow,
    capture: &oblikovati_viewport::ViewportCapture,
    corners: &[[f64; 3]; 4],
) {
    let center: [f64; 3] =
        std::array::from_fn(|axis| corners.iter().map(|corner| corner[axis]).sum::<f64>() * 0.25);
    for (index, &corner) in corners.iter().enumerate() {
        // Sample slightly inside each corner to verify fill + border rendered instead of near-clipped background.
        let sample: [f64; 3] =
            std::array::from_fn(|axis| corner[axis] + (center[axis] - corner[axis]) * 0.08);
        let [px, py] = window.view.model_pixel(sample).unwrap();
        let has_orange = (-4..=4).any(|dy| {
            (-4..=4).any(|dx| {
                let x = px + dx;
                let y = py + dy;
                if x < 0 || y < 0 || x >= capture.extent[0] as i32 || y >= capture.extent[1] as i32
                {
                    return false;
                }
                let at = ((y as u32 * capture.extent[0] + x as u32) * 4) as usize;
                let [r, g, b, _] = [
                    capture.rgba[at],
                    capture.rgba[at + 1],
                    capture.rgba[at + 2],
                    capture.rgba[at + 3],
                ];
                r > b.saturating_add(40) && r > 120 && g > 60
            })
        });
        assert!(
            has_orange,
            "workplane corner {index} ({corner:?}) projected at [{px}, {py}] was clipped to background"
        );
    }
}

#[test]
fn new_documents_default_to_isometric_and_saved_documents_restore_latest_camera() {
    use crate::scripts::ScriptDocumentOwner as _;
    use oblikovati_api::{
        client::Client,
        wire::{CloseDocumentArgs, CreateDocumentArgs, OpenDocumentArgs, SaveDocumentAsArgs},
    };
    use oblikovati_gui::GuiViewProjection;
    use oblikovati_viewport::ViewportCamera;

    let directory = tempfile::tempdir().unwrap();
    let part_path = directory.path().join("camera_part.opd");
    let asm_path = directory.path().join("camera_asm.oad");
    let legacy_path = directory.path().join("legacy_no_camera.opd");
    let mut window = NativeHeadWindow::open().unwrap();
    let mut owner = native_owner(window.wake.clone()).unwrap();

    // 1. New Part starts in isometric view.
    let created_part = Client::new(owner.script_host())
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "CamPart".into(),
            ..Default::default()
        })
        .unwrap();
    crate::frames::run_frames(&mut window, HeadOptions { frames: Some(1) }, &mut owner).unwrap();
    assert_same_pose(
        window.view.camera_state().unwrap(),
        ViewportCamera::default().isometric(),
    );

    // 2. Move camera + set perspective projection, save Part, close, and re-open.
    let custom_part_cam = ViewportCamera {
        eye: [18.0, 6.0, 24.0],
        target: [1.0, 2.0, 3.0],
        up: [0.0, 1.0, 0.0],
        scale: 14.0,
        near: 0.5,
        far: 180.0,
        perspective: true,
    };
    window.set_view_projection(GuiViewProjection::Perspective);
    window.set_view_camera(custom_part_cam).unwrap();
    crate::frames::run_frames(&mut window, HeadOptions { frames: Some(1) }, &mut owner).unwrap();
    Client::new(owner.script_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: created_part.id,
            new_full_document_name: part_path.to_str().unwrap().into(),
        })
        .unwrap();
    Client::new(owner.script_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: created_part.id,
            force: true,
        })
        .unwrap();
    crate::frames::run_frames(&mut window, HeadOptions { frames: Some(1) }, &mut owner).unwrap();

    // 3. New Assembly also starts in isometric view; save a different custom camera and close.
    let created_asm = Client::new(owner.script_host())
        .documents()
        .create(&CreateDocumentArgs {
            type_: "assembly".into(),
            name: "CamAsm".into(),
            ..Default::default()
        })
        .unwrap();
    crate::frames::run_frames(&mut window, HeadOptions { frames: Some(1) }, &mut owner).unwrap();
    assert_same_pose(
        window.view.camera_state().unwrap(),
        ViewportCamera::default().isometric(),
    );
    let custom_asm_cam = ViewportCamera {
        eye: [-15.0, 22.0, 9.0],
        target: [0.0, 1.0, -2.0],
        up: [0.0, 1.0, 0.0],
        scale: 26.0,
        near: 0.5,
        far: 200.0,
        perspective: false,
    };
    window.set_view_projection(GuiViewProjection::Orthographic);
    window.set_view_camera(custom_asm_cam).unwrap();
    crate::frames::run_frames(&mut window, HeadOptions { frames: Some(1) }, &mut owner).unwrap();
    Client::new(owner.script_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: created_asm.id,
            new_full_document_name: asm_path.to_str().unwrap().into(),
        })
        .unwrap();
    Client::new(owner.script_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: created_asm.id,
            force: true,
        })
        .unwrap();
    crate::frames::run_frames(&mut window, HeadOptions { frames: Some(1) }, &mut owner).unwrap();

    // 4. Re-opening saved Part restores its exact saved camera and perspective projection.
    Client::new(owner.script_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: part_path.to_str().unwrap().into(),
            visible: true,
            ..Default::default()
        })
        .unwrap();
    crate::frames::run_frames(&mut window, HeadOptions { frames: Some(1) }, &mut owner).unwrap();
    assert_close_pose(window.view.camera_state().unwrap(), custom_part_cam);
    assert_eq!(window.view_projection(), GuiViewProjection::Perspective);

    // 5. Re-opening saved Assembly restores its exact saved camera and orthographic projection.
    Client::new(owner.script_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: asm_path.to_str().unwrap().into(),
            visible: true,
            ..Default::default()
        })
        .unwrap();
    crate::frames::run_frames(&mut window, HeadOptions { frames: Some(1) }, &mut owner).unwrap();
    assert_close_pose(window.view.camera_state().unwrap(), custom_asm_cam);
    assert_eq!(window.view_projection(), GuiViewProjection::Orthographic);

    // 6. Opening a pre-existing file with NO saved camera defaults to isometric view.
    let legacy_pkg = oblikovati_persistence::package::DocumentPackage::empty(
        oblikovati_api::types::DOCUMENT_PART,
        "LegacyNoCam",
    );
    std::fs::write(&legacy_path, legacy_pkg.encode().unwrap()).unwrap();
    Client::new(owner.script_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: legacy_path.to_str().unwrap().into(),
            visible: true,
            ..Default::default()
        })
        .unwrap();
    crate::frames::run_frames(&mut window, HeadOptions { frames: Some(1) }, &mut owner).unwrap();
    assert_close_pose(
        window.view.camera_state().unwrap(),
        ViewportCamera::default().isometric(),
    );

    owner.finish().unwrap();
    window.finish().unwrap();
}

fn assert_close_pose(
    actual: oblikovati_viewport::ViewportCamera,
    expected: oblikovati_viewport::ViewportCamera,
) {
    const POSE_TOL: f64 = 1e-6;
    for i in 0..3 {
        assert!((actual.eye[i] - expected.eye[i]).abs() < POSE_TOL);
        assert!((actual.target[i] - expected.target[i]).abs() < POSE_TOL);
        assert!((actual.up[i] - expected.up[i]).abs() < POSE_TOL);
    }
    assert!((actual.scale - expected.scale).abs() < POSE_TOL);
    assert_eq!(actual.perspective, expected.perspective);
}
