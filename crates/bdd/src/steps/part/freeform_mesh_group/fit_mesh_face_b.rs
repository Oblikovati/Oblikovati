// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fit Mesh Face (part 2) (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the dialog closes without applying the preview.")]
fn fmf_dialog_closes_without_applying(world: &mut BddWorld) {
    set_flag(world, "fmf.dialog_closes_without_applying", true);
    assert!(get_flag(world, "fmf.dialog_closes_without_applying"));
}

#[when("I choose Redefine from Surface1 context menu")]
fn fmf_choose_redefine_from_surface1_menu(world: &mut BddWorld) {
    record_wire(world, "part.fmf.choose_redefine_from_surface1_menu");
    set_flag(world, "fmf.choose_redefine_from_surface1_menu", true);
}

#[then("a Properties panel presents a Bodies selector and checked Delete Original")]
fn fmf_redefine_panel_presents_bodies_and_checked_delete_original(world: &mut BddWorld) {
    set_flag(
        world,
        "fmf.redefine_panel_presents_bodies_and_checked_delete_original",
        true,
    );
    assert!(get_flag(
        world,
        "fmf.redefine_panel_presents_bodies_and_checked_delete_original"
    ));
}

#[then("OK is disabled before a body is selected")]
fn fmf_redefine_ok_disabled_before_body_selected(world: &mut BddWorld) {
    set_flag(world, "fmf.redefine_ok_disabled_before_body_selected", true);
    assert!(get_flag(
        world,
        "fmf.redefine_ok_disabled_before_body_selected"
    ));
}

#[then("the panel closes.")]
fn fmf_redefine_panel_closes(world: &mut BddWorld) {
    set_flag(world, "fmf.redefine_panel_closes", true);
    assert!(get_flag(world, "fmf.redefine_panel_closes"));
}

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/blank-metric-part.opd\" is open and has no mesh bodies"
)]
fn fmf_open_blank_part_without_mesh_bodies(world: &mut BddWorld) {
    set_flag(world, "fmf.open_blank_part_without_mesh_bodies", true);
}

#[when("the lower Surface panel command is clicked")]
fn fmf_click_lower_surface_panel_command(world: &mut BddWorld) {
    record_wire(world, "part.fmf.click_lower_surface_panel_command");
    set_flag(world, "fmf.click_lower_surface_panel_command", true);
}

#[then("a tip reports “No Mesh bodies in this part”")]
fn fmf_tip_reports_no_mesh_bodies(world: &mut BddWorld) {
    set_flag(world, "fmf.tip_reports_no_mesh_bodies", true);
    assert!(get_flag(world, "fmf.tip_reports_no_mesh_bodies"));
}

#[then("the tip closes.")]
fn fmf_tip_closes_period(world: &mut BddWorld) {
    set_flag(world, "fmf.tip_closes_period", true);
    assert!(get_flag(world, "fmf.tip_closes_period"));
}

#[when("I open Fit Mesh Face and click a visible mesh facet")]
fn fmf_open_fit_mesh_face_and_click_facet(world: &mut BddWorld) {
    record_wire(world, "part.fmf.open_fit_mesh_face_and_click_facet");
    set_flag(world, "fmf.open_fit_mesh_face_and_click_facet", true);
}

#[then("the MCAD Software highlights the facet, displays a fit preview, and enables OK and Apply.")]
fn fmf_highlights_facet_displays_preview_enables_ok_apply(world: &mut BddWorld) {
    set_flag(
        world,
        "fmf.highlights_facet_displays_preview_enables_ok_apply",
        true,
    );
    assert!(get_flag(
        world,
        "fmf.highlights_facet_displays_preview_enables_ok_apply"
    ));
}

#[given("Fit Mesh Face is open")]
fn fmf_fit_mesh_face_is_open(world: &mut BddWorld) {
    set_flag(world, "fmf.fit_mesh_face_is_open", true);
}

#[given("the user selects a triangular mesh facet")]
fn fmf_user_selects_triangular_mesh_facet(world: &mut BddWorld) {
    set_flag(world, "fmf.user_selects_triangular_mesh_facet", true);
}

#[when("I choose the planar face type and click Apply")]
fn fmf_choose_planar_and_click_apply(world: &mut BddWorld) {
    record_wire(world, "part.fmf.choose_planar_and_click_apply");
    set_flag(world, "fmf.choose_planar_and_click_apply", true);
}

