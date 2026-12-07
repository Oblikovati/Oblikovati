// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Fit Mesh Face controls, validation, repeat, and redefine (07..16, #3918).
use super::super::super::*;
use super::setup::{
    FIT_WINDOW, REDEFINE_WINDOW, click_fit_control, click_front_mesh_facet, click_popup_item,
    fit_mesh_face_feature_count, focus_field_under_label, has_ready_preview,
    has_warm_amber_preview_triangles, open_fit_mesh_face_dialog, open_tolerance_menu,
    replace_field_under_label, right_click_surface1_in_browser,
};
use super::{
    highlights_facet_displays_preview_enables_ok_apply,
    surface_body_added_selection_clears_dialog_open,
};
use cucumber::{given, then, when};
use oblikovati_model::feature::fit_mesh_face::FitMeshFaceType;

#[given(
    "the user sets Brush Size to 25, Tolerance to 0.048400 mm and selects the sphere-shaped face type"
)]
fn set_brush_25_tol_0048400_sphere(world: &mut ApplicationWorld) {
    replace_field_under_label(world, "Brush Size", "25");
    replace_field_under_label(world, "Tolerance", "0.048400 mm");
    click_fit_control(world, "Sphere");
}

#[when("I cancel and reopen Fit Mesh Face in the same session")]
fn cancel_and_reopen_fit_mesh_face(world: &mut ApplicationWorld) {
    click_fit_control(world, "Cancel");
    assert!(super::super::super::diagnostics::window_geometry(FIT_WINDOW).is_none());
    open_fit_mesh_face_dialog(world);
}

#[then("the dialog displays 25, 0.048400 mm and the sphere-shaped face type.")]
fn dialog_displays_retained_settings(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text(FIT_WINDOW));
    assert!(
        text.contains("25") && text.contains("0.048400mm") && text.contains("FaceType:Sphere"),
        "expected retained 25, 0.048400 mm, and Sphere face type, saw {text}"
    );
}

#[given("OK and Apply are enabled")]
fn ok_and_apply_are_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(world.run_is_enabled("Apply"), "expected Apply enabled");
}

#[when("I replace Brush Size with 0")]
fn replace_brush_size_with_zero(world: &mut ApplicationWorld) {
    replace_field_under_label(world, "Brush Size", "0");
}

#[then("0 is displayed in red and OK and Apply are disabled")]
fn zero_displayed_red_and_ok_apply_disabled(world: &mut ApplicationWorld) {
    let run = world.run_in_window(FIT_WINDOW, "0");
    assert!(
        run.color[0] > 170 && run.color[1] < 130 && run.color[2] < 130,
        "expected red text for 0, got rgb {:?}",
        run.color
    );
    assert!(!world.run_is_enabled("OK"), "expected OK disabled");
    assert!(!world.run_is_enabled("Apply"), "expected Apply disabled");
}

#[then("the existing preview remains visible.")]
fn existing_preview_remains_visible(world: &mut ApplicationWorld) {
    assert!(
        world.state().extrude_preview_active && has_warm_amber_preview_triangles(world),
        "expected existing preview to remain visible"
    );
}

#[when("I replace Tolerance with 0")]
fn replace_tolerance_with_zero(world: &mut ApplicationWorld) {
    replace_field_under_label(world, "Tolerance", "0");
}

#[then("OK and Apply are disabled and the planar preview remains visible.")]
fn ok_apply_disabled_planar_preview_remains(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("OK"), "expected OK disabled");
    assert!(!world.run_is_enabled("Apply"), "expected Apply disabled");
    existing_preview_remains_visible(world);
}

#[given("the user enters zero Tolerance and confirmation is disabled")]
fn enter_zero_tolerance_and_disabled(world: &mut ApplicationWorld) {
    replace_tolerance_with_zero(world);
    ok_apply_disabled_planar_preview_remains(world);
}

#[when("I replace it with 0.01 mm")]
fn replace_tolerance_with_001_mm(world: &mut ApplicationWorld) {
    replace_field_under_label(world, "Tolerance", "0.01 mm");
}

