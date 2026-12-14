// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_viewport::ViewportTriangle;
use std::cell::Cell;

struct FakeDepthTarget {
    camera: ViewportCamera,
    fitted: ViewportCamera,
    calls: usize,
    failure: bool,
    camera_reads: Cell<usize>,
}
impl DepthTarget for FakeDepthTarget {
    fn depth_camera(&self) -> Result<ViewportCamera, String> {
        self.camera_reads.set(self.camera_reads.get() + 1);
        Ok(self.camera)
    }
    fn fit_depth(&mut self) -> Result<(), String> {
        self.calls += 1;
        if self.failure {
            return Err("injected depth failure".into());
        }
        self.camera = self.fitted;
        Ok(())
    }
}
fn scene(z: f32) -> ViewportScene {
    ViewportScene {
        background: [0.; 3],
        triangles: vec![ViewportTriangle {
            face_index: None,
            positions: [[0., 0., z], [1., 0., z], [0., 1., z]],
            normals: None,
            color: [1.; 4],
        }],
    }
}
fn target() -> FakeDepthTarget {
    let camera = ViewportCamera::default();
    FakeDepthTarget {
        camera,
        fitted: camera,
        calls: 0,
        failure: false,
        camera_reads: Cell::new(0),
    }
}
#[test]
fn depth_refresh_skips_visible_and_empty_scenes() {
    let mut target = target();
    let mut empty = scene(0.);
    empty.triangles.clear();
    refresh_if_clipped(&mut target, &empty).unwrap();
    refresh_if_clipped(&mut target, &scene(0.)).unwrap();
    assert_eq!(target.calls, 0);
}
#[test]
fn depth_refresh_propagates_fit_failure_without_mutating_camera() {
    let mut target = target();
    target.failure = true;
    let before = target.camera;
    let error = refresh_if_clipped(&mut target, &scene(19.5)).unwrap_err();
    assert_eq!(error, "injected depth failure");
    assert_eq!(target.camera, before);
    assert_eq!(target.calls, 1);
}
#[test]
fn depth_refresh_rejects_a_fit_that_leaves_geometry_clipped() {
    let mut target = target();
    assert!(
        refresh_if_clipped(&mut target, &scene(19.5))
            .unwrap_err()
            .contains("scene remains outside")
    );
    assert_eq!(target.calls, 1);
}
#[test]
fn depth_refresh_accepts_a_fit_that_contains_the_scene() {
    let mut target = target();
    target.fitted.near = 0.1;
    refresh_if_clipped(&mut target, &scene(19.5)).unwrap();
    assert_eq!(target.calls, 1);
    assert_eq!(target.camera.near, 0.1);
}

#[test]
fn scene_depth_detects_near_far_and_boundary_clipping() {
    for perspective in [false, true] {
        let camera = ViewportCamera {
            perspective,
            ..ViewportCamera::default()
        };
        assert!(!scene_needs_depth_fit(&scene(0.), camera).unwrap());
        assert!(scene_needs_depth_fit(&scene(19.), camera).unwrap());
        assert!(scene_needs_depth_fit(&scene(-80.), camera).unwrap());
        assert!(scene_needs_depth_fit(&scene(19.5), camera).unwrap());
        assert!(scene_needs_depth_fit(&scene(-81.), camera).unwrap());
    }
}
#[test]
fn scene_depth_rejects_an_invalid_view_axis() {
    let camera = ViewportCamera {
        eye: [0.; 3],
        target: [0.; 3],
        ..ViewportCamera::default()
    };
    assert!(
        scene_needs_depth_fit(&scene(0.), camera)
            .unwrap_err()
            .contains("finite distinct points")
    );
}

#[test]
fn scene_depth_follows_rotated_view_direction() {
    let camera = ViewportCamera {
        eye: [20., 0., 0.],
        target: [0., 0., 0.],
        up: [0., 1., 0.],
        ..ViewportCamera::default()
    };
    let mut clipped = scene(0.);
    for point in &mut clipped.triangles[0].positions {
        point[0] = 19.5;
    }
    assert!(scene_needs_depth_fit(&clipped, camera).unwrap());
    assert!(!scene_needs_depth_fit(&scene(0.), camera).unwrap());
}

#[test]
fn scene_depth_rejects_invalid_ranges() {
    let camera = ViewportCamera {
        near: 0.,
        ..ViewportCamera::default()
    };
    assert!(
        scene_needs_depth_fit(&scene(0.), camera)
            .unwrap_err()
            .contains("0 < near < far")
    );
}

#[test]
fn geometry_crossing_the_eye_keeps_the_user_camera_in_perspective_mode() {
    let mut target = target();
    target.camera.perspective = true;
    target.failure = true;
    let mut across_eye = scene(19.5);
    across_eye.triangles[0].positions[1][2] = 21.;
    refresh_if_clipped(&mut target, &across_eye).unwrap();
    assert_eq!(target.calls, 0);
}

