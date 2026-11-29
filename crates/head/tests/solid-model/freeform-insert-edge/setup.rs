// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Freeform Insert Edge scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::{
    GuiAuthoringContext, GuiFreeformBoxPreview, GuiFreeformInsertEdgeMode,
    GuiFreeformInsertEdgePreview, GuiFreeformInsertEdgeSide,
};
use std::cell::Cell;

pub(super) const INSERT_EDGE_WINDOW: &str = "Insert Edge";
pub(super) const BOX_WINDOW: &str = "Box";
pub(super) const GREEN_PREVIEW: [f32; 4] = [0.13, 0.77, 0.37, 1.0];
pub(super) const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];

thread_local! {
    static LAST_PREVIEW_CENTROID: Cell<Option<[f64; 3]>> = const { Cell::new(None) };
    static BASELINE_GRID_TRIS: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn set_last_preview_centroid(centroid: [f64; 3]) {
    LAST_PREVIEW_CENTROID.with(|c| c.set(Some(centroid)));
}

pub(super) fn last_preview_centroid() -> Option<[f64; 3]> {
    LAST_PREVIEW_CENTROID.with(Cell::get)
}

pub(super) fn set_baseline_grid_tris(count: usize) {
    BASELINE_GRID_TRIS.with(|c| c.set(count));
}

pub(super) fn baseline_grid_tris() -> usize {
    BASELINE_GRID_TRIS.with(Cell::get)
}

pub(super) fn create_default_box_and_enter_freeform(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Box") {
        let center = world.run("Box").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "CreateFreeform") {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("Box").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected Box or Create Freeform in ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(BOX_WINDOW).is_some(),
        "expected Box dialog to open, saw {}",
        world.text()
    );
    expand_origin_and_click_plane(world, "XYPlane");
    let center = crate::HeadWindow::model_pixel(&world.app().window.native, [0.0, 0.0, 0.0])
        .unwrap_or_else(|e| panic!("model_pixel(origin): {e}"));
    world.click(center);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    let preview = world
        .state()
        .freeform_box_preview
        .expect("expected freeform_box_preview");
    assert_eq!(preview.result, GuiFreeformBoxPreview::Ready);
    click_control_in_window(world, BOX_WINDOW, "OK");
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment after accepting Box"
    );
    set_baseline_grid_tris(count_color_triangles(world, SUBDIV_LINE));
}

fn expand_origin_and_click_plane(world: &mut ApplicationWorld, plane_squeezed: &str) {
    let text = super::super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains(plane_squeezed) {
        let center = world.run_in_window("Model", "Origin").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let text = super::super::super::world::squeezed(&world.window_text("Model"));
        if !text.contains(plane_squeezed) {
            let center = world.run_in_window("Model", "Origin").center();
            world.double_click(super::super::super::diagnostics::pointer_pixels(center));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let plane = world.run_in_window("Model", plane_squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(plane));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_insert_edge_command(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "InsertEdge") {
        let center = world.run("InsertEdge").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "Edit") {
        let panel = world.run("Edit").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("InsertEdge").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected Insert Edge or Edit in Freeform ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(INSERT_EDGE_WINDOW).is_some(),
        "expected Insert Edge dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn select_vertical_freeform_edge(world: &mut ApplicationWorld) {
    // Default Box on XY is 7.5 cm x 5.0 cm x 2.5 cm (2x2x2 faces).
    // Include midpoints of front-facing vertical edges (along Y in XY view and along Z in 3D view).
    let candidates = [
        [3.75, 1.25, 2.5],
        [3.75, -1.25, 2.5],
        [-3.75, 1.25, 2.5],
        [3.75, -2.5, 1.875],
        [3.75, 2.5, 1.875],
    ];
    let mut picked = false;
    for pt in candidates {
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, pt) else {
            continue;
        };
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        if world
            .state()
            .freeform_insert_edge_pick
            .as_ref()
            .is_some_and(|pick| pick.edge.label == "Vertical Edge")
        {
            picked = true;
            break;
        }
    }
    assert!(
        picked,
        "expected to pick a vertical freeform edge, last pick={:?}",
        world.state().freeform_insert_edge_pick
    );
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn assert_insert_edge_preview_ready(world: &mut ApplicationWorld) -> [f64; 3] {
    let preview = world
        .state()
        .freeform_insert_edge_preview
        .expect("expected freeform_insert_edge_preview");
    match preview.result {
        GuiFreeformInsertEdgePreview::Ready {
            segment_count,
            centroid_cm,
        } => {
            assert!(
                segment_count >= 4,
                "expected at least 4 inserted edge segments, got {segment_count}"
            );
            centroid_cm
        }
        other => panic!("expected Ready Insert Edge preview, got {other:?}"),
    }
}

pub(super) fn select_other_side_and_exact_mode(world: &mut ApplicationWorld) {
    click_control_in_window(world, INSERT_EDGE_WINDOW, "Both");
    click_control_in_window(world, INSERT_EDGE_WINDOW, "Exact");
    let preview = world
        .state()
        .freeform_insert_edge_preview
        .expect("expected preview after switching to Both and Exact");
    assert_eq!(preview.request.side, GuiFreeformInsertEdgeSide::Both);
    assert_eq!(preview.request.mode, GuiFreeformInsertEdgeMode::Exact);
}

pub(super) fn replace_location_value(world: &mut ApplicationWorld, value: &str) {
    let field = world.run_in_window(INSERT_EDGE_WINDOW, "0.5").center();
    world.click(super::super::super::diagnostics::pointer_pixels(field));
    world.pump(Vec::new());
    for _ in 0..8 {
        world.key(oblikovati_viewport::ViewportPhysicalKey::Backspace, false);
        world.key(oblikovati_viewport::ViewportPhysicalKey::Delete, false);
    }
    world.type_text(value);
    world.key(oblikovati_viewport::ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_control_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(window, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn first_green_preview_position(world: &mut ApplicationWorld) -> [f64; 3] {
    let tri = world
        .app()
        .window
        .scene_triangles
        .iter()
        .find(|tri| {
            (tri.color[0] - GREEN_PREVIEW[0]).abs() < 0.04
                && (tri.color[1] - GREEN_PREVIEW[1]).abs() < 0.04
                && (tri.color[2] - GREEN_PREVIEW[2]).abs() < 0.04
        })
        .expect("expected at least one green preview triangle");
    let p = tri.positions[0];
    [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]
}

pub(super) fn count_color_triangles(world: &mut ApplicationWorld, target: [f32; 4]) -> usize {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| {
            (tri.color[0] - target[0]).abs() < 0.04
                && (tri.color[1] - target[1]).abs() < 0.04
                && (tri.color[2] - target[2]).abs() < 0.04
        })
        .count()
}
