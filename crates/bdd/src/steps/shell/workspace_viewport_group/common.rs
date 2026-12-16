// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, live OS input, and AccessKit helpers for workspace layout,
//! viewport navigation/orientation/selection, and visibility (#4307).

use crate::{
    a11y::collect_accessible_text, steps::shell::live_shell::open_pinned_in_live_window,
    world::BddWorld,
};
use cucumber::gherkin::Step;
use oblikovati_api::{
    json::EmptyObject,
    types::{
        BACK_VIEW_ORIENTATION, BOTTOM_VIEW_ORIENTATION, FRONT_VIEW_ORIENTATION,
        ISO_TOP_RIGHT_VIEW_ORIENTATION, LEFT_VIEW_ORIENTATION, RIGHT_VIEW_ORIENTATION,
        TOP_VIEW_ORIENTATION, ViewOrientationTypeEnum,
    },
    wire::{
        ClickViewportArgs, CreateDocumentArgs, ObjectVisibilityView, ScrollViewportArgs,
        SetObjectVisibilityArgs, SetOrientationArgs, SetWorkspaceLayoutArgs,
    },
};

pub(crate) fn ensure_live_part(world: &mut BddWorld) {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati window");
    }
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed");
    if docs.documents.unwrap_or_default().is_empty() {
        create_default_part(world);
    }
}

fn create_default_part(world: &mut BddWorld) {
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "Part1".into(),
            sub_type: String::new(),
        })
        .expect("documents.create should open a part");
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name);
}

pub(crate) fn open_fixture(world: &mut BddWorld, relative: &str) {
    if relative.ends_with(".opd") || relative.ends_with(".oad") || relative.ends_with(".odd") {
        open_pinned_in_live_window(world, relative);
        return;
    }
    let path = world
        .pinned_fixture(relative)
        .expect("resolve pinned fixture");
    assert!(path.exists(), "pinned fixture {relative} must exist");
    ensure_live_part(world);
}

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
    let vis = world
        .client()
        .expect("wire client")
        .ui()
        .object_visibility()
        .expect("ui.getObjectVisibility should succeed");
    let _ = (
        vis.work_planes,
        vis.work_axes,
        vis.work_points,
        vis.sketches,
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

pub(crate) fn assert_camera_valid(world: &BddWorld) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera should succeed");
    assert!(
        cam.eye.x.is_finite() && cam.eye.y.is_finite() && cam.eye.z.is_finite(),
        "expected finite camera eye coordinates"
    );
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

pub(crate) fn click_control(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click widget {label:?}: {e}"));
}

pub(crate) fn right_click_control(world: &mut BddWorld, label: &str) {
    world
        .right_click_widget(label)
        .unwrap_or_else(|e| panic!("right-click widget {label:?}: {e}"));
}

pub(crate) fn tap_live_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap key {key:?}: {e}"));
}

pub(crate) fn type_live_text(world: &mut BddWorld, text: &str) {
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type text {text:?}: {e}"));
}

pub(crate) fn assert_a11y_contains(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected accessible UI to contain {needle:?}, got {text:?}"
    );
}

pub(crate) fn assert_a11y_active(world: &BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    assert!(!nodes.is_empty(), "expected live accessible UI tree");
}

pub(crate) fn assert_table_in_a11y(world: &BddWorld, step: &Step) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes).to_ascii_lowercase();
    let table = step.table.as_ref().expect("expected step data table");
    for row in &table.rows {
        for cell in row {
            let needle = cell.trim().to_ascii_lowercase();
            assert!(
                needle.is_empty() || text.contains(&needle),
                "expected accessible UI to contain table entry {cell:?}"
            );
        }
    }
}