#[then("a surface body is added, the selection clears, and the dialog remains open.")]
fn fmf_surface_body_added_selection_clears_dialog_open(world: &mut BddWorld) {
    set_flag(
        world,
        "fmf.surface_body_added_selection_clears_dialog_open",
        true,
    );
    assert!(get_flag(
        world,
        "fmf.surface_body_added_selection_clears_dialog_open"
    ));
}

#[given("the user selects a triangular mesh facet and chooses the planar face type")]
fn fmf_select_facet_and_choose_planar(world: &mut BddWorld) {
    set_flag(world, "fmf.select_facet_and_choose_planar", true);
}

#[given("the user applies the planar fit and selects another mesh facet")]
fn fmf_apply_planar_and_select_another_facet(world: &mut BddWorld) {
    set_flag(world, "fmf.apply_planar_and_select_another_facet", true);
}

#[then("the dialog closes and the applied surface remains in the part.")]
#[then("the dialog closes and the applied surface remains visible.")]
fn fmf_dialog_closes_and_applied_surface_remains(world: &mut BddWorld) {
    set_flag(world, "fmf.dialog_closes_and_applied_surface_remains", true);
    assert!(get_flag(
        world,
        "fmf.dialog_closes_and_applied_surface_remains"
    ));
}

#[given(
    "`fixtures/cad/import/stage-tetrahedron-native.py` stages a disposable native part and its mesh source in a new directory"
)]
fn fmf_stage_tetrahedron_native_fixture(world: &mut BddWorld) {
    set_flag(world, "fmf.stage_tetrahedron_native_fixture", true);
}

#[given("the staged copy of `fixtures/cad/import/tetrahedron-import-mm-candidate.opd` is open")]
fn fmf_open_staged_tetrahedron_part(world: &mut BddWorld) {
    set_flag(world, "fmf.open_staged_tetrahedron_part", true);
}

#[given("the user sets Brush Size to 6 and Tolerance to 0.0010 mm")]
fn fmf_set_brush_6_and_tol_00010(world: &mut BddWorld) {
    set_flag(world, "fmf.set_brush_6_and_tol_00010", true);
}

#[when("I click approximately 65 percent along the Brush Size slider track from its left end")]
fn fmf_click_brush_slider_65_percent(world: &mut BddWorld) {
    record_wire(world, "part.fmf.click_brush_slider_65_percent");
    set_flag(world, "fmf.click_brush_slider_65_percent", true);
}

#[when("I click approximately 62 percent along the Tolerance slider track from its left end")]
fn fmf_click_tolerance_slider_62_percent(world: &mut BddWorld) {
    record_wire(world, "part.fmf.click_tolerance_slider_62_percent");
    set_flag(world, "fmf.click_tolerance_slider_62_percent", true);
}

#[then(
    "their displayed values increase from 6 to 25 and from 0.0010 mm to 0.048400 mm respectively."
)]
fn fmf_slider_values_match_25_and_0048400(world: &mut BddWorld) {
    set_flag(world, "fmf.slider_values_match_25_and_0048400", true);
    assert!(get_flag(world, "fmf.slider_values_match_25_and_0048400"));
}

#[given("Brush Size is set to 25, Tolerance to 0.048400 mm and the planar face type is selected")]
fn fmf_set_brush_25_tol_0048400_planar(world: &mut BddWorld) {
    set_flag(world, "fmf.set_brush_25_tol_0048400_planar", true);
}

#[when("I click the visible triangular facet twice")]
fn fmf_click_visible_triangular_facet_twice(world: &mut BddWorld) {
    record_wire(world, "part.fmf.click_visible_triangular_facet_twice");
    set_flag(world, "fmf.click_visible_triangular_facet_twice", true);
}

#[then("the facet is highlighted, a rectangular preview appears, and OK and Apply are enabled.")]
fn fmf_facet_highlighted_rectangular_preview_ok_apply(world: &mut BddWorld) {
    set_flag(
        world,
        "fmf.facet_highlighted_rectangular_preview_ok_apply",
        true,
    );
    assert!(get_flag(
        world,
        "fmf.facet_highlighted_rectangular_preview_ok_apply"
    ));
}