#[then("the dialog closes and Surface1 appears in the model browser.")]
fn dialog_closes_and_surface1_appears(world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry(FIT_WINDOW).is_none(),
        "expected Fit Mesh Face dialog closed after OK"
    );
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Surface1"),
        "expected Surface1 in browser features, saw {:?}",
        browser.features
    );
    let model = super::super::super::world::squeezed(&world.window_text("Model"));
    assert!(
        model.contains("Surface1"),
        "expected Surface1 visible in Model browser, saw {model}"
    );
}

#[given(
    "the user opens Fit Mesh Face, selects a triangular facet, chooses the planar type and accepts it with tolerance 0.01 mm"
)]
fn create_surface1_planar_001_mm(world: &mut ApplicationWorld) {
    open_fit_mesh_face_dialog(world);
    click_front_mesh_facet(world);
    click_fit_control(world, "Plane");
    replace_field_under_label(world, "Tolerance", "0.01 mm");
    assert!(has_ready_preview(world));
    click_fit_control(world, "OK");
    dialog_closes_and_surface1_appears(world);
}

#[when("I right-click Surface1 and choose Repeat Fit Mesh Face")]
fn right_click_surface1_choose_repeat(world: &mut ApplicationWorld) {
    right_click_surface1_in_browser(world);
    click_popup_item(world, "Repeat Fit Mesh Face");
}

#[then(
    "the Fit Mesh Face dialog opens with no facet selected and the retained tolerance of 0.01 mm."
)]
fn dialog_reopens_no_facet_retained_001_mm(world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry(FIT_WINDOW).is_some(),
        "expected Fit Mesh Face dialog open after Repeat"
    );
    assert!(
        !world.state().model_face_chosen,
        "expected no facet selected after Repeat Fit Mesh Face"
    );
    let text = super::super::super::world::squeezed(&world.window_text(FIT_WINDOW));
    assert!(
        text.contains("0.01mm"),
        "expected retained 0.01 mm tolerance, saw {text}"
    );
}

#[given("the user selects a visible triangular facet and its preview is shown")]
fn select_visible_facet_preview_shown(world: &mut ApplicationWorld) {
    click_front_mesh_facet(world);
    highlights_facet_displays_preview_enables_ok_apply(world);
}

#[when("I choose the rightmost Face Type icon and click Apply")]
fn choose_rightmost_face_type_and_apply(world: &mut ApplicationWorld) {
    click_fit_control(world, "Free");
    let preview = world
        .state()
        .fit_mesh_face_preview
        .expect("expected Freeform fit preview");
    assert_eq!(preview.request.face_type, FitMeshFaceType::Freeform);
    assert!(has_ready_preview(world));
    click_fit_control(world, "Apply");
}

#[then("the preview becomes a visible surface, the selection clears, and the dialog stays open")]
fn preview_becomes_visible_surface_selection_clears(world: &mut ApplicationWorld) {
    surface_body_added_selection_clears_dialog_open(world);
}

#[given(
    "the user creates a planar fit at tolerance 0.048400 mm, accepts it and reopens Fit Mesh Face"
)]
fn create_planar_fit_0048400_and_reopen(world: &mut ApplicationWorld) {
    open_fit_mesh_face_dialog(world);
    click_front_mesh_facet(world);
    click_fit_control(world, "Plane");
    replace_field_under_label(world, "Tolerance", "0.048400 mm");
    assert!(has_ready_preview(world));
    click_fit_control(world, "OK");
    dialog_closes_and_surface1_appears(world);
    open_fit_mesh_face_dialog(world);
    replace_field_under_label(world, "Tolerance", "0.01 mm");
}

#[given("0.048400 mm appears in the tolerance menu")]
fn tolerance_0048400_in_menu(world: &mut ApplicationWorld) {
    open_tolerance_menu(world);
    assert!(
        world.frame.runs.iter().any(|run| {
            world.frame.is_popup_row(run)
                && super::super::super::world::squeezed(&run.text) == "0.048400mm"
        }),
        "expected 0.048400 mm in tolerance menu, saw {}",
        world.text()
    );
}

#[when("I choose that value")]
fn choose_0048400_from_menu(world: &mut ApplicationWorld) {
    click_popup_item(world, "0.048400 mm");
}

