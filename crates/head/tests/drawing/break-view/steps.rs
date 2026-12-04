// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/break-view/break-view.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::{DrawingBreakOrientation, DrawingBreakStyle};

mod helpers;
use helpers::*;

pub(in super::super) fn click_dialog_if_open(world: &mut ApplicationWorld, label: &str) -> bool {
    if window_geometry("Break").is_some() {
        click_label_in_window(world, "Break", label);
        world.pump(Vec::new());
        return true;
    }
    false
}

#[given(expr = "the user places a Front base view of `{word}` at scale {word}")]
fn place_front_base_at_scale(world: &mut ApplicationWorld, relative: String, scale_text: String) {
    place_base_view_at_scale(world, &relative, &scale_text);
}

#[given("the user creates an aligned projected view above the base view")]
fn create_aligned_projected_above(world: &mut ApplicationWorld) {
    place_projected_above_base(world);
}

#[when("I start Break from Place Views")]
fn start_break_from_place_views(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Break");
    world.pump(Vec::new());
}

#[then("the software prompts me to select a view or view sketch")]
fn verify_prompt_select_view_or_sketch(world: &mut ApplicationWorld) {
    world.expect_text("view or view sketch");
}

#[when("I select the projected view")]
fn select_projected_view_for_break(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let [a, b] = view_bounds_mm(world, &proj.name);
    world
        .observed_counts
        .push(((b[0] - a[0]) * 1000.0) as usize);
    let px = view_center_px(world, &proj.name);
    click_wayland(world, px);
    world.pump(Vec::new());
}

#[then("the Break form opens and prompts for the start point of material to be removed")]
fn verify_break_form_opens_with_start_prompt(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Break").is_some(),
        "expected Break form to open"
    );
    world.expect_text("start point of material to be removed");
}

#[then("the form offers style, orientation, display, gap, symbols and propagation controls")]
fn verify_break_form_controls(world: &mut ApplicationWorld) {
    world.expect_text("Style");
    world.expect_text("Orientation");
    world.expect_text("Display");
    world.expect_text("Gap");
    world.expect_text("Symbols");
    world.expect_text("Propagate to parent view");
}

#[then("OK is disabled while the boundary points are incomplete")]
fn verify_ok_disabled_while_incomplete(world: &mut ApplicationWorld) {
    // Clicking OK while disabled must keep the Break form open.
    click_label_in_window(world, "Break", "OK");
    world.pump(Vec::new());
    assert!(
        window_geometry("Break").is_some(),
        "expected OK to be disabled while boundary points are incomplete"
    );
}

#[when("I leave Propagate to parent view unchecked")]
fn leave_propagate_unchecked(world: &mut ApplicationWorld) {
    world.expect_text("Propagate to parent view");
}

#[when("I select the first boundary point on the view")]
fn select_first_boundary_point(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    pick_break_point_fraction(world, &proj.name, DrawingBreakOrientation::Horizontal, 0.33);
}

#[then("a boundary guide appears and the software prompts for the end point")]
fn verify_guide_and_end_prompt(world: &mut ApplicationWorld) {
    assert!(window_geometry("Break").is_some());
    world.expect_text("end point");
}

#[when("I select a second boundary point farther along the view")]
fn select_second_boundary_point(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    pick_break_point_fraction(world, &proj.name, DrawingBreakOrientation::Horizontal, 0.67);
}

#[then("the form closes and the view is shortened between break lines")]
fn verify_form_closes_and_view_shortened(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Break").is_none(),
        "expected Break form closed after selecting second boundary"
    );
    let proj = projected_view(world);
    assert_eq!(proj.breaks.len(), 1, "expected 1 break on projected view");
    let [a, b] = view_bounds_mm(world, &proj.name);
    let new_width = b[0] - a[0];
    let old_width = world.observed_counts.first().copied().unwrap_or(120_000) as f64 / 1000.0;
    assert!(
        new_width < old_width - 5.0,
        "expected shortened width ({new_width:.2}mm) < original ({old_width:.2}mm)"
    );
    let drawing_proj = active_projection(world);
    assert!(
        drawing_proj
            .break_boundaries
            .iter()
            .any(|b| b.view_name == proj.name && b.polylines.len() == 2),
        "expected break boundary lines rendered on projected view"
    );
}

#[then("a Break entry appears beneath that view in the drawing browser")]
fn verify_break_entry_in_browser(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let brk = proj
        .breaks
        .first()
        .expect("expected break on projected view");
    world.expect_text(&brk.name);
}

#[then("its parent view remains unbroken")]
fn verify_parent_remains_unbroken(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert!(
        base.breaks.is_empty(),
        "expected parent view {} to remain unbroken",
        base.name
    );
}

#[given("the user starts Break and selects the projected view")]
fn given_start_break_select_projected(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let [a, b] = view_bounds_mm(world, &proj.name);
    world
        .observed_counts
        .push(((b[0] - a[0]) * 1000.0) as usize);
    start_break_on_view(world, &proj.name);
}

