// SPDX-License-Identifier: GPL-2.0-only
//! Shared live-window helpers for `features/drawing/general-dimension/general-dimension.feature`.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use oblikovati_gui::{GuiBaseViewRequest, GuiDrawingDimensionAction, GuiDrawingLine};
use oblikovati_model::drawing::DrawingDimensionDefinition;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) const EDIT_DIM_WIN: &str = "Edit Dimension###drawing-edit-dimension";
pub(super) const STYLE_EDITOR_WIN: &str = "Style and Standard Editor";
pub(super) const NEW_STYLE_WIN: &str = "New Local Style";
pub(super) const ARROWHEAD_WIN: &str = "Change Arrowhead";
pub(super) const MOVE_ERROR_WIN: &str = "Move Dimension to New View";

pub(super) fn place_base_view_direct(
    world: &mut ApplicationWorld,
    fixture_rel: &str,
    orientation: &str,
    center: [f64; 2],
    scale: f64,
) -> String {
    let path = copy_fixture(world, fixture_rel);
    let (drawing, before_doc) = active_drawing(world);
    let before_count = before_doc.sheets()[before_doc.active_sheet()].views.len();
    let req = GuiBaseViewRequest {
        drawing,
        source: 0,
        source_path: Some(path.to_string_lossy().into_owned()),
        editing_view: None,
        name: String::new(),
        orientation: orientation.to_owned(),
        style: "hiddenLineRemoved".to_owned(),
        scale,
        scale_from_base: None,
        center,
        show_label: false,
        label_text: None,
        projected: Vec::new(),
    };
    world
        .app()
        .owner
        .base_view_from_gui(&req)
        .expect("place base view for general dimension");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let (_, after_doc) = active_drawing(world);
    let views = &after_doc.sheets()[after_doc.active_sheet()].views;
    assert!(
        views.len() > before_count,
        "expected a newly placed base view"
    );
    views.last().expect("placed view").name.clone()
}

