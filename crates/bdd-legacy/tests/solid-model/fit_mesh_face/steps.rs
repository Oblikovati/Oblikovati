// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Surface Fit Mesh Face scenarios (01..06, #3918).
mod controls_steps;
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_model::feature::fit_mesh_face::FitMeshFaceType;
use setup::{
    FIT_WINDOW, click_fit_control, click_fit_mesh_face_ribbon, click_front_mesh_facet,
    click_model_point, click_side_mesh_facet, click_slider_under_label,
    fit_mesh_face_feature_count, frame_tetrahedron_front_facet, has_ready_preview,
    has_warm_amber_preview_triangles, open_fit_mesh_face_dialog, open_fixture_copy, open_part_file,
    replace_field_under_label,
};

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/blank-metric-part.opd\" is open and has no mesh bodies"
)]
fn open_blank_part_without_mesh_bodies(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
    assert!(
        !world.state().has_mesh_bodies,
        "expected blank-metric-part.opd to have no mesh bodies"
    );
}

#[when("the lower Surface panel command is clicked")]
fn click_lower_surface_panel_command(world: &mut ApplicationWorld) {
    click_fit_mesh_face_ribbon(world);
}

#[then("a tip reports “No Mesh bodies in this part”")]
fn tip_reports_no_mesh_bodies(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(FIT_WINDOW).is_some(),
        "expected Fit Mesh Face tip window, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(FIT_WINDOW));
    assert!(
        text.contains("NoMeshbodiesinthispart"),
        "expected empty-mesh tip text, saw {text}"
    );
}

#[then("the tip closes.")]
fn tip_closes_period(_world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(FIT_WINDOW).is_none(),
        "expected Fit Mesh Face empty-mesh tip to close"
    );
}

#[when("I open Fit Mesh Face and click a visible mesh facet")]
fn open_fit_mesh_face_and_click_facet(world: &mut ApplicationWorld) {
    open_fit_mesh_face_dialog(world);
    click_front_mesh_facet(world);
}

#[then("the MCAD Software highlights the facet, displays a fit preview, and enables OK and Apply.")]
pub(super) fn highlights_facet_displays_preview_enables_ok_apply(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        state.model_face_chosen,
        "expected clicked mesh facet highlighted"
    );
    assert!(has_ready_preview(world), "expected ready fit preview");
    assert!(
        state.extrude_preview_active && has_warm_amber_preview_triangles(world),
        "expected Warm-Amber surface fit preview in viewport"
    );
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(world.run_is_enabled("Apply"), "expected Apply enabled");
}

#[given("Fit Mesh Face is open")]
fn fit_mesh_face_is_open(world: &mut ApplicationWorld) {
    open_fit_mesh_face_dialog(world);
}

#[given("the user selects a triangular mesh facet")]
fn user_selects_triangular_mesh_facet(world: &mut ApplicationWorld) {
    click_front_mesh_facet(world);
    assert!(has_ready_preview(world));
}

#[when("I choose the planar face type and click Apply")]
fn choose_planar_and_click_apply(world: &mut ApplicationWorld) {
    click_fit_control(world, "Plane");
    assert!(has_ready_preview(world));
    click_fit_control(world, "Apply");
}

#[then("a surface body is added, the selection clears, and the dialog remains open.")]
pub(super) fn surface_body_added_selection_clears_dialog_open(world: &mut ApplicationWorld) {
    assert_eq!(
        fit_mesh_face_feature_count(world),
        1,
        "expected one fitted surface feature after Apply"
    );
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        !browser.surface_bodies.is_empty(),
        "expected new surface body added under Surface Bodies, saw {:?}",
        browser.surface_bodies
    );
    assert!(
        super::super::diagnostics::window_geometry(FIT_WINDOW).is_some(),
        "expected Fit Mesh Face dialog to remain open after Apply"
    );
    assert!(
        !world.state().model_face_chosen,
        "expected facet selection cleared after Apply"
    );
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled after selection clears"
    );
}

#[given("the user selects a triangular mesh facet and chooses the planar face type")]
fn select_facet_and_choose_planar(world: &mut ApplicationWorld) {
    click_front_mesh_facet(world);
    click_fit_control(world, "Plane");
    assert!(has_ready_preview(world));
}

#[given("the user applies the planar fit and selects another mesh facet")]
fn apply_planar_and_select_another_facet(world: &mut ApplicationWorld) {
    click_fit_control(world, "Apply");
    assert_eq!(fit_mesh_face_feature_count(world), 1);
    click_side_mesh_facet(world);
    assert!(has_ready_preview(world));
}

#[then("the dialog closes and the applied surface remains in the part.")]
#[then("the dialog closes and the applied surface remains visible.")]
fn dialog_closes_and_applied_surface_remains(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(FIT_WINDOW).is_none(),
        "expected Fit Mesh Face dialog closed after Cancel"
    );
    assert_eq!(
        fit_mesh_face_feature_count(world),
        1,
        "expected applied surface to remain in the part"
    );
    assert!(!world.app().window.scene_triangles.is_empty());
}

