// SPDX-License-Identifier: GPL-2.0-only
//! Live-window helpers for `features/drawing/ordinate-dimension/ordinate-dimension.feature`.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use oblikovati_gui::{GuiBaseViewRequest, GuiDrawingLine};
use oblikovati_model::drawing::{DrawingOrdinateDimension, DrawingOrdinateOrigin};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};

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

pub(in super::super) fn first_view_name(world: &mut ApplicationWorld) -> String {
    let (_, doc) = active_drawing(world);
    doc.sheets()[doc.active_sheet()]
        .views
        .first()
        .expect("first view")
        .name
        .clone()
}

pub(super) fn switch_to_annotate_tab(world: &mut ApplicationWorld) {
    if !world.shows("Ordinate") {
        click_text_wayland(world, "Annotate");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    world.expect_text("Ordinate");
}

pub(in super::super) fn start_ordinate(world: &mut ApplicationWorld) {
    switch_to_annotate_tab(world);
    click_text_wayland(world, "Ordinate");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(in super::super) fn active_ordinates(
    world: &mut ApplicationWorld,
) -> Vec<DrawingOrdinateDimension> {
    let (_, doc) = active_drawing(world);
    doc.ordinate_dimensions_on_sheet(doc.active_sheet())
        .into_iter()
        .cloned()
        .collect()
}

pub(in super::super) fn active_ordinate_origins(
    world: &mut ApplicationWorld,
) -> Vec<DrawingOrdinateOrigin> {
    let (_, doc) = active_drawing(world);
    doc.ordinate_origins_on_sheet(doc.active_sheet())
        .into_iter()
        .cloned()
        .collect()
}

pub(in super::super) fn view_bounds(
    world: &mut ApplicationWorld,
    view_name: &str,
) -> [[f64; 2]; 2] {
    let proj = active_projection(world);
    proj.view_bounds_mm
        .get(view_name)
        .copied()
        .unwrap_or_else(|| panic!("expected view bounds for {view_name:?}"))
}

pub(super) fn view_block_corner_mm(world: &mut ApplicationWorld, view_name: &str) -> [f64; 2] {
    let proj = active_projection(world);
    let mut best: Option<[f64; 2]> = None;
    for line in &proj.lines {
        if line.hidden || line.preview || line.view_name.as_deref() != Some(view_name) {
            continue;
        }
        if line.points.len() < 2 || is_curved_line(line) {
            continue;
        }
        for &pt in &[line.points[0], *line.points.last().expect("last point")] {
            if best.is_none_or(|b| pt[0] + pt[1] < b[0] + b[1]) {
                best = Some(pt);
            }
        }
    }
    best.unwrap_or_else(|| view_bounds(world, view_name)[0])
}

pub(in super::super) fn find_circular_edge_mm(
    world: &mut ApplicationWorld,
    view_name: &str,
) -> [f64; 2] {
    let proj = active_projection(world);
    for line in &proj.lines {
        if line.hidden || line.preview || line.view_name.as_deref() != Some(view_name) {
            continue;
        }
        if is_curved_line(line) {
            return line.points[line.points.len() / 2];
        }
    }
    panic!("expected circular edge in view {view_name:?}");
}

pub(in super::super) fn click_sheet_mm(world: &mut ApplicationWorld, pt: [f64; 2]) {
    let px = sheet_mm_to_pixels(world, pt);
    click_wayland(world, px);
    world.pump(Vec::new());
}

pub(in super::super) fn right_click_sheet_mm(world: &mut ApplicationWorld, pt: [f64; 2]) {
    let px = sheet_mm_to_pixels(world, pt);
    right_click_wayland(world, px);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(in super::super) fn hover_sheet_mm(world: &mut ApplicationWorld, pt: [f64; 2]) {
    let px = sheet_mm_to_pixels(world, pt);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: px,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(in super::super) fn status_contains(world: &mut ApplicationWorld, needle: &str) -> bool {
    let h: String = world
        .window_text("##status-bar")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let n: String = needle.chars().filter(|c| !c.is_whitespace()).collect();
    h.contains(&n)
}

pub(super) fn place_default_ordinate_dimensions(world: &mut ApplicationWorld) {
    start_ordinate(world);
    let view = first_view_name(world);
    let [bmin, bmax] = view_bounds(world, &view);
    click_sheet_mm(
        world,
        [0.5 * (bmin[0] + bmax[0]), 0.5 * (bmin[1] + bmax[1])],
    );
    let corner = view_block_corner_mm(world, &view);
    click_sheet_mm(world, corner);
    let circle_pt = find_circular_edge_mm(world, &view);
    click_sheet_mm(world, circle_pt);
    right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_sheet_mm(world, [bmax[0] + 22.0, 0.5 * (bmin[1] + bmax[1])]);
    right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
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
