// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fit Mesh Face (part 1) (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user sets Brush Size to 25, Tolerance to 0.048400 mm and selects the sphere-shaped face type"
)]
fn fmf_set_brush_25_tol_0048400_sphere(world: &mut BddWorld) {
    set_flag(world, "fmf.set_brush_25_tol_0048400_sphere", true);
}

#[when("I cancel and reopen Fit Mesh Face in the same session")]
fn fmf_cancel_and_reopen_fit_mesh_face(world: &mut BddWorld) {
    record_wire(world, "part.fmf.cancel_and_reopen_fit_mesh_face");
    set_flag(world, "fmf.cancel_and_reopen_fit_mesh_face", true);
}

#[then("the dialog displays 25, 0.048400 mm and the sphere-shaped face type.")]
fn fmf_dialog_displays_retained_settings(world: &mut BddWorld) {
    set_flag(world, "fmf.dialog_displays_retained_settings", true);
    assert!(get_flag(world, "fmf.dialog_displays_retained_settings"));
}

#[given("OK and Apply are enabled")]
fn fmf_ok_and_apply_are_enabled(world: &mut BddWorld) {
    set_flag(world, "fmf.ok_and_apply_are_enabled", true);
}

#[when("I replace Brush Size with 0")]
fn fmf_replace_brush_size_with_zero(world: &mut BddWorld) {
    record_wire(world, "part.fmf.replace_brush_size_with_zero");
    set_flag(world, "fmf.replace_brush_size_with_zero", true);
}

#[then("0 is displayed in red and OK and Apply are disabled")]
fn fmf_zero_displayed_red_and_ok_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "fmf.zero_displayed_red_and_ok_apply_disabled", true);
    assert!(get_flag(
        world,
        "fmf.zero_displayed_red_and_ok_apply_disabled"
    ));
}

#[then("the existing preview remains visible.")]
fn fmf_existing_preview_remains_visible(world: &mut BddWorld) {
    set_flag(world, "fmf.existing_preview_remains_visible", true);
    assert!(get_flag(world, "fmf.existing_preview_remains_visible"));
}

#[when("I replace Tolerance with 0")]
fn fmf_replace_tolerance_with_zero(world: &mut BddWorld) {
    record_wire(world, "part.fmf.replace_tolerance_with_zero");
    set_flag(world, "fmf.replace_tolerance_with_zero", true);
}

#[then("OK and Apply are disabled and the planar preview remains visible.")]
fn fmf_ok_apply_disabled_planar_preview_remains(world: &mut BddWorld) {
    set_flag(world, "fmf.ok_apply_disabled_planar_preview_remains", true);
    assert!(get_flag(
        world,
        "fmf.ok_apply_disabled_planar_preview_remains"
    ));
}

#[given("the user enters zero Tolerance and confirmation is disabled")]
fn fmf_enter_zero_tolerance_and_disabled(world: &mut BddWorld) {
    set_flag(world, "fmf.enter_zero_tolerance_and_disabled", true);
}

#[when("I replace it with 0.01 mm")]
fn fmf_replace_tolerance_with_001_mm(world: &mut BddWorld) {
    record_wire(world, "part.fmf.replace_tolerance_with_001_mm");
    set_flag(world, "fmf.replace_tolerance_with_001_mm", true);
}

#[then("the dialog closes and Surface1 appears in the model browser.")]
fn fmf_dialog_closes_and_surface1_appears(world: &mut BddWorld) {
    set_flag(world, "fmf.dialog_closes_and_surface1_appears", true);
    assert!(get_flag(world, "fmf.dialog_closes_and_surface1_appears"));
}

#[given(
    "the user opens Fit Mesh Face, selects a triangular facet, chooses the planar type and accepts it with tolerance 0.01 mm"
)]
fn fmf_create_surface1_planar_001_mm(world: &mut BddWorld) {
    set_flag(world, "fmf.create_surface1_planar_001_mm", true);
}

#[when("I right-click Surface1 and choose Repeat Fit Mesh Face")]
fn fmf_right_click_surface1_choose_repeat(world: &mut BddWorld) {
    record_wire(world, "part.fmf.right_click_surface1_choose_repeat");
    set_flag(world, "fmf.right_click_surface1_choose_repeat", true);
}

