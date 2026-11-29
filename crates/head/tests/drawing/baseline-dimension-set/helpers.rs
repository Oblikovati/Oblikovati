// SPDX-License-Identifier: GPL-2.0-only
//! Live-window helpers for `features/drawing/baseline-dimension-set/baseline-dimension-set.feature`.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use oblikovati_gui::{GuiBaseViewRequest, GuiDrawingDimensionAction, GuiDrawingLine};
use oblikovati_model::drawing::{DrawingDimensionDefinition, DrawingDimensionKind};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) const EDIT_DIM_WIN: &str = "Edit Dimension###drawing-edit-dimension";
pub(super) const FORMAT_TEXT_WIN: &str = "Format Text###drawing-dim-format-text";

pub(super) fn place_top_fixture_view(world: &mut ApplicationWorld, fixture_rel: &str) -> String {
    let path = copy_fixture(world, fixture_rel);
    let (drawing, before_doc) = active_drawing(world);
    let before_count = before_doc.sheets()[before_doc.active_sheet()].views.len();
    let req = GuiBaseViewRequest {
        drawing,
        source: 0,
        source_path: Some(path.to_string_lossy().into_owned()),
        editing_view: None,
        name: String::new(),
        orientation: "top".to_owned(),
        style: "hiddenLineRemoved".to_owned(),
        scale: 1.0,
        scale_from_base: None,
        center: [145.0, 150.0],
        show_label: false,
        label_text: None,
        projected: Vec::new(),
    };
    world
        .app()
        .owner
        .base_view_from_gui(&req)
        .expect("place top base view");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let (_, after_doc) = active_drawing(world);
    let views = &after_doc.sheets()[after_doc.active_sheet()].views;
    assert!(views.len() > before_count, "expected placed base view");
    views.last().expect("placed view").name.clone()
}

pub(super) fn first_view_name(world: &mut ApplicationWorld) -> String {
    let (_, doc) = active_drawing(world);
    doc.sheets()[doc.active_sheet()]
        .views
        .first()
        .expect("first view")
        .name
        .clone()
}

