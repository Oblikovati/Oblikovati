// SPDX-License-Identifier: GPL-2.0-only
//! Workspace layout & viewport helpers delegating shared operations to
//! [`crate::steps::shell::shared`].

pub(crate) use crate::steps::shell::live_controls;
pub(crate) use crate::steps::shell::shared::{
    assert_a11y_active, assert_camera_valid, assert_table_in_a11y, click_control, ensure_live_part,
    open_fixture_live as open_fixture, right_click_control, tap_live_key,
};
use crate::world::BddWorld;
use oblikovati_api::{
    types::{
        BACK_VIEW_ORIENTATION, BOTTOM_VIEW_ORIENTATION, FRONT_VIEW_ORIENTATION,
        ISO_TOP_RIGHT_VIEW_ORIENTATION, LEFT_VIEW_ORIENTATION, RIGHT_VIEW_ORIENTATION,
        TOP_VIEW_ORIENTATION, ViewOrientationTypeEnum,
    },
    wire::{
        ClickViewportArgs, ObjectVisibilityView, ScrollViewportArgs, SetObjectVisibilityArgs,
        SetOrientationArgs,
    },
};

pub(crate) fn set_all_object_visibility(world: &BddWorld, visible: bool) {
    let visibility = ObjectVisibilityView {
        work_planes: visible,
        work_axes: visible,
        work_points: visible,
        sketches: visible,
    };
    write_object_visibility(world, visibility);
}

/// Read the live object visibility through `ui.getObjectVisibility`.
pub(crate) fn read_object_visibility(world: &BddWorld) -> ObjectVisibilityView {
    world
        .client()
        .expect("wire client")
        .ui()
        .object_visibility()
        .expect("ui.getObjectVisibility should succeed")
}

fn write_object_visibility(world: &BddWorld, visibility: ObjectVisibilityView) {
    world
        .client()
        .expect("wire client")
        .ui()
        .set_object_visibility(&SetObjectVisibilityArgs { visibility })
        .expect("ui.setObjectVisibility should succeed");
}

/// Set the All Workfeatures master: it drives work planes, axes, and points only;
/// sketches are an independent category and keep their state.
pub(crate) fn set_work_feature_master(world: &mut BddWorld, visible: bool) {
    let mut visibility = read_object_visibility(world);
    world.shell.object_visibility_before_toggle = Some(visibility.clone());
    visibility.work_planes = visible;
    visibility.work_axes = visible;
    visibility.work_points = visible;
    write_object_visibility(world, visibility);
}

/// Uncheck only the Origin Planes category (work planes on the wire).
pub(crate) fn uncheck_origin_planes(world: &mut BddWorld) {
    let mut visibility = read_object_visibility(world);
    world.shell.object_visibility_before_toggle = Some(visibility.clone());
    visibility.work_planes = false;
    write_object_visibility(world, visibility);
}

/// Assert every work-feature category the master drives has the expected state.
pub(crate) fn assert_work_features_visible(world: &BddWorld, expected: bool) {
    let vis = read_object_visibility(world);
    let actual = [vis.work_planes, vis.work_axes, vis.work_points];
    assert_eq!(
        actual, [expected; 3],
        "expected work planes/axes/points visible={expected}, got {vis:?}"
    );
}

/// Assert the sketch category kept the state observed before the last toggle.
pub(crate) fn assert_sketch_visibility_unchanged(world: &BddWorld) {
    let before = world
        .shell
        .object_visibility_before_toggle
        .as_ref()
        .expect("a checklist toggle must record the prior object visibility");
    let now = read_object_visibility(world);
    assert_eq!(
        now.sketches, before.sketches,
        "expected sketches visibility {} to stay unchanged, got {now:?}",
        before.sketches
    );
}

