// SPDX-License-Identifier: GPL-2.0-only
//! Live wire camera delta and pose verification helpers for viewport BDD steps (#4429).

use crate::steps::shell::live_controls;
use crate::world::BddWorld;
use oblikovati_api::wire::CameraView;

fn camera_distance(cam: &CameraView) -> f64 {
    let dx = cam.eye.x - cam.target.x;
    let dy = cam.eye.y - cam.target.y;
    let dz = cam.eye.z - cam.target.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn vec3_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn camera_unit_dir(cam: &CameraView) -> [f64; 3] {
    let dist = camera_distance(cam);
    assert!(
        dist.is_finite() && dist > 1e-6,
        "view.getCamera: expected finite positive distance, got {dist}"
    );
    [
        (cam.eye.x - cam.target.x) / dist,
        (cam.eye.y - cam.target.y) / dist,
        (cam.eye.z - cam.target.z) / dist,
    ]
}

fn camera_unit_up(cam: &CameraView) -> [f64; 3] {
    let dir = camera_unit_dir(cam);
    let raw = [cam.up.x, cam.up.y, cam.up.z];
    let proj = vec3_dot(raw, dir);
    let perp = [
        raw[0] - proj * dir[0],
        raw[1] - proj * dir[1],
        raw[2] - proj * dir[2],
    ];
    let len = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
    assert!(
        len.is_finite() && len > 1e-6,
        "view.getCamera: expected finite positive screen-up length, got {len}"
    );
    [perp[0] / len, perp[1] / len, perp[2] / len]
}

/// Assert the camera eye-to-target distance increased relative to the recorded pre-input camera.
pub(crate) fn camera_zoomed_out(world: &BddWorld) {
    let before = world
        .shell
        .cameras_before_navigation
        .last()
        .expect("camera before zoom must be recorded")
        .clone();
    let before_dist = camera_distance(&before);
    live_controls::eventually("view.getCamera zoom-out", || {
        let now = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .view()
            .camera()
            .map_err(|e| format!("view.getCamera: {e:?}"))?;
        let now_dist = camera_distance(&now);
        if now_dist.is_finite() && now_dist > before_dist + 1e-6 {
            Ok(())
        } else {
            Err(format!(
                "view.getCamera: expected zoom-out distance > {before_dist}, got {now_dist}"
            ))
        }
    });
}

/// Assert the camera eye-to-target distance stayed unchanged (ignoring orientation change).
pub(crate) fn camera_distance_only_unchanged(world: &BddWorld) {
    let before = world
        .shell
        .cameras_before_navigation
        .last()
        .expect("camera before orientation change must be recorded")
        .clone();
    let before_dist = camera_distance(&before);
    let now = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    let now_dist = camera_distance(&now);
    let tol = before_dist * 0.05 + 1e-3;
    assert!(
        (now_dist - before_dist).abs() <= tol,
        "view.getCamera: expected unchanged distance ~{before_dist}, got {now_dist}"
    );
}

/// Assert the camera eye-to-target distance and viewing direction stayed unchanged since the last record.
pub(crate) fn camera_distance_unchanged(world: &BddWorld) {
    let before = world
        .shell
        .cameras_before_navigation
        .last()
        .expect("camera before action must be recorded")
        .clone();
    let before_dist = camera_distance(&before);
    let before_dir = camera_unit_dir(&before);
    let now = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    let now_dist = camera_distance(&now);
    let now_dir = camera_unit_dir(&now);
    let tol = before_dist * 1e-3 + 1e-4;
    assert!(
        (now_dist - before_dist).abs() <= tol && vec3_dot(before_dir, now_dir) > 1.0 - 1e-3,
        "view.getCamera: expected unchanged distance/view, before=({before_dist}, {before_dir:?}) now=({now_dist}, {now_dir:?})"
    );
}

/// Assert the camera viewing direction OR screen-up vector changed relative to the last recorded camera.
pub(crate) fn camera_pose_changed(world: &BddWorld) {
    let before = world
        .shell
        .cameras_before_navigation
        .last()
        .expect("camera before rotation must be recorded")
        .clone();
    let dir_a = camera_unit_dir(&before);
    let up_a = camera_unit_up(&before);
    live_controls::eventually("view.getCamera pose change", || {
        let now = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .view()
            .camera()
            .map_err(|e| format!("view.getCamera: {e:?}"))?;
        let dir_b = camera_unit_dir(&now);
        let up_b = camera_unit_up(&now);
        if vec3_dot(dir_a, dir_b) < 1.0 - 1e-4 || vec3_dot(up_a, up_b) < 1.0 - 1e-4 {
            Ok(())
        } else {
            Err(format!(
                "view.getCamera: expected camera pose to change, before=({dir_a:?}, {up_a:?}) now=({dir_b:?}, {up_b:?})"
            ))
        }
    });
}

/// Assert the camera viewing direction or screen-up vector still differs from the first recorded camera.
pub(crate) fn camera_pose_differs_from_initial(world: &BddWorld) {
    let initial = world
        .shell
        .cameras_before_navigation
        .first()
        .expect("initial camera must be recorded")
        .clone();
    let dir_a = camera_unit_dir(&initial);
    let up_a = camera_unit_up(&initial);
    let now = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    let dir_b = camera_unit_dir(&now);
    let up_b = camera_unit_up(&now);
    assert!(
        vec3_dot(dir_a, dir_b) < 1.0 - 1e-4 || vec3_dot(up_a, up_b) < 1.0 - 1e-4,
        "view.getCamera: expected camera pose to remain changed from initial=({dir_a:?}, {up_a:?}), got ({dir_b:?}, {up_b:?})"
    );
}

/// Assert the camera viewing direction and screen-up vector returned to the first recorded camera.
pub(crate) fn camera_pose_restored_to_initial(world: &BddWorld) {
    let initial = world
        .shell
        .cameras_before_navigation
        .first()
        .expect("initial camera must be recorded")
        .clone();
    let dir_a = camera_unit_dir(&initial);
    let up_a = camera_unit_up(&initial);
    live_controls::eventually("view.getCamera pose restored", || {
        let now = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .view()
            .camera()
            .map_err(|e| format!("view.getCamera: {e:?}"))?;
        let dir_b = camera_unit_dir(&now);
        let up_b = camera_unit_up(&now);
        if vec3_dot(dir_a, dir_b) > 1.0 - 1e-3 && vec3_dot(up_a, up_b) > 1.0 - 1e-3 {
            Ok(())
        } else {
            Err(format!(
                "view.getCamera: expected camera pose restored to initial=({dir_a:?}, {up_a:?}), got ({dir_b:?}, {up_b:?})"
            ))
        }
    });
}

/// Assert the camera viewing direction is oblique (all three world axes significantly visible).
pub(crate) fn camera_is_oblique(world: &BddWorld) {
    live_controls::eventually("view.getCamera oblique", || {
        let now = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .view()
            .camera()
            .map_err(|e| format!("view.getCamera: {e:?}"))?;
        let d = camera_unit_dir(&now);
        if d[0].abs() > 0.2 && d[1].abs() > 0.2 && d[2].abs() > 0.2 {
            Ok(())
        } else {
            Err(format!(
                "view.getCamera: expected oblique direction, got {d:?}"
            ))
        }
    });
}

/// Assert the camera screen-up vector is rotated ~90 degrees from world +Y.
pub(crate) fn camera_up_rolled_quarter_turn(world: &BddWorld) {
    live_controls::eventually("view.getCamera rolled 90 deg", || {
        let now = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .view()
            .camera()
            .map_err(|e| format!("view.getCamera: {e:?}"))?;
        let up = camera_unit_up(&now);
        if up[1].abs() < 0.2 && (up[0].abs() > 0.8 || up[2].abs() > 0.8) {
            Ok(())
        } else {
            Err(format!(
                "view.getCamera: expected rolled screen-up (~90 deg), got {up:?}"
            ))
        }
    });
}

/// Assert the camera screen-up vector is upright (aligned with world +Y).
pub(crate) fn camera_up_upright(world: &BddWorld) {
    live_controls::eventually("view.getCamera upright", || {
        let now = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .view()
            .camera()
            .map_err(|e| format!("view.getCamera: {e:?}"))?;
        let up = camera_unit_up(&now);
        if up[1] > 0.8 {
            Ok(())
        } else {
            Err(format!(
                "view.getCamera: expected upright screen-up (+Y), got {up:?}"
            ))
        }
    });
}

/// Assert the camera projection differs from `forbidden`.
pub(crate) fn camera_projection_not(
    world: &BddWorld,
    forbidden: oblikovati_api::types::ProjectionTypeEnum,
) {
    live_controls::eventually("view.getCamera projection changed", || {
        let now = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .view()
            .camera()
            .map_err(|e| format!("view.getCamera: {e:?}"))?;
        if now.projection != forbidden {
            Ok(())
        } else {
            Err(format!(
                "view.getCamera: expected projection != {forbidden:?}, got {:?}",
                now.projection
            ))
        }
    });
}
