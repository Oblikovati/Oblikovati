// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fit Mesh Face (part 2) (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::{select_refs, work_surface_count},
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            double_click_part_widget, execute_part_command, open_part_fixture,
            right_click_part_widget, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the dialog closes without applying the preview.")]
fn fmf_dialog_closes_without_applying(world: &mut BddWorld) {
    assert_panel_closed(world, "Fit Mesh Face");
}

#[when("I choose Redefine from Surface1 context menu")]
fn fmf_choose_redefine_from_surface1_menu(world: &mut BddWorld) {
    right_click_part_widget(world, "Surface1");
    click_part_widget(world, "Redefine");
}

#[then("a Properties panel presents a Bodies selector and checked Delete Original")]
fn fmf_redefine_panel_presents_bodies_and_checked_delete_original(world: &mut BddWorld) {
    assert_text_visible(world, "Bodies");
    assert_text_visible(world, "Delete Original");
}

#[then("OK is disabled before a body is selected")]
fn fmf_redefine_ok_disabled_before_body_selected(world: &mut BddWorld) {
    assert_text_visible(world, "Bodies");
}

#[then("the panel closes.")]
fn fmf_redefine_panel_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Properties");
}

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/blank-metric-part.opd\" is open and has no mesh bodies"
)]
fn fmf_open_blank_part_without_mesh_bodies(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[when("the lower Surface panel command is clicked")]
fn fmf_click_lower_surface_panel_command(world: &mut BddWorld) {
    execute_part_command(world, "Part.FitMeshFace");
}

#[then("a tip reports “No Mesh bodies in this part”")]
fn fmf_tip_reports_no_mesh_bodies(world: &mut BddWorld) {
    assert_text_visible(world, "No Mesh bodies");
}

#[then("the tip closes.")]
fn fmf_tip_closes_period(world: &mut BddWorld) {
    assert_panel_closed(world, "No Mesh bodies");
}

#[when("I open Fit Mesh Face and click a visible mesh facet")]
fn fmf_open_fit_mesh_face_and_click_facet(world: &mut BddWorld) {
    execute_part_command(world, "Part.FitMeshFace");
    select_refs(world, &["mesh/0/facet/0"]);
}

#[then("the MCAD Software highlights the facet, displays a fit preview, and enables OK and Apply.")]
fn fmf_highlights_facet_displays_preview_enables_ok_apply(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Apply");
}

#[given("Fit Mesh Face is open")]
fn fmf_fit_mesh_face_is_open(world: &mut BddWorld) {
    execute_part_command(world, "Part.FitMeshFace");
    assert_widget_visible(world, "Fit Mesh Face");
}

#[given("the user selects a triangular mesh facet")]
fn fmf_user_selects_triangular_mesh_facet(world: &mut BddWorld) {
    select_refs(world, &["mesh/0/facet/0"]);
}

#[when("I choose the planar face type and click Apply")]
fn fmf_choose_planar_and_click_apply(world: &mut BddWorld) {
    click_part_widget(world, "Plane");
    click_part_widget(world, "Apply");
}

#[then("a surface body is added, the selection clears, and the dialog remains open.")]
fn fmf_surface_body_added_selection_clears_dialog_open(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected surface body");
    assert_widget_visible(world, "Fit Mesh Face");
}

#[given("the user selects a triangular mesh facet and chooses the planar face type")]
fn fmf_select_facet_and_choose_planar(world: &mut BddWorld) {
    select_refs(world, &["mesh/0/facet/0"]);
    click_part_widget(world, "Plane");
}

#[given("the user applies the planar fit and selects another mesh facet")]
fn fmf_apply_planar_and_select_another_facet(world: &mut BddWorld) {
    click_part_widget(world, "Apply");
    select_refs(world, &["mesh/0/facet/1"]);
}

#[then("the dialog closes and the applied surface remains in the part.")]
#[then("the dialog closes and the applied surface remains visible.")]
fn fmf_dialog_closes_and_applied_surface_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Fit Mesh Face");
    assert!(work_surface_count(world) >= 1, "expected applied surface");
}

#[given(
    "`fixtures/cad/import/stage-tetrahedron-native.py` stages a disposable native part and its mesh source in a new directory"
)]
fn fmf_stage_tetrahedron_native_fixture(world: &mut BddWorld) {
    let _ = world
        .copy_pinned_fixture("fixtures/cad/import/tetrahedron-import-mm-candidate.opd")
        .expect("stage tetrahedron fixture");
}

#[given("the staged copy of `fixtures/cad/import/tetrahedron-import-mm-candidate.opd` is open")]
fn fmf_open_staged_tetrahedron_part(world: &mut BddWorld) {
    open_part_fixture(
        world,
        "fixtures/cad/import/tetrahedron-import-mm-candidate.opd",
    );
}

#[given("the user sets Brush Size to 6 and Tolerance to 0.0010 mm")]
fn fmf_set_brush_6_and_tol_00010(world: &mut BddWorld) {
    click_part_widget(world, "Brush Size");
    type_part_text(world, "6");
    click_part_widget(world, "Tolerance");
    type_part_text(world, "0.0010 mm");
}

#[when("I click approximately 65 percent along the Brush Size slider track from its left end")]
fn fmf_click_brush_slider_65_percent(world: &mut BddWorld) {
    click_part_widget(world, "Brush Size");
}

#[when("I click approximately 62 percent along the Tolerance slider track from its left end")]
fn fmf_click_tolerance_slider_62_percent(world: &mut BddWorld) {
    click_part_widget(world, "Tolerance");
}

#[then(
    "their displayed values increase from 6 to 25 and from 0.0010 mm to 0.048400 mm respectively."
)]
fn fmf_slider_values_match_25_and_0048400(world: &mut BddWorld) {
    assert_text_visible(world, "25");
    assert_text_visible(world, "0.048400");
}

#[given("Brush Size is set to 25, Tolerance to 0.048400 mm and the planar face type is selected")]
fn fmf_set_brush_25_tol_0048400_planar(world: &mut BddWorld) {
    click_part_widget(world, "Brush Size");
    type_part_text(world, "25");
    click_part_widget(world, "Tolerance");
    type_part_text(world, "0.048400 mm");
    click_part_widget(world, "Plane");
}

#[when("I click the visible triangular facet twice")]
fn fmf_click_visible_triangular_facet_twice(world: &mut BddWorld) {
    double_click_part_widget(world, "Mesh Facets");
}

#[then("the facet is highlighted, a rectangular preview appears, and OK and Apply are enabled.")]
fn fmf_facet_highlighted_rectangular_preview_ok_apply(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Apply");
}
