// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/drawing-view-shared/drawing-view-shared.feature`.
use super::drawing_base_view::helpers::{
    active_drawing, active_projection, click_text_wayland, click_wayland, double_click_wayland,
    right_click_wayland, sheet_mm_to_pixels,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::{
    DRAWING_VIEW_BASE, DRAWING_VIEW_PROJECTED, DRAWING_VIEW_SECTION, DrawingViewType,
};
use oblikovati_model::drawing::{DrawingBaseViewDefinition, format_scale};

fn parse_view_kind(label: &str) -> DrawingViewType {
    match label {
        "base" => DRAWING_VIEW_BASE,
        "projected" => DRAWING_VIEW_PROJECTED,
        "section" => DRAWING_VIEW_SECTION,
        other => panic!("unsupported drawing view kind in scenario: {other:?}"),
    }
}

fn placed_view_of_kind(
    world: &mut ApplicationWorld,
    kind: DrawingViewType,
) -> DrawingBaseViewDefinition {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    sheet
        .views
        .iter()
        .rev()
        .find(|v| v.kind == kind)
        .cloned()
        .unwrap_or_else(|| panic!("expected placed view of kind {kind:?} on active sheet"))
}

fn view_center_pixels(world: &mut ApplicationWorld, view: &DrawingBaseViewDefinition) -> [i32; 2] {
    let proj = active_projection(world);
    let center_mm = proj
        .view_bounds_mm
        .get(&view.name)
        .map(|[a, b]| [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
        .unwrap_or([view.center_x_mm, view.center_y_mm]);
    sheet_mm_to_pixels(world, center_mm)
}

fn assert_text_in_window(world: &ApplicationWorld, window: &str, expected: &str) {
    let (pos, size) =
        window_geometry(window).unwrap_or_else(|| panic!("window {window:?}: expected open"));
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let wanted: String = expected.chars().filter(|ch| !ch.is_whitespace()).collect();
    let found = world.frame.runs.iter().any(|run| {
        let text: String = run.text.chars().filter(|ch| !ch.is_whitespace()).collect();
        (text == wanted || text.contains(&wanted))
            && (0..2).all(|axis| run.center()[axis] >= pos[axis] && run.center()[axis] < max[axis])
    });
    assert!(
        found,
        "expected {expected:?} inside window {window:?} ({pos:?}..{max:?}); rendered: {:?}",
        world.text()
    );
}

#[given("the user leaves the placed base view visible")]
fn leave_placed_base_view_visible(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing View").is_none(),
        "expected Drawing View dialog closed after placing base view"
    );
    let base = placed_view_of_kind(world, DRAWING_VIEW_BASE);
    let proj = active_projection(world);
    assert!(
        proj.view_bounds_mm.contains_key(&base.name),
        "expected base view {} rendered on sheet",
        base.name
    );
}

#[given("the user projects a view above the base view and confirms its placement")]
fn project_view_above_and_confirm(world: &mut ApplicationWorld) {
    let base = placed_view_of_kind(world, DRAWING_VIEW_BASE);
    let base_px = view_center_pixels(world, &base);
    click_wayland(world, base_px);
    world.pump(Vec::new());
    click_text_wayland(world, "Projected View");
    world.pump(Vec::new());
    let target_px = sheet_mm_to_pixels(world, [base.center_x_mm, base.center_y_mm + 65.0]);
    click_wayland(world, target_px);
    world.pump(Vec::new());
    let menu_px = sheet_mm_to_pixels(world, [60.0, 60.0]);
    right_click_wayland(world, menu_px);
    world.pump(Vec::new());
    click_text_wayland(world, "Create");
    world.pump(Vec::new());
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across it, chooses Continue and places the section view to its right"
)]
fn create_section_view_to_right(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Section");
    world.pump(Vec::new());
    let base = placed_view_of_kind(world, DRAWING_VIEW_BASE);
    let base_px = view_center_pixels(world, &base);
    click_wayland(world, base_px);
    world.pump(Vec::new());
    let p0 = sheet_mm_to_pixels(world, [base.center_x_mm, base.center_y_mm - 28.0]);
    let p1 = sheet_mm_to_pixels(world, [base.center_x_mm, base.center_y_mm + 28.0]);
    click_wayland(world, p0);
    world.pump(Vec::new());
    click_wayland(world, p1);
    world.pump(Vec::new());
    right_click_wayland(world, p1);
    world.pump(Vec::new());
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
    let loc_px = sheet_mm_to_pixels(world, [base.center_x_mm + 115.0, base.center_y_mm]);
    click_wayland(world, loc_px);
    world.pump(Vec::new());
}

#[given(expr = "the drawing sheet contains a placed {word} view")]
fn verify_sheet_contains_placed_view(world: &mut ApplicationWorld, view_kind: String) {
    let kind = parse_view_kind(&view_kind);
    let view = placed_view_of_kind(world, kind);
    let proj = active_projection(world);
    assert!(
        proj.view_bounds_mm.contains_key(&view.name),
        "expected placed {view_kind} view {} to have rendered bounds",
        view.name
    );
}

#[when(expr = "I open the placed {word} view for editing")]
fn open_placed_view_for_editing(world: &mut ApplicationWorld, view_kind: String) {
    let kind = parse_view_kind(&view_kind);
    let view = placed_view_of_kind(world, kind);
    let center_px = view_center_pixels(world, &view);
    double_click_wayland(world, center_px);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Drawing View editor shows its identifier and scale")]
fn verify_editor_shows_identifier_and_scale(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing View").is_some(),
        "expected Drawing View editor window open"
    );
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let target = sheet
        .views
        .last()
        .expect("expected at least one placed view on active sheet");
    let effective_scale = if target.scale_from_base() {
        target
            .parent_view
            .as_deref()
            .and_then(|parent| sheet.views.iter().find(|v| v.name == parent))
            .map_or(target.scale, |parent| parent.scale)
    } else {
        target.scale
    };
    let identifier = target.display_identifier().to_owned();
    let scale_label = format_scale(effective_scale);
    assert_text_in_window(world, "Drawing View", "View Identifier");
    assert_text_in_window(world, "Drawing View", &identifier);
    assert_text_in_window(world, "Drawing View", "Scale");
    assert_text_in_window(world, "Drawing View", &scale_label);
}

#[then(expr = "the placed {word} view remains visible on the sheet")]
fn verify_placed_view_remains_visible(world: &mut ApplicationWorld, view_kind: String) {
    assert!(
        window_geometry("Drawing View").is_none(),
        "expected Drawing View editor closed after cancel"
    );
    let kind = parse_view_kind(&view_kind);
    let view = placed_view_of_kind(world, kind);
    let proj = active_projection(world);
    assert!(
        proj.view_bounds_mm.contains_key(&view.name),
        "expected placed {view_kind} view {} bounds to remain visible after cancel",
        view.name
    );
    assert!(
        proj.lines
            .iter()
            .any(|line| !line.preview && line.view_name.as_deref() == Some(view.name.as_str())),
        "expected placed {view_kind} view {} geometry lines to remain visible",
        view.name
    );
}
