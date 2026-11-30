// SPDX-License-Identifier: GPL-2.0-only
//! Geometry, camera, measurement, and parameter helpers for `features/sketch/stretch`.
use super::ApplicationWorld;
use super::stretch_helpers::{STRETCH_MEM, current_sketch, line_endpoints, line_length};
use crate::work_sketch::HeadSketchWork;
use oblikovati_automation::PartViewDisplayAccess;
use oblikovati_gui::{GuiDimensionAction, GuiInspectAction, GuiTriadCommand};
use oblikovati_model::quantity::Dimension;
use oblikovati_model::sketch::{Sketch2D, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn find_diagonal(sketch: &Sketch2D) -> (SketchEntityId, [[f64; 2]; 2]) {
    sketch
        .lines()
        .iter()
        .find_map(|l| {
            let pts = line_endpoints(sketch, l.id);
            let dx = (pts[1][0] - pts[0][0]).abs();
            let dy = (pts[1][1] - pts[0][1]).abs();
            (dx > 0.1 && dy > 0.1).then_some((l.id, pts))
        })
        .expect("diagonal line")
}

pub(super) fn lower_left_endpoint(pts: [[f64; 2]; 2]) -> [f64; 2] {
    if pts[0][0] + pts[0][1] <= pts[1][0] + pts[1][1] {
        pts[0]
    } else {
        pts[1]
    }
}

pub(super) fn upper_right_endpoint(pts: [[f64; 2]; 2]) -> [f64; 2] {
    if pts[0][0] + pts[0][1] >= pts[1][0] + pts[1][1] {
        pts[0]
    } else {
        pts[1]
    }
}

pub(super) fn find_rectangle_edges(sketch: &Sketch2D) -> [SketchEntityId; 4] {
    // Returns [bottom, right, top, left]
    let mut verticals: Vec<(f64, SketchEntityId)> = Vec::new();
    for line in sketch.lines() {
        let pts = line_endpoints(sketch, line.id);
        let dx = (pts[1][0] - pts[0][0]).abs();
        let dy = (pts[1][1] - pts[0][1]).abs();
        if dx < 1e-3 && dy > 0.1 {
            verticals.push((pts[0][0], line.id));
        }
    }
    verticals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let left = verticals.first().expect("left edge").1;
    let right = verticals.last().expect("right edge").1;
    let left_x = line_endpoints(sketch, left)[0][0];
    let right_x = line_endpoints(sketch, right)[0][0];
    let mut horizontals: Vec<(f64, SketchEntityId)> = Vec::new();
    for line in sketch.lines() {
        let pts = line_endpoints(sketch, line.id);
        let dx = (pts[1][0] - pts[0][0]).abs();
        let dy = (pts[1][1] - pts[0][1]).abs();
        let min_x = pts[0][0].min(pts[1][0]);
        let max_x = pts[0][0].max(pts[1][0]);
        if dy < 1e-3 && dx > 0.1 && (min_x - left_x).abs() < 0.05 && (max_x - right_x).abs() < 0.05
        {
            horizontals.push((pts[0][1], line.id));
        }
    }
    horizontals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let bottom = horizontals.first().expect("bottom edge").1;
    let top = horizontals.last().expect("top edge").1;
    [bottom, right, top, left]
}

pub(super) fn find_spacing_lines(sketch: &Sketch2D) -> (SketchEntityId, SketchEntityId) {
    // Returns (lower_line, upper_line) belonging to the vertical spacing pair (matching upper's X span).
    let mut horizontals: Vec<(f64, f64, f64, SketchEntityId)> = sketch
        .lines()
        .iter()
        .filter_map(|l| {
            let pts = line_endpoints(sketch, l.id);
            let dx = (pts[1][0] - pts[0][0]).abs();
            let dy = (pts[1][1] - pts[0][1]).abs();
            let min_x = pts[0][0].min(pts[1][0]);
            let max_x = pts[0][0].max(pts[1][0]);
            (dy < 1e-3 && dx > 0.1).then_some((pts[0][1], min_x, max_x, l.id))
        })
        .collect();
    horizontals.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(
        horizontals.len() >= 2,
        "expected at least 2 horizontal lines"
    );
    let (_, hi_min_x, hi_max_x, upper) = *horizontals.last().expect("upper line");
    let lower = horizontals
        .iter()
        .find(|(_, min_x, max_x, id)| {
            *id != upper && (*min_x - hi_min_x).abs() < 0.05 && (*max_x - hi_max_x).abs() < 0.05
        })
        .map_or(horizontals[0].3, |(_, _, _, id)| *id);
    (lower, upper)
}

pub(super) fn find_fixed_target(sketch: &Sketch2D) -> [f64; 2] {
    let curve_pts: std::collections::BTreeSet<SketchEntityId> =
        sketch.lines().iter().flat_map(|l| l.endpoints).collect();
    let fixed_ids: std::collections::BTreeSet<SketchEntityId> = sketch
        .constraints()
        .iter()
        .filter_map(|c| match c.relation {
            oblikovati_model::sketch::PlanarConstraint::Fix { point, .. } => Some(point),
            _ => None,
        })
        .collect();
    sketch
        .points()
        .iter()
        .find(|p| !curve_pts.contains(&p.id) && fixed_ids.contains(&p.id))
        .or_else(|| {
            sketch
                .points()
                .iter()
                .find(|p| !curve_pts.contains(&p.id) && p.position[0].hypot(p.position[1]) > 0.1)
        })
        .or_else(|| sketch.points().iter().find(|p| !curve_pts.contains(&p.id)))
        .expect("standalone fixed target point")
        .position
}

pub(super) fn find_measured_horiz_edge(sketch: &Sketch2D) -> SketchEntityId {
    // In RIGHT view, the horizontal rectangle edge lies along sketch Y (x == 0, length ~11.6334 or 16.761).
    sketch
        .lines()
        .iter()
        .filter(|l| {
            let pts = line_endpoints(sketch, l.id);
            (pts[0][0].abs() < 0.05 && pts[1][0].abs() < 0.05)
                || (pts[0][1].abs() < 0.05 && pts[1][1].abs() < 0.05)
        })
        .max_by(|a, b| {
            line_length(line_endpoints(sketch, a.id))
                .total_cmp(&line_length(line_endpoints(sketch, b.id)))
        })
        .expect("measured horizontal edge")
        .id
}

pub(super) fn far_endpoint(pts: [[f64; 2]; 2]) -> [f64; 2] {
    if pts[0][0].hypot(pts[0][1]) >= pts[1][0].hypot(pts[1][1]) {
        pts[0]
    } else {
        pts[1]
    }
}

pub(super) fn near_origin_endpoint(pts: [[f64; 2]; 2]) -> [f64; 2] {
    if pts[0][0].hypot(pts[0][1]) <= pts[1][0].hypot(pts[1][1]) {
        pts[0]
    } else {
        pts[1]
    }
}

pub(super) fn press_escape(world: &mut ApplicationWorld) {
    world.escape();
}

pub(super) fn press_return(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

pub(super) fn press_tab(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Tab, false);
}

pub(super) fn invoke_undo(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
}

pub(super) fn invoke_redo(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Y, true);
    world.pump(Vec::new());
}

