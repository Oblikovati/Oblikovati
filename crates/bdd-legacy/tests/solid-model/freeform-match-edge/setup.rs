// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Freeform Match Edge scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::{GuiFreeformMatchEdgeContinuity, GuiFreeformMatchEdgeState};

pub(super) const MATCH_EDGE_WINDOW: &str = "Match Edge";
pub(super) const MATCH_FAILED_MODAL: &str = "Match failed";
pub(super) const TANGENT_PREVIEW_COLOR: [f32; 4] = [0.22, 0.78, 0.88, 0.85];
pub(super) const POSITION_PREVIEW_COLOR: [f32; 4] = [0.94, 0.46, 0.20, 0.85];

/// Candidate midpoints on the default 75x50x25 mm Freeform Box control cage (cm).
const FREEFORM_EDGE_CANDIDATES: [[f64; 3]; 4] = [
    [1.875, -2.5, 2.5],
    [-1.875, -2.5, 1.25],
    [3.75, -1.25, 2.5],
    [1.875, 2.5, 2.5],
];

/// Candidate midpoints on the solid block in `body-properties-start.opd` ([-4..0, -2.5..0, 0..2.0] cm).
const MODEL_EDGE_CANDIDATES: [[f64; 3]; 5] = [
    [-4.0, -1.25, 2.0],
    [-2.0, -2.5, 2.0],
    [-4.0, -2.5, 1.0],
    [-2.0, 0.0, 2.0],
    [-4.0, -1.25, 0.0],
];

pub(super) fn open_match_edge_dialog(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "MatchEdge") {
        let center = world.run("MatchEdge").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "Modify") {
        let panel = world.run("Modify").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let center = world.run("MatchEdge").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected Match Edge or Modify in Freeform ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(MATCH_EDGE_WINDOW).is_some(),
        "expected Match Edge dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn match_edge_state(world: &mut ApplicationWorld) -> GuiFreeformMatchEdgeState {
    world
        .state()
        .freeform_match_edge
        .expect("expected freeform_match_edge state while Form1 is active")
}

pub(super) fn click_control(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(window, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn select_freeform_and_model_edges(world: &mut ApplicationWorld) {
    let mut picked_src = false;
    for pt in FREEFORM_EDGE_CANDIDATES {
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, pt) else {
            continue;
        };
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        if match_edge_state(world).freeform_edge_count >= 1 {
            picked_src = true;
            break;
        }
    }
    assert!(
        picked_src,
        "expected to pick a freeform box edge, state={:?}",
        match_edge_state(world)
    );

    let mut picked_dst = false;
    for pt in MODEL_EDGE_CANDIDATES {
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, pt) else {
            continue;
        };
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        if match_edge_state(world).target_edge_count >= 1 {
            picked_dst = true;
            break;
        }
    }
    assert!(
        picked_dst,
        "expected to pick a target model edge, state={:?}",
        match_edge_state(world)
    );
    let st = match_edge_state(world);
    assert!(st.preview_active, "expected Match Edge preview active");
    assert_eq!(st.continuity, GuiFreeformMatchEdgeContinuity::Tangent);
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
