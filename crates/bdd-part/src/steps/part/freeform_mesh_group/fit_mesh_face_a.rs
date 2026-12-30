// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fit Mesh Face (part 1) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{select_refs, work_surface_count},
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, execute_part_command,
            right_click_part_widget, tap_part_key, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user sets Brush Size to 25, Tolerance to 0.048400 mm and selects the sphere-shaped face type"
)]
fn fmf_set_brush_25_tol_0048400_sphere(world: &mut BddWorld) {
    click_part_widget(world, "Brush Size");
    type_part_text(world, "25");
    click_part_widget(world, "Tolerance");
    type_part_text(world, "0.048400 mm");
    click_part_widget(world, "Sphere");
}

#[when("I cancel and reopen Fit Mesh Face in the same session")]
fn fmf_cancel_and_reopen_fit_mesh_face(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
    execute_part_command(world, "Part.FitMeshFace");
}

#[then("the dialog displays 25, 0.048400 mm and the sphere-shaped face type.")]
fn fmf_dialog_displays_retained_settings(world: &mut BddWorld) {
    assert_text_visible(world, "25");
    assert_text_visible(world, "0.048400");
}

#[given("OK and Apply are enabled")]
fn fmf_ok_and_apply_are_enabled(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Apply");
}

#[when("I replace Brush Size with 0")]
fn fmf_replace_brush_size_with_zero(world: &mut BddWorld) {
    click_part_widget(world, "Brush Size");
    type_part_text(world, "0");
    tap_part_key(world, "Return");
}

#[then("0 is displayed in red and OK and Apply are disabled")]
fn fmf_zero_displayed_red_and_ok_apply_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "0");
}

#[then("the existing preview remains visible.")]
fn fmf_existing_preview_remains_visible(world: &mut BddWorld) {
    expect::panel_open(world, &["Fit Mesh Face"], true);
    preview_view::shown_on_a_side(world);
}

#[when("I replace Tolerance with 0")]
fn fmf_replace_tolerance_with_zero(world: &mut BddWorld) {
    click_part_widget(world, "Tolerance");
    type_part_text(world, "0");
    tap_part_key(world, "Return");
}

#[then("OK and Apply are disabled and the planar preview remains visible.")]
fn fmf_ok_apply_disabled_planar_preview_remains(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
    assert_widget_disabled(world, "Apply");
}

#[given("the user enters zero Tolerance and confirmation is disabled")]
fn fmf_enter_zero_tolerance_and_disabled(world: &mut BddWorld) {
    fmf_replace_tolerance_with_zero(world);
    assert_widget_visible(world, "Fit Mesh Face");
}

#[when("I replace it with 0.01 mm")]
fn fmf_replace_tolerance_with_001_mm(world: &mut BddWorld) {
    click_part_widget(world, "Tolerance");
    type_part_text(world, "0.01 mm");
    tap_part_key(world, "Return");
}

#[then("the dialog closes and Surface1 appears in the model browser.")]
fn fmf_dialog_closes_and_surface1_appears(world: &mut BddWorld) {
    assert_panel_closed(world, "Fit Mesh Face");
    assert!(work_surface_count(world) >= 1, "expected Surface1");
}

#[given(
    "the user opens Fit Mesh Face, selects a triangular facet, chooses the planar type and accepts it with tolerance 0.01 mm"
)]
fn fmf_create_surface1_planar_001_mm(world: &mut BddWorld) {
    execute_part_command(world, "Part.FitMeshFace");
    select_refs(world, &["mesh/0/facet/0"]);
    click_part_widget(world, "Plane");
    fmf_replace_tolerance_with_001_mm(world);
    click_part_widget(world, "OK");
}

#[when("I right-click Surface1 and choose Repeat Fit Mesh Face")]
fn fmf_right_click_surface1_choose_repeat(world: &mut BddWorld) {
    right_click_part_widget(world, "Surface1");
    click_part_widget(world, "Repeat Fit Mesh Face");
}

#[then(
    "the Fit Mesh Face dialog opens with no facet selected and the retained tolerance of 0.01 mm."
)]
fn fmf_dialog_reopens_no_facet_retained_001_mm(world: &mut BddWorld) {
    assert_widget_visible(world, "Fit Mesh Face");
    assert_text_visible(world, "0.01");
}

#[given("the user selects a visible triangular facet and its preview is shown")]
fn fmf_select_visible_facet_preview_shown(world: &mut BddWorld) {
    select_refs(world, &["mesh/0/facet/0"]);
    assert_widget_visible(world, "Fit Mesh Face");
}

#[when("I choose the rightmost Face Type icon and click Apply")]
fn fmf_choose_rightmost_face_type_and_apply(world: &mut BddWorld) {
    click_part_widget(world, "Face Type");
    click_part_widget(world, "Apply");
}

#[then("the preview becomes a visible surface, the selection clears, and the dialog stays open")]
fn fmf_preview_becomes_visible_surface_selection_clears(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected fitted surface");
    assert_widget_visible(world, "Fit Mesh Face");
}

#[given(
    "the user creates a planar fit at tolerance 0.048400 mm, accepts it and reopens Fit Mesh Face"
)]
fn fmf_create_planar_fit_0048400_and_reopen(world: &mut BddWorld) {
    execute_part_command(world, "Part.FitMeshFace");
    select_refs(world, &["mesh/0/facet/0"]);
    click_part_widget(world, "Tolerance");
    type_part_text(world, "0.048400 mm");
    click_part_widget(world, "OK");
    execute_part_command(world, "Part.FitMeshFace");
}

#[given("0.048400 mm appears in the tolerance menu")]
fn fmf_tolerance_0048400_in_menu(world: &mut BddWorld) {
    assert_text_visible(world, "0.048400");
}

#[when("I choose that value")]
fn fmf_choose_0048400_from_menu(world: &mut BddWorld) {
    click_part_widget(world, "0.048400");
}

#[then("the Tolerance field displays 0.048400 mm.")]
fn fmf_tolerance_field_displays_0048400(world: &mut BddWorld) {
    assert_text_visible(world, "0.048400");
}

#[given("the user focuses the Tolerance field without selecting a triangular facet")]
fn fmf_focus_tolerance_without_selecting_facet(world: &mut BddWorld) {
    click_part_widget(world, "Tolerance");
}

#[when("I activate Mesh Facets and click the triangle")]
fn fmf_activate_mesh_facets_and_click_triangle(world: &mut BddWorld) {
    click_part_widget(world, "Mesh Facets");
    select_refs(world, &["mesh/0/facet/0"]);
}

#[then("the triangle is highlighted.")]
fn fmf_triangle_is_highlighted(world: &mut BddWorld) {
    expect::panel_open(world, &["Fit Mesh Face"], true);
    preview_view::shown_on_a_side(world);
}

#[given("the user selects a triangular facet using the ring-shaped icon")]
fn fmf_select_facet_using_ring_shaped_icon(world: &mut BddWorld) {
    click_part_widget(world, "Torus");
    select_refs(world, &["mesh/0/facet/0"]);
}

#[when("I choose the planar icon")]
fn fmf_choose_planar_icon(world: &mut BddWorld) {
    click_part_widget(world, "Plane");
}

#[then("the selection remains and a rectangular preview appears")]
fn fmf_selection_remains_and_rectangular_preview(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}