pub(super) fn zoom_all(world: &mut ApplicationWorld) {
    let sketch = current_sketch(world);
    let mut max_coord = 4.0_f64;
    for pt in sketch.points() {
        max_coord = max_coord
            .max(pt.position[0].abs())
            .max(pt.position[1].abs());
    }
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(mut camera) = display.camera() {
        camera.scale = (max_coord * 3.0).max(10.0);
        let _ = display.apply(&camera);
    }
    world.pump(Vec::new());
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .inspect_from_gui(GuiInspectAction::StartMeasure);
    world.pump(Vec::new());
}

pub(super) fn close_measure(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .inspect_from_gui(GuiInspectAction::FinishMeasure);
    world.pump(Vec::new());
}

pub(super) fn start_dimension(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .dimension_tool_from_gui(&GuiDimensionAction::Start);
    world.pump(Vec::new());
}

pub(super) fn reset_triad(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .precise_triad_from_gui(GuiTriadCommand::ResetToOrigin);
    world.pump(Vec::new());
}

pub(super) fn save_active_part(world: &mut ApplicationWorld) {
    let path = STRETCH_MEM.with(|m| m.borrow().saved_path.clone().expect("saved path"));
    let document = world.active_id();
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .save_as(&oblikovati_api::wire::SaveDocumentAsArgs {
            document,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .expect("save part");
    world.pump(Vec::new());
}

pub(super) fn close_active_part(world: &mut ApplicationWorld) {
    let document = world.active_id();
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .documents()
        .close(&oblikovati_api::wire::CloseDocumentArgs {
            id: document,
            force: true,
        })
        .expect("close part");
    world.pump(Vec::new());
}

pub(super) fn parameter_mm(world: &mut ApplicationWorld, name: &str) -> f64 {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session");
    let params = &session.snapshot().parameters;
    let id = params.find(name).expect("parameter by name");
    let value = params
        .get(id)
        .expect("parameter")
        .current_value()
        .expect("current value");
    params.units().to_preferred(value)
}

pub(super) fn parameter_expression(world: &mut ApplicationWorld, name: &str) -> String {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session");
    let params = &session.snapshot().parameters;
    let id = params.find(name).expect("parameter by name");
    params.get(id).expect("parameter").source.clone()
}

pub(super) fn distance_constraint_value_mm(world: &mut ApplicationWorld) -> f64 {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session");
    let snap = session.snapshot();
    let sketch = snap.sketches.get(edit.sketch).expect("sketch").geometry();
    let param_id = sketch
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            oblikovati_model::sketch::PlanarConstraint::Distance { parameter, .. } => {
                Some(parameter)
            }
            _ => None,
        })
        .expect("distance constraint");
    let val = snap
        .parameters
        .get(param_id)
        .expect("param")
        .current_value()
        .expect("val");
    snap.parameters.units().to_preferred(val)
}

pub(super) fn assert_close(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: expected {expected:.4}, got {actual:.4} (tol {tol})"
    );
}

pub(super) fn length_mm(working_len: f64, world: &mut ApplicationWorld) -> f64 {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session");
    session
        .snapshot()
        .parameters
        .units()
        .to_preferred(oblikovati_model::quantity::Quantity::new(
            working_len,
            Dimension::Length,
        ))
}