#[test]
fn orthographic_geometry_crossing_the_eye_triggers_depth_fit() {
    let mut target = target();
    target.fitted.eye = [0., 0., 30.];
    target.fitted.near = 1.;
    target.fitted.far = 40.;
    let mut across_eye = scene(19.5);
    across_eye.triangles[0].positions[1][2] = 25.;
    refresh_if_clipped(&mut target, &across_eye).unwrap();
    assert_eq!(target.calls, 1);
    assert_eq!(target.camera.eye, [0., 0., 30.]);
}

#[test]
fn orthographic_datum_plane_and_axis_crossing_eye_trigger_depth_fit() {
    let plane = ViewportDatumPlane {
        corners: [
            [-20., -20., 25.],
            [20., -20., 25.],
            [20., 20., -5.],
            [-20., 20., -5.],
        ],
        fill: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 0.5,
        },
        border: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 1.,
        },
    };
    let axis = ViewportDatumAxis {
        endpoints: [[0., 0., -5.], [0., 0., 26.]],
        color: plane.border.clone(),
        width: 1.5,
        selected: false,
    };
    let bounds = SceneBounds::with_datums(None, &[plane], &[axis]).unwrap();
    let mut target = target();
    target.fitted.eye = [0., 0., 35.];
    target.fitted.near = 1.;
    target.fitted.far = 50.;
    refresh_with_bounds(&mut target, &[], &bounds).unwrap();
    assert_eq!(target.calls, 1);
}

#[test]
fn cached_bounds_skip_scene_scan_when_fully_visible() {
    let scene = scene(0.);
    let bounds = SceneBounds::from_scene(&scene).unwrap();
    let mut target = target();
    target.failure = true;
    refresh_with_bounds(&mut target, &scene.triangles, &bounds).unwrap();
    assert_eq!(target.calls, 0);
    assert_eq!(target.camera_reads.get(), 1);
}

#[test]
fn conservative_bounds_fall_back_to_exact_vertices() {
    let mut scene = scene(0.);
    scene.triangles[0].positions = [[10., 18., 0.], [18., 10., 0.], [14., 14., 0.]];
    let bounds = SceneBounds::from_scene(&scene).unwrap();
    let camera = ViewportCamera {
        eye: [20., 20., 0.],
        target: [0.; 3],
        near: 3.,
        ..ViewportCamera::default()
    };
    assert!(!bounds.fits(camera).unwrap());
    let mut target = target();
    target.camera = camera;
    target.failure = true;
    refresh_with_bounds(&mut target, &scene.triangles, &bounds).unwrap();
    assert_eq!(target.calls, 0);
    assert_eq!(target.camera_reads.get(), 2);
}

#[test]
fn empty_scene_has_no_cached_bounds() {
    let mut empty = scene(0.);
    empty.triangles.clear();
    assert!(SceneBounds::from_scene(&empty).is_none());
}

#[test]
fn perspective_datum_behind_eye_still_triggers_depth_fit_for_far_or_near_visible_geometry() {
    let behind_eye_plane = ViewportDatumPlane {
        corners: [
            [-10., -10., 25.],
            [10., -10., 19.8],
            [10., 10., -10.],
            [-10., 10., -10.],
        ],
        fill: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 0.5,
        },
        border: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 1.,
        },
    };
    let near_solid = scene(19.5);
    let near_bounds = SceneBounds::with_datums(
        SceneBounds::from_scene(&near_solid),
        std::slice::from_ref(&behind_eye_plane),
        &[],
    )
    .unwrap();
    let mut near_target = target();
    near_target.camera.perspective = true;
    near_target.fitted.perspective = true;
    // Unclip the solid (depth 0.5 > 0.25) while datum corner at z=19.8 (depth 0.2) stays in (0, near].
    near_target.fitted.near = 0.25;
    assert!(
        geometry_needs_depth_fit(
            &near_solid.triangles,
            &near_bounds.datum_points,
            &[],
            near_target.camera
        )
        .unwrap()
    );
    refresh_with_bounds(&mut near_target, &near_solid.triangles, &near_bounds).unwrap();
    assert_eq!(near_target.calls, 1);
    assert_eq!(near_target.camera.near, 0.25);

    let far_solid = scene(-120.);
    let far_bounds = SceneBounds::with_datums(
        SceneBounds::from_scene(&far_solid),
        std::slice::from_ref(&behind_eye_plane),
        &[],
    )
    .unwrap();
    let mut far_target = target();
    far_target.camera.perspective = true;
    far_target.fitted.perspective = true;
    far_target.fitted.far = 200.;
    assert!(
        geometry_needs_depth_fit(
            &far_solid.triangles,
            &far_bounds.datum_points,
            &[],
            far_target.camera
        )
        .unwrap()
    );
    refresh_with_bounds(&mut far_target, &far_solid.triangles, &far_bounds).unwrap();
    assert_eq!(far_target.calls, 1);
    assert_eq!(far_target.camera.far, 200.);
}