#[then("the Tolerance field displays 0.048400 mm.")]
fn tolerance_field_displays_0048400(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text(FIT_WINDOW));
    assert!(
        text.contains("0.048400mm"),
        "expected Tolerance field to display 0.048400 mm, saw {text}"
    );
}

#[given("the user focuses the Tolerance field without selecting a triangular facet")]
fn focus_tolerance_without_selecting_facet(world: &mut ApplicationWorld) {
    focus_field_under_label(world, "Tolerance");
    assert!(!world.state().model_face_chosen);
}

#[when("I activate Mesh Facets and click the triangle")]
fn activate_mesh_facets_and_click_triangle(world: &mut ApplicationWorld) {
    click_fit_control(world, "Mesh Facets");
    click_front_mesh_facet(world);
}

#[then("the triangle is highlighted.")]
fn triangle_is_highlighted(world: &mut ApplicationWorld) {
    assert!(
        world.state().model_face_chosen,
        "expected triangle highlighted after activating Mesh Facets"
    );
}

#[given("the user selects a triangular facet using the ring-shaped icon")]
fn select_facet_using_ring_shaped_icon(world: &mut ApplicationWorld) {
    click_fit_control(world, "Torus");
    click_front_mesh_facet(world);
    let preview = world
        .state()
        .fit_mesh_face_preview
        .expect("expected Torus preview state");
    assert_eq!(preview.request.face_type, FitMeshFaceType::Torus);
    assert!(world.state().model_face_chosen);
}

#[when("I choose the planar icon")]
fn choose_planar_icon(world: &mut ApplicationWorld) {
    click_fit_control(world, "Plane");
}

#[then("the selection remains and a rectangular preview appears")]
fn selection_remains_and_rectangular_preview(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .fit_mesh_face_preview
        .expect("expected planar preview after switching from Torus");
    assert_eq!(preview.request.face_type, FitMeshFaceType::Plane);
    assert!(!preview.request.facets.is_empty());
    assert!(world.state().model_face_chosen);
    assert!(has_ready_preview(world));
    assert!(has_warm_amber_preview_triangles(world));
}

#[then("the dialog closes without applying the preview.")]
fn dialog_closes_without_applying(world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry(FIT_WINDOW).is_none(),
        "expected Fit Mesh Face dialog closed on Escape"
    );
    assert_eq!(
        fit_mesh_face_feature_count(world),
        0,
        "expected no fitted surface committed on Escape"
    );
}

#[when("I choose Redefine from Surface1 context menu")]
fn choose_redefine_from_surface1_menu(world: &mut ApplicationWorld) {
    right_click_surface1_in_browser(world);
    click_popup_item(world, "Redefine");
}

#[then("a Properties panel presents a Bodies selector and checked Delete Original")]
fn redefine_panel_presents_bodies_and_checked_delete_original(world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry(REDEFINE_WINDOW).is_some(),
        "expected Redefine Properties panel open, saw {}",
        world.text()
    );
    let text = super::super::super::world::squeezed(&world.window_text(REDEFINE_WINDOW));
    assert!(
        text.contains("Bodies") && text.contains("DeleteOriginal"),
        "expected Bodies and Delete Original in Redefine panel, saw {text}"
    );
    let checkbox = world
        .run_in_window(REDEFINE_WINDOW, "DeleteOriginal")
        .clone();
    assert!(
        super::super::super::diagnostics::run_is_checked(&world.frame, &checkbox),
        "expected Delete Original checkbox checked"
    );
}

#[then("OK is disabled before a body is selected")]
fn redefine_ok_disabled_before_body_selected(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled in Redefine panel before a body is selected"
    );
}

#[then("the panel closes.")]
fn redefine_panel_closes(_world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry(REDEFINE_WINDOW).is_none()
            && super::super::super::diagnostics::window_geometry("Composite1").is_none(),
        "expected Redefine panel closed after Cancel"
    );
    assert!(
        super::super::super::diagnostics::window_geometry("Bend Part").is_none(),
        "expected Bend Part panel closed after Cancel"
    );
}