pub(super) fn switch_to_annotate_tab(world: &mut ApplicationWorld) {
    if !world.shows("General Dimension") {
        click_text_wayland(world, "Annotate");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    world.expect_text("General Dimension");
}

pub(super) fn start_general_dimension(world: &mut ApplicationWorld) {
    switch_to_annotate_tab(world);
    click_text_wayland(world, "General Dimension");
    world.pump(Vec::new());
    world.pump(Vec::new());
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

pub(super) fn last_view_name(world: &mut ApplicationWorld) -> String {
    let (_, doc) = active_drawing(world);
    doc.sheets()[doc.active_sheet()]
        .views
        .last()
        .expect("last view")
        .name
        .clone()
}

pub(super) fn active_dimensions(world: &mut ApplicationWorld) -> Vec<DrawingDimensionDefinition> {
    let (_, doc) = active_drawing(world);
    doc.dimensions_on_sheet(doc.active_sheet())
        .into_iter()
        .cloned()
        .collect()
}

pub(super) fn find_circular_edge_mid_mm(world: &mut ApplicationWorld, view_name: &str) -> [f64; 2] {
    let proj = active_projection(world);
    let line = proj
        .lines
        .iter()
        .filter(|l| !l.hidden && !l.preview && l.view_name.as_deref() == Some(view_name))
        .find(|l| is_curved_line(l))
        .unwrap_or_else(|| {
            panic!(
                "expected a circular/curved edge in view {view_name:?} among {} lines",
                proj.lines.len()
            )
        });
    line.points[line.points.len() / 2]
}

pub(super) fn find_straight_edge_mid_mm(
    world: &mut ApplicationWorld,
    view_name: &str,
    horizontal: bool,
) -> ([f64; 2], [[f64; 2]; 2]) {
    let proj = active_projection(world);
    let mut best: Option<(f64, [[f64; 2]; 2])> = None;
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
        if len < 1.0 {
            continue;
        }
        let matches_orient = if horizontal {
            dy <= 0.05 * len && dx > 1.0
        } else {
            dx <= 0.05 * len && dy > 1.0
        };
        if matches_orient && best.as_ref().is_none_or(|(blen, _)| len > *blen) {
            best = Some((len, [a, b]));
        }
    }
    let (_, seg) = best.unwrap_or_else(|| {
        panic!(
            "expected a {} straight edge in view {view_name:?}",
            if horizontal { "horizontal" } else { "vertical" }
        )
    });
    let mid = [0.5 * (seg[0][0] + seg[1][0]), 0.5 * (seg[0][1] + seg[1][1])];
    (mid, seg)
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
    let max_dev = line
        .points
        .iter()
        .map(|p| ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len)
        .fold(0.0f64, f64::max);
    max_dev > 0.05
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

pub(super) fn hover_label(world: &mut ApplicationWorld, label: &str) {
    let pos = pointer_pixels(world.run(label).center());
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: pos,
        modifiers: ViewportModifiers::default(),
    })]);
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
    // ImGui draws combo box to the left of its label.
    let combo_pt = pointer_pixels([run.minimum[0] - 40.0, run.center()[1]]);
    click_wayland(world, combo_pt);
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_text_wayland(world, choice);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn place_horizontal_dimension_and_accept(
    world: &mut ApplicationWorld,
    end_command: bool,
) -> DrawingDimensionDefinition {
    let view = first_view_name(world);
    start_general_dimension(world);
    let (mid, seg) = find_straight_edge_mid_mm(world, &view, true);
    click_sheet_mm(world, mid);
    let below = [mid[0], seg[0][1].min(seg[1][1]) - 18.0];
    click_sheet_mm(world, below);
    world.pump(Vec::new());
    if window_geometry(EDIT_DIM_WIN).is_some() {
        if !world.checked("Edit dimension when created") {
            click_label_in_window(world, EDIT_DIM_WIN, "Edit dimension when created");
            world.pump(Vec::new());
        }
        click_label_in_window(world, EDIT_DIM_WIN, "OK");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    if end_command {
        right_click_sheet_mm(world, [40.0, 40.0]);
        click_text_wayland(world, "OK");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    active_dimensions(world)
        .pop()
        .expect("placed horizontal dimension")
}

pub(super) fn set_edit_when_created(world: &mut ApplicationWorld, enabled: bool) {
    let view = first_view_name(world);
    start_general_dimension(world);
    let (mid, seg) = find_straight_edge_mid_mm(world, &view, true);
    click_sheet_mm(world, mid);
    click_sheet_mm(world, [mid[0], seg[0][1].min(seg[1][1]) - 18.0]);
    world.pump(Vec::new());
    if window_geometry(EDIT_DIM_WIN).is_some() {
        if world.checked("Edit dimension when created") != enabled {
            click_label_in_window(world, EDIT_DIM_WIN, "Edit dimension when created");
            world.pump(Vec::new());
        }
        click_label_in_window(world, EDIT_DIM_WIN, "Cancel");
        world.pump(Vec::new());
    }
    right_click_sheet_mm(world, [40.0, 40.0]);
    click_text_wayland(world, "OK");
    world.pump(Vec::new());
}

pub(super) fn update_dimension_direct(
    world: &mut ApplicationWorld,
    dim: DrawingDimensionDefinition,
) {
    let (drawing, _) = active_drawing(world);
    world
        .app()
        .owner
        .drawing_dimension_from_gui(&GuiDrawingDimensionAction::Update {
            drawing,
            dimension: Box::new(dim),
        })
        .expect("update drawing dimension");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn place_right_fillet_view(world: &mut ApplicationWorld) -> String {
    place_base_view_direct(
        world,
        "fixtures/cad/fillet-constant-regenerated.opd",
        "right",
        [295.0, 150.0],
        2.5,
    )
}

pub(super) fn place_top_two_bodies_view(world: &mut ApplicationWorld) -> String {
    place_base_view_direct(
        world,
        "fixtures/cad/combine/two-bodies.opd",
        "top",
        [145.0, 150.0],
        1.0,
    )
}

pub(crate) fn verify_active_in_drawing(world: &mut ApplicationWorld) {
    switch_to_annotate_tab(world);
    let status = world.window_text("##status-bar");
    assert!(
        status.contains("Select") || status.contains("geometry") || status.contains("dimension"),
        "expected active General Dimension prompt in status bar, got {status:?}"
    );
}

pub(crate) fn click_new_if_style_editor_open(world: &mut ApplicationWorld) -> bool {
    if window_geometry(STYLE_EDITOR_WIN).is_some() {
        click_label_in_window(world, STYLE_EDITOR_WIN, "New");
        world.pump(Vec::new());
        world.pump(Vec::new());
        return true;
    }
    false
}

pub(super) fn contains_compact(haystack: &str, needle: &str) -> bool {
    let h: String = haystack.chars().filter(|c| !c.is_whitespace()).collect();
    let n: String = needle.chars().filter(|c| !c.is_whitespace()).collect();
    h.contains(&n)
}

pub(super) fn status_contains(world: &mut ApplicationWorld, needle: &str) -> bool {
    contains_compact(&world.window_text("##status-bar"), needle)
}

pub(super) fn window_contains(world: &mut ApplicationWorld, window: &str, needle: &str) -> bool {
    contains_compact(&world.window_text(window), needle)
}

pub(super) fn open_arrowhead_combo(world: &mut ApplicationWorld) {
    let (pos, size) = window_geometry(ARROWHEAD_WIN).expect("Change Arrowhead open");
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| {
            r.text == "Style" && (0..2).all(|a| r.center()[a] >= pos[a] && r.center()[a] < max[a])
        })
        .unwrap_or_else(|| panic!("expected combo label Style inside {ARROWHEAD_WIN:?}"));
    let combo_pt = pointer_pixels([run.minimum[0] - 40.0, run.center()[1]]);
    click_wayland(world, combo_pt);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(crate) fn choose_open_if_arrowhead_open(world: &mut ApplicationWorld) -> bool {
    if window_geometry(ARROWHEAD_WIN).is_some() {
        open_arrowhead_combo(world);
        click_text_wayland(world, "Open");
        world.pump(Vec::new());
        world.pump(Vec::new());
        return true;
    }
    false
}

pub(crate) fn edit_dim_open() -> bool {
    window_geometry(EDIT_DIM_WIN).is_some()
}

pub(crate) fn click_options_if_style_editor_open(world: &mut ApplicationWorld) -> bool {
    if window_geometry(STYLE_EDITOR_WIN).is_some() {
        click_label_in_window(world, STYLE_EDITOR_WIN, "Options");
        world.pump(Vec::new());
        world.pump(Vec::new());
        return true;
    }
    false
}