pub(super) fn switch_to_annotate_tab(world: &mut ApplicationWorld) {
    if !world.shows("Baseline Set") {
        click_text_wayland(world, "Annotate");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    world.expect_text("Baseline Set");
}

pub(super) fn start_baseline_set(world: &mut ApplicationWorld) {
    switch_to_annotate_tab(world);
    click_text_wayland(world, "Baseline Set");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn active_dimensions(world: &mut ApplicationWorld) -> Vec<DrawingDimensionDefinition> {
    let (_, doc) = active_drawing(world);
    doc.dimensions_on_sheet(doc.active_sheet())
        .into_iter()
        .cloned()
        .collect()
}

pub(super) fn set_dimensions(world: &mut ApplicationWorld) -> Vec<DrawingDimensionDefinition> {
    active_dimensions(world)
        .into_iter()
        .filter(|d| d.baseline_set_id.is_some())
        .collect()
}

pub(super) fn find_vertical_edges_sorted_mm(
    world: &mut ApplicationWorld,
    view_name: &str,
) -> Vec<[f64; 2]> {
    let proj = active_projection(world);
    let mut edges: Vec<(f64, [f64; 2])> = Vec::new();
    for line in &proj.lines {
        if line.hidden || line.preview || line.view_name.as_deref() != Some(view_name) {
            continue;
        }
        if line.points.len() < 2 || is_curved_line(line) {
            continue;
        }
        let a = line.points[0];
        let b = *line.points.last().expect("last point");
        let dx = (b[0] - a[0]).abs();
        let dy = (b[1] - a[1]).abs();
        let len = dx.hypot(dy);
        if len < 5.0 || dx > 0.05 * len {
            continue;
        }
        let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
        if edges.iter().any(|(x, _)| (x - mid[0]).abs() < 1.0) {
            continue;
        }
        edges.push((mid[0], mid));
    }
    edges.sort_by(|a, b| a.0.total_cmp(&b.0));
    edges.into_iter().map(|(_, p)| p).collect()
}

pub(super) fn find_top_horizontal_edge_mid_mm(
    world: &mut ApplicationWorld,
    view_name: &str,
) -> [f64; 2] {
    let proj = active_projection(world);
    let mut best: Option<(f64, [f64; 2])> = None;
    for line in &proj.lines {
        if line.hidden || line.preview || line.view_name.as_deref() != Some(view_name) {
            continue;
        }
        if line.points.len() < 2 || is_curved_line(line) {
            continue;
        }
        let a = line.points[0];
        let b = *line.points.last().expect("last point");
        let dx = (b[0] - a[0]).abs();
        let dy = (b[1] - a[1]).abs();
        let len = dx.hypot(dy);
        if len < 5.0 || dy > 0.05 * len {
            continue;
        }
        let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
        if best.as_ref().is_none_or(|(by, _)| mid[1] > *by) {
            best = Some((mid[1], mid));
        }
    }
    best.unwrap_or_else(|| panic!("expected horizontal edge in view {view_name:?}"))
        .1
}

pub(super) fn find_circular_edges_sorted_mm(
    world: &mut ApplicationWorld,
    view_name: &str,
) -> Vec<[f64; 2]> {
    let proj = active_projection(world);
    let mut circles: Vec<(f64, [f64; 2])> = Vec::new();
    for line in &proj.lines {
        if line.hidden || line.preview || line.view_name.as_deref() != Some(view_name) {
            continue;
        }
        if !is_curved_line(line) {
            continue;
        }
        let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
        for &[x, _] in &line.points {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
        }
        let cx = 0.5 * (min_x + max_x);
        if circles.iter().any(|(ex, _)| (ex - cx).abs() < 2.0) {
            continue;
        }
        circles.push((cx, line.points[line.points.len() / 2]));
    }
    circles.sort_by(|a, b| a.0.total_cmp(&b.0));
    circles.into_iter().map(|(_, pt)| pt).collect()
}

pub(super) fn click_sheet_mm(world: &mut ApplicationWorld, pt: [f64; 2]) {
    let px = sheet_mm_to_pixels(world, pt);
    click_wayland(world, px);
    world.pump(Vec::new());
}

pub(super) fn right_click_sheet_mm(world: &mut ApplicationWorld, pt: [f64; 2]) {
    let px = sheet_mm_to_pixels(world, pt);
    right_click_wayland(world, px);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn hover_sheet_mm(world: &mut ApplicationWorld, pt: [f64; 2]) {
    let px = sheet_mm_to_pixels(world, pt);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: px,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn hover_label(world: &mut ApplicationWorld, label: &str) {
    let pos = pointer_pixels(world.run(label).center());
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: pos,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn press_escape(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn place_default_vertical_baseline_set(world: &mut ApplicationWorld) {
    start_baseline_set(world);
    let view = first_view_name(world);
    let verts = find_vertical_edges_sorted_mm(world, &view);
    let circles = find_circular_edges_sorted_mm(world, &view);
    assert!(!verts.is_empty(), "expected vertical edge");
    assert!(!circles.is_empty(), "expected circular edge");
    click_sheet_mm(world, verts[0]);
    click_sheet_mm(world, circles[0]);
    right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let proj = active_projection(world);
    let [bmin, bmax] = proj
        .view_bounds_mm
        .get(&view)
        .copied()
        .expect("view bounds");
    click_sheet_mm(world, [bmax[0] + 22.0, 0.5 * (bmin[1] + bmax[1])]);
    press_escape(world);
}

pub(super) fn place_standalone_general_dimension(world: &mut ApplicationWorld) {
    let (drawing, doc) = active_drawing(world);
    let view = first_view_name(world);
    let name = doc.next_dimension_name(doc.active_sheet());
    let mut dim = DrawingDimensionDefinition::new(
        name,
        view,
        DrawingDimensionKind::LinearHorizontal,
        [125.0, 165.0],
        [165.0, 165.0],
        [145.0, 180.0],
        40.0,
    );
    dim.precision = Some(2);
    world
        .app()
        .owner
        .drawing_dimension_action(&GuiDrawingDimensionAction::Create {
            drawing,
            dimension: Box::new(dim),
        })
        .expect("create standalone dimension");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_combo_beside_label(
    world: &mut ApplicationWorld,
    window: &str,
    label: &str,
    choice: &str,
) {
    let (pos, size) =
        window_geometry(window).unwrap_or_else(|| panic!("window {window:?}: expected open"));
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let wanted: String = label.chars().filter(|c| !c.is_whitespace()).collect();
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| {
            let t: String = r.text.chars().filter(|c| !c.is_whitespace()).collect();
            t == wanted && (0..2).all(|a| r.center()[a] >= pos[a] && r.center()[a] < max[a])
        })
        .unwrap_or_else(|| panic!("combo label {label:?} in {window:?}"));
    let combo_pt = pointer_pixels([run.minimum[0] - 40.0, run.center()[1]]);
    click_wayland(world, combo_pt);
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_text_wayland(world, choice);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn status_contains(world: &mut ApplicationWorld, needle: &str) -> bool {
    let h: String = world
        .window_text("##status-bar")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let n: String = needle.chars().filter(|c| !c.is_whitespace()).collect();
    h.contains(&n)
}

fn is_curved_line(line: &GuiDrawingLine) -> bool {
    if line.points.len() < 3 {
        return false;
    }
    let a = line.points[0];
    let b = *line.points.last().expect("last point");
    let chord = (b[0] - a[0]).hypot(b[1] - a[1]);
    if chord < 1e-2 && line.points.len() >= 6 {
        return true;
    }
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = chord.max(1e-6);
    line.points
        .iter()
        .map(|p| ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len)
        .fold(0.0f64, f64::max)
        > 0.05
}