/// Assert the live main window reports a non-empty frame through `windows.listFrames`.
pub(crate) fn assert_live_window_frame(world: &BddWorld) {
    let frames = world
        .client()
        .expect("wire client")
        .windows()
        .frames()
        .expect("windows.listFrames should succeed")
        .frames
        .unwrap_or_default();
    assert!(
        frames.first().is_some_and(|f| f.width > 0),
        "expected a live window frame with width > 0, got {frames:?}"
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

/// Right-click the ViewCube above (or below) the Navigation Bar to open its context menu.
pub(crate) fn open_orientation_menu(world: &mut BddWorld) {
    let pos = if let Some(cube) = live_controls::nodes(world)
        .into_iter()
        .find(|n| n.name == "ViewCube" && n.bounds.is_some())
    {
        live_controls::center(&cube)
    } else {
        let nav = live_controls::await_control(world, "button", "Navigation Wheel");
        let [bx, by, bw, _bh] = nav.bounds.expect("Navigation Wheel bounds");
        let cx = bx + bw / 2;
        if by > 240 {
            [cx, by - 55]
        } else {
            [cx, by + 220]
        }
    };
    world
        .right_click_at(pos)
        .expect("right-click orientation control");
    let _ = live_controls::await_menu_row(world, "Options");
}

pub(crate) fn open_orientation_options(world: &mut BddWorld) {
    if live_controls::control(world, "list item", "On-screen Position").is_ok() {
        return;
    }
    open_orientation_menu(world);
    live_controls::click_menu_row(world, "Options");
    let _ = live_controls::await_control(world, "list item", "On-screen Position");
}

pub(crate) fn choose_orientation_combo(world: &mut BddWorld, combo: &str, item: &str) {
    live_controls::click(world, "list item", combo);
    live_controls::click_menu_row(world, item);
}

pub(crate) fn confirm_orientation_options(world: &mut BddWorld) {
    live_controls::click(world, "button", "OK");
    live_controls::await_absent(world, "list item", "On-screen Position");
}

pub(crate) fn cancel_orientation_options(world: &mut BddWorld) {
    live_controls::click(world, "button", "Cancel");
    live_controls::await_absent(world, "list item", "On-screen Position");
}

pub(crate) fn orientation_from_text(text: &str) -> ViewOrientationTypeEnum {
    let lower = text.to_ascii_lowercase();
    for (needle, orient) in [
        ("top", TOP_VIEW_ORIENTATION),
        ("bottom", BOTTOM_VIEW_ORIENTATION),
        ("left", LEFT_VIEW_ORIENTATION),
        ("right", RIGHT_VIEW_ORIENTATION),
        ("back", BACK_VIEW_ORIENTATION),
        ("front", FRONT_VIEW_ORIENTATION),
    ] {
        if lower.contains(needle) {
            return orient;
        }
    }
    ISO_TOP_RIGHT_VIEW_ORIENTATION
}

pub(crate) fn viewport_center_point(world: &BddWorld) -> [i16; 2] {
    let [wx, wy, ww, wh] = world
        .window_bounds()
        .or_else(|_| {
            world
                .shell
                .os_window
                .as_ref()
                .map(|w| w.bounds)
                .ok_or_else(|| "no window bounds".to_owned())
        })
        .expect("live window bounds");
    let left_offset = (ww / 5).min(280);
    let top_offset = 160_i16.min(wh / 3);
    [
        wx + left_offset + (ww - left_offset) / 2,
        wy + top_offset + (wh - top_offset - 28) / 2,
    ]
}

pub(crate) fn scroll_viewport_center(world: &mut BddWorld, dy: f64) {
    let [wx, wy, _, _] = world
        .window_bounds()
        .or_else(|_| {
            world
                .shell
                .os_window
                .as_ref()
                .map(|w| w.bounds)
                .ok_or_else(|| "no window bounds".to_owned())
        })
        .expect("live window bounds");
    let [cx, cy] = viewport_center_point(world);
    let _ = world.hover_at([cx, cy]);
    world
        .client()
        .expect("wire client")
        .view()
        .scroll(&ScrollViewportArgs {
            dy,
            x: f64::from(cx - wx),
            y: f64::from(cy - wy),
            ..Default::default()
        })
        .expect("viewport.scroll should succeed");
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

pub(crate) fn assert_regions_share_vertical_borders(world: &BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let (ribbon, status) = find_ribbon_and_status_bounds(&nodes);
    assert!(
        ribbon[3] >= 16 && status[3] >= 12 && status[1] > ribbon[1] + ribbon[3],
        "expected non-overlapping Ribbon {ribbon:?} above StatusBar {status:?}"
    );
    for item in browser_item_bounds(&nodes) {
        assert!(
            item[1] >= ribbon[1] + ribbon[3] - 4 && item[1] + item[3] <= status[1] + 4,
            "browser item {item:?} must sit cleanly between Ribbon {ribbon:?} and StatusBar {status:?}"
        );
    }
}

pub(crate) fn assert_controls_contained_within_regions(world: &BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let (ribbon, _) = find_ribbon_and_status_bounds(&nodes);
    let inside = ribbon_button_bounds(&nodes, ribbon);
    for ctrl in &inside {
        assert!(
            ctrl[0] >= ribbon[0] - 2 && ctrl[0] + ctrl[2] <= ribbon[0] + ribbon[2] + 2,
            "ribbon control {ctrl:?} exceeded ribbon horizontal border {ribbon:?}"
        );
    }
}

pub(crate) fn assert_no_extra_shell_outer_margin(world: &BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let (ribbon, status) = find_ribbon_and_status_bounds(&nodes);
    let frame = world.window_bounds().expect("main window").map(i32::from);
    assert!(
        (ribbon[0] - frame[0]).abs() <= 8
            && ((frame[1] + frame[3]) - (status[1] + status[3])).abs() <= 12,
        "expected zero stray outer shell margin: frame={frame:?}, ribbon={ribbon:?}, status={status:?}"
    );
}

fn find_ribbon_and_status_bounds(nodes: &[crate::a11y::A11yNode]) -> ([i32; 4], [i32; 4]) {
    assert!(
        !nodes.is_empty(),
        "expected non-empty AccessKit widget tree"
    );
    // Absent nodes fail the step: invented default bounds made the layout
    // checks pass without a ribbon or status bar (PR #4375 review).
    let ribbon = nodes
        .iter()
        .find(|n| n.name.eq_ignore_ascii_case("Ribbon"))
        .and_then(|n| n.bounds.map(|b| b.map(i32::from)))
        .expect("expected a \"Ribbon\" node with bounds in the AccessKit tree");
    let status = nodes
        .iter()
        .find(|n| n.role.to_ascii_lowercase().contains("status"))
        .and_then(|n| n.bounds.map(|b| b.map(i32::from)))
        .expect("expected a status-bar node with bounds in the AccessKit tree");
    (ribbon, status)
}

fn browser_item_bounds(nodes: &[crate::a11y::A11yNode]) -> Vec<[i32; 4]> {
    nodes
        .iter()
        .filter(|n| n.role.to_ascii_lowercase().contains("tree"))
        .filter_map(|n| n.bounds.map(|b| b.map(i32::from)))
        .filter(|b| b[2] > 0 && b[3] > 0)
        .collect()
}

fn ribbon_button_bounds(nodes: &[crate::a11y::A11yNode], ribbon: [i32; 4]) -> Vec<[i32; 4]> {
    nodes
        .iter()
        .filter(|n| n.role.to_ascii_lowercase().contains("button"))
        .filter_map(|n| n.bounds.map(|b| b.map(i32::from)))
        .filter(|b| {
            b[2] > 0 && b[3] > 0 && b[1] >= ribbon[1] && b[1] + b[3] <= ribbon[1] + ribbon[3] + 2
        })
        .collect()
}
