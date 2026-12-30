// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for viewport zoom, F6, ViewCube Top, and F5 in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{finish_3d_sketch, sketch3d_count, start_3d_sketch};
use crate::steps::sketch3d::shared_live::CHANGE_TIME;
use crate::wait::wait_for;
use crate::{steps::sketch3d::shared_live::add_line_3d, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::wire::CameraView;

/// Relative change below which two live camera readings count as the same view
/// (tol: wire round trip of f64 camera frames; zoom steps change the extent by >10%).
const CAMERA_SAME_REL_TOL: f64 = 1e-6;

fn current_camera(world: &BddWorld) -> CameraView {
    world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera")
}

/// Capture the live camera before a navigation input so a later step can compare.
fn record_camera_before_navigation(world: &mut BddWorld) {
    let cam = current_camera(world);
    world.shell.cameras_before_navigation.push(cam);
}

/// Camera captured `back` navigation inputs ago (1 = before the latest input).
fn camera_before_navigation(world: &BddWorld, back: usize) -> CameraView {
    let history = &world.shell.cameras_before_navigation;
    history
        .len()
        .checked_sub(back)
        .and_then(|i| history.get(i))
        .cloned()
        .unwrap_or_else(|| {
            panic!(
                "expected a camera captured {back} navigation input(s) ago, have {} captures",
                history.len()
            )
        })
}

/// Visible view height at the target. The host reports `fov = 2·atan(scale / 2 / distance)`
/// for both projections, so this recovers the view scale the wheel zoom changes.
fn visible_view_height(cam: &CameraView) -> f64 {
    2.0 * eye_target_distance(cam) * (cam.fov * 0.5).tan()
}

fn eye_target_distance(cam: &CameraView) -> f64 {
    let d = eye_offset(cam);
    d[0].hypot(d[1]).hypot(d[2])
}

fn eye_offset(cam: &CameraView) -> [f64; 3] {
    [
        cam.eye.x - cam.target.x,
        cam.eye.y - cam.target.y,
        cam.eye.z - cam.target.z,
    ]
}

/// Unit direction from the target to the eye; the view orientation independent of zoom.
fn view_direction(cam: &CameraView) -> [f64; 3] {
    let len = eye_target_distance(cam);
    assert!(len > 0.0, "camera eye coincides with target: {cam:?}");
    eye_offset(cam).map(|c| c / len)
}

fn same_direction(a: [f64; 3], b: [f64; 3]) -> bool {
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    1.0 - dot <= CAMERA_SAME_REL_TOL
}

fn assert_view_height_changed(world: &BddWorld, larger_geometry: bool) {
    let before = visible_view_height(&camera_before_navigation(world, 1));
    let after = visible_view_height(&current_camera(world));
    let shrank = after < before * (1.0 - CAMERA_SAME_REL_TOL);
    let grew = after > before * (1.0 + CAMERA_SAME_REL_TOL);
    let ok = if larger_geometry { shrank } else { grew };
    assert!(
        ok,
        "expected the visible view height to {} (geometry appears {}), got {before} -> {after}",
        if larger_geometry { "shrink" } else { "grow" },
        if larger_geometry { "larger" } else { "smaller" },
    );
}

#[given("the user creates and edits 3D Sketch1 and adds a visible straight line")]
fn given_edit_sketch1_add_line(world: &mut BddWorld) {
    let sid = start_3d_sketch(world, "3D Sketch1");
    add_line_3d(world, sid, [-2.0, 0.0, 0.0], [2.0, 0.0, 0.0], false);
}

#[given("the user finishes 3D Sketch1 and leaves its geometry visible")]
fn given_finish_sketch1_visible(world: &mut BddWorld) {
    finish_3d_sketch(world);
}

#[given("no sketch tool is active")]
#[given("no sketch tool is placing geometry")]
fn given_no_sketch_tool_active(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_command_idle(world);
}

#[when("the user scrolls downward at an empty viewport point beside the model")]
fn when_scroll_down_empty(world: &mut BddWorld) {
    record_camera_before_navigation(world);
    let win = world.shell.os_window.clone().expect("live OS window");
    let [cx, cy] = win.center();
    world
        .scroll_at(cx + 80, cy, -3)
        .expect("scroll downward in viewport");
}

#[then("the visible model geometry appears larger")]
#[then("the visible solid and sketch geometry appear larger")]
fn then_geometry_appears_larger(world: &mut BddWorld) {
    assert_view_height_changed(world, true);
}

#[then("the visible model geometry appears smaller")]
#[then("the visible geometry appears smaller")]
fn then_geometry_appears_smaller(world: &mut BddWorld) {
    assert_view_height_changed(world, false);
}

/// The wheel zoom is anchored at the off-centre pointer, so the view target must move;
/// a zoom about the view centre would leave the model at the same screen position.
#[then("the model changes screen position relative to the pointer point")]
fn then_model_moves_relative_to_pointer(world: &mut BddWorld) {
    let before = camera_before_navigation(world, 1);
    let after = current_camera(world);
    let moved = [
        after.target.x - before.target.x,
        after.target.y - before.target.y,
        after.target.z - before.target.z,
    ];
    let shift = moved[0].hypot(moved[1]).hypot(moved[2]);
    assert!(
        shift > visible_view_height(&before) * CAMERA_SAME_REL_TOL,
        "expected the pointer-anchored zoom to move the view target, got {before:?} -> {after:?}"
    );
}

/// Home View (F6) looks from the +X,+Y,+Z octant with +Y up (Go scene/camera.go Home).
#[then("the viewport returns to a fitted overview")]
fn then_viewport_returns_to_home_overview(world: &mut BddWorld) {
    let cam = current_camera(world);
    let home = [1.0 / 3.0_f64.sqrt(); 3];
    assert!(
        same_direction(view_direction(&cam), home),
        "expected the Home view direction {home:?}, got camera {cam:?}"
    );
    let up = [cam.up.x, cam.up.y, cam.up.z];
    let up_len = up[0].hypot(up[1]).hypot(up[2]);
    assert!(
        same_direction(up.map(|c| c / up_len), [0.0, 1.0, 0.0]),
        "expected +Y up in the Home view, got camera {cam:?}"
    );
}

/// F5 must bring back the orientation captured before the ViewCube click (two navigation
/// inputs ago: the ViewCube click, then F5 itself).
#[then("the previous viewport orientation is restored")]
fn then_previous_orientation_restored(world: &mut BddWorld) {
    let expected = camera_before_navigation(world, 2);
    let cam = current_camera(world);
    assert!(
        same_direction(view_direction(&cam), view_direction(&expected)),
        "expected the orientation before the ViewCube click {expected:?}, got {cam:?}"
    );
}

#[then("the solid and sketch geometry remain visible")]
fn then_solid_and_sketch_remain_visible(world: &mut BddWorld) {
    assert!(sketch3d_count(world) >= 1, "expected 3D sketch visible");
}

#[when("the user scrolls upward over the viewport")]
fn when_scroll_up(world: &mut BddWorld) {
    record_camera_before_navigation(world);
    let win = world.shell.os_window.clone().expect("live OS window");
    let [cx, cy] = win.center();
    world
        .scroll_at(cx, cy, 3)
        .expect("scroll upward in viewport");
}

#[when("the user presses F6")]
fn when_press_f6(world: &mut BddWorld) {
    record_camera_before_navigation(world);
    world.tap_key("F6").expect("press F6 for Home View");
}

#[when("the user clicks the Top face of the ViewCube")]
fn when_click_viewcube_top(world: &mut BddWorld) {
    record_camera_before_navigation(world);
    world.click_widget("TOP").expect("click ViewCube TOP face");
}

/// Maximum lateral component of the unit target-to-eye vector for a Top (+Y) view
/// (tol: angular alignment of the ViewCube Top orientation).
const TOP_VIEW_LATERAL_TOL: f64 = 1e-3;

fn is_top_view(cam: &CameraView) -> bool {
    let dir = view_direction(cam);
    dir[1] > 0.0 && dir[0].hypot(dir[2]) <= TOP_VIEW_LATERAL_TOL
}

#[then("the viewport changes to a top view")]
#[then("the ViewCube indicates TOP")]
#[then("the solid appears in its top projection")]
fn then_top_view(world: &mut BddWorld) {
    // The view turns in some frames.
    let turned = wait_for(CHANGE_TIME, || {
        Some(current_camera(world)).filter(is_top_view)
    });
    let cam = turned.unwrap_or_else(|| current_camera(world));
    assert!(
        is_top_view(&cam),
        "expected top-view camera orientation (eye.y > target.y with lateral offset near 0), got eye={:?} target={:?}",
        cam.eye,
        cam.target
    );
}

#[when("the user presses F5")]
fn when_press_f5(world: &mut BddWorld) {
    record_camera_before_navigation(world);
    world.tap_key("F5").expect("press F5 for Previous View");
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::{Point, Vector};

    fn pt(xyz: [f64; 3]) -> Point {
        Point {
            x: xyz[0],
            y: xyz[1],
            z: xyz[2],
        }
    }

    fn camera(eye: [f64; 3], fov: f64) -> CameraView {
        CameraView {
            eye: pt(eye),
            target: pt([0.0, 0.0, 0.0]),
            up: Vector {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            fov,
            ..Default::default()
        }
    }

    #[test]
    fn is_top_view_accepts_plus_y_and_rejects_front_bottom_and_home() {
        assert!(is_top_view(&camera([0.0, 100.0, 0.0], 0.5)));
        assert!(!is_top_view(&camera([0.0, -100.0, 0.0], 0.5)));
        assert!(!is_top_view(&camera([0.0, 0.0, 100.0], 0.5)));
        assert!(!is_top_view(&camera([60.0, 60.0, 60.0], 0.5)));
    }

    #[test]
    fn visible_view_height_recovers_the_host_scale() {
        let scale = 40.0_f64;
        let dist = 100.0_f64;
        let fov = 2.0 * (scale / 2.0 / dist).atan();
        let height = visible_view_height(&camera([0.0, 0.0, dist], fov));
        assert!((height - scale).abs() < 1e-9, "got {height}");
    }

    #[test]
    fn view_direction_is_unit_and_same_direction_ignores_zoom() {
        let near = view_direction(&camera([1.0, 1.0, 1.0], 0.5));
        let far = view_direction(&camera([5.0, 5.0, 5.0], 0.5));
        assert!(same_direction(near, far));
        assert!(!same_direction(near, [0.0, 1.0, 0.0]));
    }
}