#[test]
fn sketch_bounds_outside_camera_depth_trigger_depth_fit() {
    let bounds =
        SceneBounds::with_sketch_bounds(None, Some([[-5., -5., -150.], [5., 5., -140.]])).unwrap();
    let mut target = target();
    target.fitted.far = 220.;
    refresh_with_bounds(&mut target, &[], &bounds).unwrap();
    assert_eq!(target.calls, 1);
    assert_eq!(target.camera.far, 220.);
}

#[test]
fn perspective_datum_crossing_eye_with_near_corner_does_not_fail_depth_check() {
    // Eye at z=20 looking toward z=0 with near=1.0:
    // z=25 -> depth=-5 (behind eye), z=19.5 -> depth=0.5 in (0, near], z=-10 -> depth=30.
    let plane = ViewportDatumPlane {
        corners: [
            [-10., -10., 25.],
            [10., -10., 19.5],
            [10., 10., -10.],
            [-10., 10., -10.],
        ],
        fill: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 0.5,
        },
        border: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 1.,
        },
    };
    let bounds = SceneBounds::with_datums(None, &[plane], &[]).unwrap();
    let mut target = target();
    target.camera.perspective = true;
    target.failure = true;
    refresh_with_bounds(&mut target, &[], &bounds).unwrap();
    assert_eq!(target.calls, 0);
}

#[test]
fn perspective_datum_crossing_eye_with_near_and_far_corners_fits_far_cleanly() {
    // z=25 -> behind eye, z=19.5 -> depth=0.5 in (0, near], z=-120 -> far-clipped (> 100).
    let plane = ViewportDatumPlane {
        corners: [
            [-10., -10., 25.],
            [10., -10., 19.5],
            [10., 10., -120.],
            [-10., 10., -120.],
        ],
        fill: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 0.5,
        },
        border: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 1.,
        },
    };
    let bounds = SceneBounds::with_datums(None, &[plane], &[]).unwrap();
    let mut target = target();
    target.camera.perspective = true;
    target.fitted.perspective = true;
    // Perspective z_fit_all clamps near above 0.5, so the near corner stays in (0, near].
    target.fitted.near = 0.8;
    target.fitted.far = 200.;
    refresh_with_bounds(&mut target, &[], &bounds).unwrap();
    assert_eq!(target.calls, 1);
    assert_eq!(target.camera.far, 200.);
}

#[test]
fn perspective_sketch_crossing_eye_with_near_corner_does_not_fail_depth_check() {
    // Sketch AABB spanning z=19.5 (depth=0.5 in (0, near]) to z=25 (depth=-5 behind eye).
    let bounds =
        SceneBounds::with_sketch_bounds(None, Some([[-5., -5., 19.5], [5., 5., 25.]])).unwrap();
    let mut target = target();
    target.camera.perspective = true;
    target.failure = true;
    refresh_with_bounds(&mut target, &[], &bounds).unwrap();
    assert_eq!(target.calls, 0);
}

#[test]
fn perspective_datum_behind_eye_still_triggers_depth_fit_for_near_visible_sketch() {
    // Datum plane crosses behind eye (z=25 -> depth=-5) while sketch lies strictly in front
    // of the eye and inside (0, near=1.0] (z in 19.4..=19.5 -> depth 0.5..=0.6).
    let behind_eye_plane = ViewportDatumPlane {
        corners: [
            [-10., -10., 25.],
            [10., -10., 19.8],
            [10., 10., -10.],
            [-10., 10., -10.],
        ],
        fill: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 0.5,
        },
        border: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 1.,
        },
    };
    let with_datum = SceneBounds::with_datums(None, &[behind_eye_plane], &[]);
    let bounds =
        SceneBounds::with_sketch_bounds(with_datum, Some([[-5., -5., 19.4], [5., 5., 19.5]]))
            .unwrap();
    let mut target = target();
    target.camera.perspective = true;
    target.fitted.perspective = true;
    // Unclip the sketch (depth 0.5..=0.6 > 0.25) while datum corner at z=19.8 stays in (0, near].
    target.fitted.near = 0.25;
    assert_eq!(
        geometry_needs_depth_fit(
            &[],
            &bounds.datum_points,
            &bounds.sketch_points,
            target.camera
        ),
        Ok(true)
    );
    refresh_with_bounds(&mut target, &[], &bounds).unwrap();
    assert_eq!(target.calls, 1);
    assert_eq!(target.camera.near, 0.25);
}
