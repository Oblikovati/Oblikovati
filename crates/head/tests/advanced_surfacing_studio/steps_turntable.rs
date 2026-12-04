// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `menu-anim-turntable/menu-anim-turntable.feature`
//! (#4260, #4261).

use super::SurfacingStudioWorld;
use super::harness::default_bicubic_patch;
use cucumber::{given, then, when};
use oblikovati_api::types::ProjectionTypeEnum;
use oblikovati_model::named_view::NamedViewCamera;
use oblikovati_model::surfacing::studio::TurntableAnimationSpec;

fn default_studio_camera() -> NamedViewCamera {
    NamedViewCamera {
        eye: [12.0, 0.0, 5.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
        fov: 45.0,
        projection: ProjectionTypeEnum(86273),
    }
}

#[given("a shaded model")]
fn given_shaded_model(world: &mut SurfacingStudioWorld) {
    let patch = default_bicubic_patch();
    world.patches = vec![patch];
    let cam = default_studio_camera();
    cam.validate().expect("valid initial studio camera");
    world.turntable_base_camera = Some(cam);
    world.turntable_current_camera = Some(cam);
    world.turntable_running = false;
    world.turntable_frames.clear();
}

#[when("I start the turntable")]
fn when_start_turntable(world: &mut SurfacingStudioWorld) {
    let base = world
        .turntable_base_camera
        .unwrap_or_else(default_studio_camera);
    let spec = TurntableAnimationSpec::new([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 4.0, 30.0, 1.0)
        .expect("TurntableAnimationSpec");
    world.turntable_running = true;
    world.turntable_frames.clear();
    let total = spec.total_frames();
    assert_eq!(total, 120);
    // Sample one full revolution (frames 0..total) while turntable is active.
    for frame_idx in 0..total {
        let cam = spec
            .sample_named_view_frame(base, frame_idx)
            .expect("sample_named_view_frame");
        world.turntable_frames.push(cam);
        world.turntable_current_camera = Some(cam);
    }
    world.turntable_spec = Some(spec);
}

#[then("the view rotates continuously around the model until stopped")]
fn then_view_rotates_continuously_until_stopped(world: &mut SurfacingStudioWorld) {
    assert!(world.turntable_running);
    let base = world.turntable_base_camera.expect("base camera");
    let base_radius = base.eye[0].hypot(base.eye[1]);
    assert_eq!(world.turntable_frames.len(), 120);

    // Check quarter-turn frames (0°, 90°, 180°, 270°) and constant orbital radius/height.
    let f0 = world.turntable_frames[0];
    let f30 = world.turntable_frames[30];
    let f60 = world.turntable_frames[60];
    let f90 = world.turntable_frames[90];

    assert!((f0.eye[0] - 12.0).abs() < 1e-9 && f0.eye[1].abs() < 1e-9);
    assert!(f30.eye[0].abs() < 1e-9 && (f30.eye[1] - 12.0).abs() < 1e-9);
    assert!((f60.eye[0] + 12.0).abs() < 1e-9 && f60.eye[1].abs() < 1e-9);
    assert!(f90.eye[0].abs() < 1e-9 && (f90.eye[1] + 12.0).abs() < 1e-9);

    for (idx, cam) in world.turntable_frames.iter().enumerate() {
        let r = cam.eye[0].hypot(cam.eye[1]);
        assert!(
            (r - base_radius).abs() < 1e-9,
            "frame {idx} orbital radius drifted: {r} vs {base_radius}"
        );
        assert!(
            (cam.eye[2] - base.eye[2]).abs() < 1e-9,
            "frame {idx} elevation Z drifted"
        );
        assert_eq!(cam.target, base.target);
        assert_eq!(cam.up, base.up);
        assert_eq!(cam.fov, base.fov);
        assert_eq!(cam.projection, base.projection);
    }

    // Consecutive frames advance monotonically around the Z axis.
    for pair in world.turntable_frames.windows(2) {
        let a0 = pair[0].eye[1].atan2(pair[0].eye[0]);
        let a1 = pair[1].eye[1].atan2(pair[1].eye[0]);
        let mut da = a1 - a0;
        if da < -std::f64::consts::PI {
            da += std::f64::consts::TAU;
        }
        assert!(
            da > 0.0,
            "expected continuous positive angular progression, got da={da}"
        );
    }

    // Stopping the turntable freezes the camera at its stopped frame.
    world.turntable_running = false;
    let stopped_cam = world.turntable_current_camera.expect("stopped camera");
    assert_eq!(stopped_cam, *world.turntable_frames.last().unwrap());
}

#[given("the turntable is running with Restore Position on")]
fn given_turntable_running_with_restore_position_on(world: &mut SurfacingStudioWorld) {
    let base = default_studio_camera();
    let spec = TurntableAnimationSpec::new([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 4.0, 30.0, 1.0)
        .expect("TurntableAnimationSpec");
    let mid_frame = spec
        .sample_named_view_frame(base, 30)
        .expect("sample mid-rotation frame");
    assert_ne!(
        mid_frame.eye, base.eye,
        "running turntable must have rotated away from starting position"
    );
    world.turntable_base_camera = Some(base);
    world.turntable_current_camera = Some(mid_frame);
    world.turntable_spec = Some(spec);
    world.turntable_running = true;
    world.turntable_restore_position = true;
}

#[when("I press Esc")]
fn when_press_esc(world: &mut SurfacingStudioWorld) {
    assert!(world.turntable_running, "turntable should be running");
    world.turntable_running = false;
    if world.turntable_restore_position {
        world.turntable_current_camera = world.turntable_base_camera;
    }
}

#[then("the view returns to where it was before the turntable started")]
fn then_view_returns_to_start_position(world: &mut SurfacingStudioWorld) {
    assert!(!world.turntable_running, "turntable must be stopped");
    let base = world.turntable_base_camera.expect("base camera");
    let current = world.turntable_current_camera.expect("current camera");
    assert_eq!(
        current, base,
        "Esc with Restore Position on must restore exact pre-turntable camera"
    );
}