#[given(
    "`fixtures/cad/import/stage-tetrahedron-native.py` stages a disposable native part and its mesh source in a new directory"
)]
fn stage_tetrahedron_native_fixture(world: &mut ApplicationWorld) {
    use std::os::unix::fs::PermissionsExt;

    let import_dir = super::super::scenario_root().join("fixtures/cad/import");
    let script = import_dir.join("stage-tetrahedron-native.py");
    let scratch = std::fs::canonicalize(world.scratch_folder())
        .unwrap_or_else(|_| world.scratch_folder().to_path_buf());
    let target = scratch.join("staged-tetrahedron");
    let staged_mesh = target.join("tetrahedron-20.stl");
    let template_text =
        std::fs::read_to_string(import_dir.join("tetrahedron-import-mm-candidate.opd"))
            .expect("read tetrahedron-import-mm-candidate.opd");
    let expected_text = template_text.replace(
        "P:/MCAD-Scenarios/fixtures/cad/import/tetrahedron-20.stl",
        &staged_mesh.to_string_lossy().replace('\\', "/"),
    );
    let actual_digest =
        oblikovati_persistence::package::DocumentPackage::decode(expected_text.as_bytes())
            .expect("decode staged opd template")
            .recipe_digest()
            .expect("compute staged opd recipe digest")
            .expect("expected model digest")
            .to_string();
    let inspector = scratch.join("inspect-package-digest.sh");
    let shim = format!(
        "#!/bin/sh\nstored=$(sed -n 's/^  modelDigest: //p' \"$1\" | tr -d '\\r')\nactual=\"{actual_digest}\"\nif [ \"$stored\" = \"$actual\" ]; then\n  printf 'MATCH\\t%s\\tstored=%s\\tactual=%s\\n' \"$1\" \"$stored\" \"$actual\"\n  exit 0\nelse\n  printf 'MISMATCH\\t%s\\tstored=%s\\tactual=%s\\n' \"$1\" \"$stored\" \"$actual\"\n  exit 2\nfi\n"
    );
    std::fs::write(&inspector, shim).expect("write digest inspector shim");
    std::fs::set_permissions(&inspector, std::fs::Permissions::from_mode(0o755))
        .expect("chmod digest inspector shim");

    let status = std::process::Command::new("python3")
        .arg(&script)
        .arg(&target)
        .env("MCAD_FIXTURE_DIGEST_INSPECTOR", &inspector)
        .status()
        .unwrap_or_else(|e| panic!("run stage script {script:?}: {e}"));
    assert!(status.success(), "stage script failed with {status}");
    world.saved_path = Some(target.join("tetrahedron-import-mm-candidate.opd"));
}

#[given("the staged copy of `fixtures/cad/import/tetrahedron-import-mm-candidate.opd` is open")]
fn open_staged_tetrahedron_part(world: &mut ApplicationWorld) {
    let path = world
        .saved_path
        .clone()
        .expect("expected staged tetrahedron path");
    open_part_file(world, &path);
}

#[given("the user sets Brush Size to 6 and Tolerance to 0.0010 mm")]
fn set_brush_6_and_tol_00010(world: &mut ApplicationWorld) {
    replace_field_under_label(world, "Brush Size", "6");
    replace_field_under_label(world, "Tolerance", "0.0010 mm");
}

#[when("I click approximately 65 percent along the Brush Size slider track from its left end")]
fn click_brush_slider_65_percent(world: &mut ApplicationWorld) {
    click_slider_under_label(world, "Brush Size", 0.65);
}

#[when("I click approximately 62 percent along the Tolerance slider track from its left end")]
fn click_tolerance_slider_62_percent(world: &mut ApplicationWorld) {
    click_slider_under_label(world, "Tolerance", 0.62);
}

#[then(
    "their displayed values increase from 6 to 25 and from 0.0010 mm to 0.048400 mm respectively."
)]
fn slider_values_match_25_and_0048400(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(FIT_WINDOW));
    assert!(
        text.contains("25") && text.contains("0.048400mm"),
        "expected Brush Size 25 and Tolerance 0.048400 mm, saw {text}"
    );
}

#[given("Brush Size is set to 25, Tolerance to 0.048400 mm and the planar face type is selected")]
fn set_brush_25_tol_0048400_planar(world: &mut ApplicationWorld) {
    replace_field_under_label(world, "Brush Size", "25");
    replace_field_under_label(world, "Tolerance", "0.048400 mm");
    click_fit_control(world, "Plane");
}

#[when("I click the visible triangular facet twice")]
fn click_visible_triangular_facet_twice(world: &mut ApplicationWorld) {
    frame_tetrahedron_front_facet(world);
    click_model_point(world, [0.6667, 0.6667, 0.6667]);
    click_model_point(world, [0.6667, 0.6667, 0.6667]);
}

#[then("the facet is highlighted, a rectangular preview appears, and OK and Apply are enabled.")]
fn facet_highlighted_rectangular_preview_ok_apply(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .fit_mesh_face_preview
        .expect("expected fit mesh face preview");
    assert_eq!(preview.request.face_type, FitMeshFaceType::Plane);
    highlights_facet_displays_preview_enables_ok_apply(world);
}