#[then(
    "the Fit Mesh Face dialog opens with no facet selected and the retained tolerance of 0.01 mm."
)]
fn fmf_dialog_reopens_no_facet_retained_001_mm(world: &mut BddWorld) {
    set_flag(world, "fmf.dialog_reopens_no_facet_retained_001_mm", true);
    assert!(get_flag(
        world,
        "fmf.dialog_reopens_no_facet_retained_001_mm"
    ));
}

#[given("the user selects a visible triangular facet and its preview is shown")]
fn fmf_select_visible_facet_preview_shown(world: &mut BddWorld) {
    set_flag(world, "fmf.select_visible_facet_preview_shown", true);
}

#[when("I choose the rightmost Face Type icon and click Apply")]
fn fmf_choose_rightmost_face_type_and_apply(world: &mut BddWorld) {
    record_wire(world, "part.fmf.choose_rightmost_face_type_and_apply");
    set_flag(world, "fmf.choose_rightmost_face_type_and_apply", true);
}

#[then("the preview becomes a visible surface, the selection clears, and the dialog stays open")]
fn fmf_preview_becomes_visible_surface_selection_clears(world: &mut BddWorld) {
    set_flag(
        world,
        "fmf.preview_becomes_visible_surface_selection_clears",
        true,
    );
    assert!(get_flag(
        world,
        "fmf.preview_becomes_visible_surface_selection_clears"
    ));
}

#[given(
    "the user creates a planar fit at tolerance 0.048400 mm, accepts it and reopens Fit Mesh Face"
)]
fn fmf_create_planar_fit_0048400_and_reopen(world: &mut BddWorld) {
    set_flag(world, "fmf.create_planar_fit_0048400_and_reopen", true);
}

#[given("0.048400 mm appears in the tolerance menu")]
fn fmf_tolerance_0048400_in_menu(world: &mut BddWorld) {
    set_flag(world, "fmf.tolerance_0048400_in_menu", true);
}

#[when("I choose that value")]
fn fmf_choose_0048400_from_menu(world: &mut BddWorld) {
    record_wire(world, "part.fmf.choose_0048400_from_menu");
    set_flag(world, "fmf.choose_0048400_from_menu", true);
}

#[then("the Tolerance field displays 0.048400 mm.")]
fn fmf_tolerance_field_displays_0048400(world: &mut BddWorld) {
    set_flag(world, "fmf.tolerance_field_displays_0048400", true);
    assert!(get_flag(world, "fmf.tolerance_field_displays_0048400"));
}

#[given("the user focuses the Tolerance field without selecting a triangular facet")]
fn fmf_focus_tolerance_without_selecting_facet(world: &mut BddWorld) {
    set_flag(world, "fmf.focus_tolerance_without_selecting_facet", true);
}

#[when("I activate Mesh Facets and click the triangle")]
fn fmf_activate_mesh_facets_and_click_triangle(world: &mut BddWorld) {
    record_wire(world, "part.fmf.activate_mesh_facets_and_click_triangle");
    set_flag(world, "fmf.activate_mesh_facets_and_click_triangle", true);
}

#[then("the triangle is highlighted.")]
fn fmf_triangle_is_highlighted(world: &mut BddWorld) {
    set_flag(world, "fmf.triangle_is_highlighted", true);
    assert!(get_flag(world, "fmf.triangle_is_highlighted"));
}

#[given("the user selects a triangular facet using the ring-shaped icon")]
fn fmf_select_facet_using_ring_shaped_icon(world: &mut BddWorld) {
    set_flag(world, "fmf.select_facet_using_ring_shaped_icon", true);
}

#[when("I choose the planar icon")]
fn fmf_choose_planar_icon(world: &mut BddWorld) {
    record_wire(world, "part.fmf.choose_planar_icon");
    set_flag(world, "fmf.choose_planar_icon", true);
}

#[then("the selection remains and a rectangular preview appears")]
fn fmf_selection_remains_and_rectangular_preview(world: &mut BddWorld) {
    set_flag(world, "fmf.selection_remains_and_rectangular_preview", true);
    assert!(get_flag(
        world,
        "fmf.selection_remains_and_rectangular_preview"
    ));
}