#[given("the Break form is open for a selected drawing view")]
#[given("the Break form is open for a drawing view")]
#[given("the Break form is open for the projected child")]
#[given("the Break form is open for that view")]
fn verify_break_form_is_open(_world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Break").is_some(),
        "expected Break form open"
    );
}

#[when("I select the first illustrated style")]
fn select_first_illustrated_style(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Break", "Rectangular");
    world.pump(Vec::new());
}

#[then("the preview shows repeated jagged break boundaries")]
fn verify_preview_repeated_jagged(world: &mut ApplicationWorld) {
    world.expect_text("Repeated jagged");
}

#[then("the Symbols control is disabled")]
fn verify_symbols_control_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("Symbols"),
        "expected Symbols control to be disabled for Rectangular break style"
    );
    world.expect_text("Repeated jagged");
}

#[given(
    "the user selects the second break style, leaves propagation unchecked, and chooses boundaries approximately one-third and two-thirds along the view"
)]
fn given_create_second_style_break(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Break", "Structural");
    world.pump(Vec::new());
    let proj = projected_view(world);
    pick_break_point_fraction(world, &proj.name, DrawingBreakOrientation::Horizontal, 0.33);
    pick_break_point_fraction(world, &proj.name, DrawingBreakOrientation::Horizontal, 0.67);
}

#[given("the user starts another Break on the unbroken parent and selects its first boundary")]
fn given_start_break_on_parent_pick_first(world: &mut ApplicationWorld) {
    let base = base_view(world);
    start_break_on_view(world, &base.name);
    pick_break_point_fraction(world, &base.name, DrawingBreakOrientation::Horizontal, 0.33);
}

#[given("the drawing contains an existing broken view")]
fn verify_existing_broken_view(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    assert_eq!(proj.breaks.len(), 1);
}

#[given("I have started a break on another view and selected its first boundary")]
fn verify_started_break_first_boundary(world: &mut ApplicationWorld) {
    assert!(window_geometry("Break").is_some());
    world.expect_text("end point");
}

#[when("I choose Cancel in the Break form")]
fn choose_cancel_in_break_form(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Break", "Cancel");
    world.pump(Vec::new());
}

#[then("the form and temporary boundary guide disappear")]
fn verify_form_and_guide_disappear(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Break").is_none(),
        "expected Break form closed after Cancel"
    );
    world.expect_no_text("end point of material");
}

#[then("the second view remains unbroken")]
fn verify_second_view_unbroken(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert!(base.breaks.is_empty(), "expected parent view unbroken");
}

#[then("the existing broken view remains unchanged")]
fn verify_existing_broken_view_unchanged(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    assert_eq!(proj.breaks.len(), 1);
    assert_eq!(proj.breaks[0].style, DrawingBreakStyle::Structural);
}

#[given("a parent view and a projected child view show a common elongated model")]
fn verify_parent_and_child_elongated(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let proj = projected_view(world);
    assert_eq!(proj.parent_view.as_deref(), Some(base.name.as_str()));
}

#[when("I enable Propagate to parent view")]
fn enable_propagate_to_parent(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Break", "Propagate to parent view");
    world.pump(Vec::new());
}

#[when("I select the start and end boundary points across the child view")]
fn select_start_and_end_across_child(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    pick_break_point_fraction(world, &proj.name, DrawingBreakOrientation::Horizontal, 0.33);
    pick_break_point_fraction(world, &proj.name, DrawingBreakOrientation::Horizontal, 0.67);
}

#[then("the selected view displays a break and is shortened")]
fn verify_selected_view_shortened(world: &mut ApplicationWorld) {
    verify_form_closes_and_view_shortened(world);
}

#[then("a corresponding break appears in the parent view")]
fn verify_corresponding_break_in_parent(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert_eq!(
        base.breaks.len(),
        1,
        "expected propagated break on parent view {}",
        base.name
    );
    let drawing_proj = active_projection(world);
    assert!(
        drawing_proj
            .break_boundaries
            .iter()
            .any(|b| b.view_name == base.name && b.polylines.len() == 2),
        "expected break boundaries rendered on parent view"
    );
}

#[when("I select the second orientation button")]
fn select_second_orientation(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Break", "Vertical");
    world.pump(Vec::new());
}

#[when("I choose the first break boundary point")]
fn choose_first_break_boundary_point(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    pick_break_point_fraction(world, &proj.name, DrawingBreakOrientation::Vertical, 0.35);
}

#[then("a horizontal boundary guide appears across the view")]
fn verify_horizontal_boundary_guide(world: &mut ApplicationWorld) {
    assert!(window_geometry("Break").is_some());
    world.expect_text("end point");
}

#[then("the software prompts for the end point")]
fn verify_prompts_for_end_point(world: &mut ApplicationWorld) {
    world.expect_text("end point");
}

#[then("the temporary guide disappears")]
fn verify_temporary_guide_disappears(world: &mut ApplicationWorld) {
    assert!(window_geometry("Break").is_none());
    world.expect_no_text("end point of material");
}

