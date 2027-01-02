// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for #4348: solids and datum overlays must never clip during navigation.
use super::recorded_device::runtime;
use super::*;
use crate::{ViewportDatumPlane, ViewportNavigation, ViewportTriangle};
use oblikovati_api::types::Rgba;

fn large_workplane() -> ViewportDatumPlane {
    ViewportDatumPlane {
        corners: [
            [-35., -25., 30.],
            [35., -25., 30.],
            [35., 25., -30.],
            [-35., 25., -30.],
        ],
        fill: Rgba {
            r: 0.95,
            g: 0.55,
            b: 0.12,
            a: 0.45,
        },
        border: Rgba {
            r: 0.98,
            g: 0.65,
            b: 0.2,
            a: 1.,
        },
    }
}

fn solid_scene() -> ViewportScene {
    ViewportScene {
        background: [0.1, 0.1, 0.12],
        dotted_faces: Default::default(),
        edge_colors: Default::default(),
        triangles: vec![
            ViewportTriangle {
                face_index: Some(0),
                positions: [[-10., -6., -4.], [10., -6., -4.], [10., 6., 4.]],
                normals: None,
                color: [0.7, 0.72, 0.75, 1.],
            },
            ViewportTriangle {
                face_index: Some(1),
                positions: [[-10., -6., -4.], [10., 6., 4.], [-10., 6., 4.]],
                normals: None,
                color: [0.7, 0.72, 0.75, 1.],
            },
        ],
    }
}

fn point_depth(camera: ViewportCamera, point: [f64; 3]) -> f64 {
    let dir: [f64; 3] = std::array::from_fn(|i| camera.target[i] - camera.eye[i]);
    let length = dir[0].hypot(dir[1]).hypot(dir[2]);
    assert!(length > 0., "expected distinct eye and target: {camera:?}");
    (0..3)
        .map(|i| (point[i] - camera.eye[i]) * (dir[i] / length))
        .sum()
}

fn assert_unclipped(camera: ViewportCamera, points: &[[f64; 3]]) {
    assert!(
        camera.near > 0. && camera.far > camera.near,
        "invalid depth range: {camera:?}"
    );
    for &point in points {
        let depth = point_depth(camera, point);
        assert!(
            depth > camera.near && depth < camera.far,
            "point {point:?} depth {depth} clipped by near={}..far={} (eye={:?}, target={:?})",
            camera.near,
            camera.far,
            camera.eye,
            camera.target
        );
    }
}

#[test]
fn home_fit_orbit_zoom_and_pan_never_clip_solid_or_large_workplane() {
    let (runtime, _) = runtime();
    let mut view = runtime.open_offscreen([128, 96]).unwrap();
    let scene = solid_scene();
    let plane = large_workplane();
    view.submit(&scene).unwrap();
    view.set_datum_planes(std::slice::from_ref(&plane)).unwrap();
    let mut all_points: Vec<[f64; 3]> = plane.corners.to_vec();
    all_points.extend(
        scene
            .triangles
            .iter()
            .flat_map(|t| t.positions)
            .map(|p| p.map(f64::from)),
    );

    view.navigate(ViewportNavigation::Home { margin: 0.1 })
        .unwrap();
    assert_unclipped(view.camera_state().unwrap(), &all_points);

    view.navigate(ViewportNavigation::Fit { margin: 0.1 })
        .unwrap();
    assert_unclipped(view.camera_state().unwrap(), &all_points);

    let step = std::f64::consts::TAU / 12.0;
    for i in 0..12 {
        let pitch = if i % 2 == 0 { 0.18 } else { -0.18 };
        view.navigate(ViewportNavigation::Orbit { yaw: step, pitch })
            .unwrap();
        assert_unclipped(view.camera_state().unwrap(), &all_points);
    }

    for command in [
        ViewportNavigation::Zoom {
            factor: 0.5,
            anchor: Some([96, 24]),
        },
        ViewportNavigation::Zoom {
            factor: 2.0,
            anchor: None,
        },
        ViewportNavigation::Pan([40, -25]),
    ] {
        view.navigate(command).unwrap();
        assert_unclipped(view.camera_state().unwrap(), &all_points);
    }
}

#[test]
fn fit_depth_on_datum_only_scene_unclips_workplane_and_is_idempotent() {
    let (runtime, _) = runtime();
    let mut view = runtime.open_offscreen([128, 96]).unwrap();
    let plane = large_workplane();
    view.set_datum_planes(std::slice::from_ref(&plane)).unwrap();
    assert!(view.visible_presentation_bounds().unwrap().is_some());

    assert!(view.navigate(ViewportNavigation::FitDepth).unwrap());
    let fitted = view.camera_state().unwrap();
    assert_unclipped(fitted, &plane.corners);

    assert!(
        !view.navigate(ViewportNavigation::FitDepth).unwrap(),
        "second FitDepth must be a no-op"
    );
    assert_eq!(view.camera_state().unwrap(), fitted);
}
