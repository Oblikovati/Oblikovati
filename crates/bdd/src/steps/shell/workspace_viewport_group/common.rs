// SPDX-License-Identifier: GPL-2.0-only
//! Workspace layout & viewport helpers delegating shared operations to
//! [`crate::steps::shell::shared`].

pub(crate) use crate::steps::shell::shared::{
    assert_a11y_absent, assert_a11y_active, assert_a11y_contains, assert_camera_valid,
    assert_table_in_a11y, click_control, ensure_live_part, open_fixture_live as open_fixture,
    right_click_control, tap_live_key, type_live_text,
};
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    types::{
        BACK_VIEW_ORIENTATION, BOTTOM_VIEW_ORIENTATION, FRONT_VIEW_ORIENTATION,
        ISO_TOP_RIGHT_VIEW_ORIENTATION, LEFT_VIEW_ORIENTATION, RIGHT_VIEW_ORIENTATION,
        TOP_VIEW_ORIENTATION, ViewOrientationTypeEnum,
    },
    wire::{
        ClickViewportArgs, ObjectVisibilityView, ScrollViewportArgs, SetObjectVisibilityArgs,
        SetOrientationArgs, SetWorkspaceLayoutArgs,
    },
};

pub(crate) fn set_all_object_visibility(world: &BddWorld, visible: bool) {
    let visibility = ObjectVisibilityView {
        work_planes: visible,
        work_axes: visible,
        work_points: visible,
        sketches: visible,
    };
    world
        .client()
        .expect("wire client")
        .ui()
        .set_object_visibility(&SetObjectVisibilityArgs { visibility })
        .expect("ui.setObjectVisibility should succeed");
}

pub(crate) fn toggle_object_visibility_master(world: &BddWorld) {
    let current = world
        .client()
        .expect("wire client")
        .ui()
        .object_visibility()
        .expect("ui.getObjectVisibility should succeed");
    let next = !(current.work_planes && current.work_axes && current.work_points);
    set_all_object_visibility(world, next);
}

pub(crate) fn assert_object_visibility_readable(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let first = client
        .ui()
        .object_visibility()
        .expect("ui.getObjectVisibility should succeed");
    let second = client
        .ui()
        .object_visibility()
        .expect("second ui.getObjectVisibility should succeed");
    assert_eq!(
        (
            first.work_planes,
            first.work_axes,
            first.work_points,
            first.sketches,
        ),
        (
            second.work_planes,
            second.work_axes,
            second.work_points,
            second.sketches,
        ),
        "expected deterministic object visibility snapshot"
    );
}

pub(crate) fn set_view_orientation(world: &BddWorld, orientation: ViewOrientationTypeEnum) {
    world
        .client()
        .expect("wire client")
        .view()
        .set_orientation(&SetOrientationArgs {
            document: 0,
            orientation,
            fit: true,
        })
        .expect("view.setOrientation should succeed");
}

pub(crate) fn orientation_from_text(text: &str) -> ViewOrientationTypeEnum {
    let lower = text.to_ascii_lowercase();
    if lower.contains("top") {
        return TOP_VIEW_ORIENTATION;
    }
    if lower.contains("bottom") {
        return BOTTOM_VIEW_ORIENTATION;
    }
    if lower.contains("left") {
        return LEFT_VIEW_ORIENTATION;
    }
    if lower.contains("right") {
        return RIGHT_VIEW_ORIENTATION;
    }
    if lower.contains("back") {
        return BACK_VIEW_ORIENTATION;
    }
    if lower.contains("front") {
        return FRONT_VIEW_ORIENTATION;
    }
    ISO_TOP_RIGHT_VIEW_ORIENTATION
}

pub(crate) fn click_viewport(world: &BddWorld, x: f64, y: f64) {
    world
        .client()
        .expect("wire client")
        .view()
        .click(&ClickViewportArgs {
            x,
            y,
            button: "left".into(),
            ..Default::default()
        })
        .expect("viewport.click should succeed");
}

pub(crate) fn scroll_viewport(world: &BddWorld, dy: f64) {
    world
        .client()
        .expect("wire client")
        .view()
        .scroll(&ScrollViewportArgs {
            dy,
            x: 320.0,
            y: 240.0,
            ..Default::default()
        })
        .expect("viewport.scroll should succeed");
}

pub(crate) fn assert_display_mode_valid(world: &BddWorld) {
    let mode = world
        .client()
        .expect("wire client")
        .view()
        .display_mode()
        .expect("view.getDisplayMode should succeed");
    let modes = world
        .client()
        .expect("wire client")
        .view()
        .list_display_modes()
        .expect("view.listDisplayModes should succeed");
    assert!(
        !modes.modes.unwrap_or_default().is_empty(),
        "expected display modes list to be non-empty (active={:?})",
        mode.mode
    );
}

pub(crate) fn assert_bodies_readable(world: &BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list should succeed");
    assert!(
        bodies.bodies.is_some(),
        "expected body.list to return a valid body list"
    );
}

pub(crate) fn assert_workspace_layout_valid(world: &BddWorld) {
    let layout = world
        .client()
        .expect("wire client")
        .ui()
        .workspace_layout()
        .expect("ui.getWorkspaceLayout should succeed");
    let frames = world
        .client()
        .expect("wire client")
        .windows()
        .frames()
        .expect("windows.listFrames should succeed");
    assert!(
        !frames.frames.unwrap_or_default().is_empty() || layout.left_width_px >= 0,
        "expected valid workspace layout and frame list"
    );
}

pub(crate) fn roundtrip_workspace_layout(world: &BddWorld) {
    let layout = world
        .client()
        .expect("wire client")
        .ui()
        .workspace_layout()
        .expect("ui.getWorkspaceLayout should succeed");
    world
        .client()
        .expect("wire client")
        .ui()
        .set_workspace_layout(&SetWorkspaceLayoutArgs { layout })
        .expect("ui.setWorkspaceLayout should succeed");
}