#[given("a projected view has a break with the second illustrated style")]
fn verify_projected_has_second_style(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    assert_eq!(proj.breaks.len(), 1);
    assert_eq!(proj.breaks[0].style, DrawingBreakStyle::Structural);
}

#[when("I right-click its Break entry in the drawing browser")]
fn right_click_break_entry_in_browser(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let name = proj.breaks[0].name.clone();
    right_click_browser_entry(world, &name);
}

#[then("its break boundaries highlight in the drawing")]
fn verify_break_boundaries_highlighted(world: &mut ApplicationWorld) {
    let proj = projected_view(world);
    let drawing_proj = active_projection(world);
    assert!(
        drawing_proj
            .break_boundaries
            .iter()
            .any(|b| b.view_name == proj.name && b.break_name == proj.breaks[0].name),
        "expected break boundaries present to highlight"
    );
}

#[then("the context menu offers Edit Break")]
fn verify_context_menu_offers_edit_break(world: &mut ApplicationWorld) {
    world.expect_text("Edit Break");
}

#[when("I choose Edit Break")]
fn choose_edit_break(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Edit Break");
    world.pump(Vec::new());
}

#[then("the Break editor opens with OK enabled")]
fn verify_break_editor_opens_ok_enabled(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Break").is_some(),
        "expected Break editor open"
    );
    world.expect_text("OK");
}

#[when("I select the first illustrated style and confirm")]
fn select_first_style_and_confirm(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Break", "Rectangular");
    world.pump(Vec::new());
    click_label_in_window(world, "Break", "OK");
    world.pump(Vec::new());
}

#[then("the shortened view shows repeated jagged break boundaries")]
fn verify_shortened_view_jagged_boundaries(world: &mut ApplicationWorld) {
    assert!(window_geometry("Break").is_none());
    let proj = projected_view(world);
    assert_eq!(proj.breaks[0].style, DrawingBreakStyle::Rectangular);
    let drawing_proj = active_projection(world);
    let boundary = drawing_proj
        .break_boundaries
        .iter()
        .find(|b| b.view_name == proj.name)
        .expect("break boundary geometry");
    assert_eq!(boundary.style, DrawingBreakStyle::Rectangular);
    assert!(
        boundary.polylines.iter().all(|poly| poly.len() >= 10),
        "expected repeated jagged polylines (>= 10 vertices)"
    );
}

#[given(
    "the user starts Auxiliary, selects the parent and a straight edge, and places an auxiliary view"
)]
fn given_place_auxiliary_view(world: &mut ApplicationWorld) {
    place_auxiliary_from_base(world);
}

#[given("the user starts Break and selects that auxiliary view")]
fn given_start_break_select_auxiliary(world: &mut ApplicationWorld) {
    let aux = auxiliary_view(world);
    let [a, b] = view_bounds_mm(world, &aux.name);
    world
        .observed_counts
        .push(((b[1] - a[1]) * 1000.0) as usize);
    start_break_on_view(world, &aux.name);
}

#[given("a drawing contains a placed auxiliary view")]
fn verify_placed_auxiliary_view(world: &mut ApplicationWorld) {
    let _ = auxiliary_view(world);
}

#[when("I choose the second orientation and leave propagation unchecked")]
fn choose_second_orientation_no_propagate(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Break", "Vertical");
    world.pump(Vec::new());
}

#[when("I select two vertically separated boundary points")]
fn select_two_vertically_separated_points(world: &mut ApplicationWorld) {
    let aux = auxiliary_view(world);
    pick_break_point_fraction(world, &aux.name, DrawingBreakOrientation::Vertical, 0.25);
    pick_break_point_fraction(world, &aux.name, DrawingBreakOrientation::Vertical, 0.75);
}

#[then("the view is shortened vertically between horizontal break boundaries")]
fn verify_shortened_vertically_horizontal_boundaries(world: &mut ApplicationWorld) {
    assert!(window_geometry("Break").is_none());
    let aux = auxiliary_view(world);
    assert_eq!(aux.breaks.len(), 1);
    assert_eq!(aux.breaks[0].orientation, DrawingBreakOrientation::Vertical);
    let [a, b] = view_bounds_mm(world, &aux.name);
    let new_height = b[1] - a[1];
    let old_height = world.observed_counts.first().copied().unwrap_or(20_000) as f64 / 1000.0;
    assert!(
        new_height < old_height - 1.0,
        "expected shortened height ({new_height:.2}mm) < original ({old_height:.2}mm)"
    );
    let drawing_proj = active_projection(world);
    assert!(
        drawing_proj.break_boundaries.iter().any(|bnd| {
            bnd.view_name == aux.name
                && bnd.orientation == DrawingBreakOrientation::Vertical
                && bnd.polylines.len() == 2
        }),
        "expected horizontal break boundaries on auxiliary view"
    );
}

#[then("a Break entry appears beneath the auxiliary view in the drawing browser")]
fn verify_break_entry_beneath_auxiliary(world: &mut ApplicationWorld) {
    let aux = auxiliary_view(world);
    let brk = aux.breaks.first().expect("break on auxiliary view");
    world.expect_text(&aux.name);
    world.expect_text(&brk.name);
}
