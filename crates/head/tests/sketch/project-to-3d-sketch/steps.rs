// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `features/sketch/project-to-3d-sketch/scenario.feature`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiOriginPlaneKind, GuiProjectTo3dTarget, GuiSketchProjectGeometryMode,
    PROJECT_TO_3D_DIALOG_TITLE,
};

#[given(
    "it contains a 30 mm diameter cylinder centered at (5, 6.2) mm within displayed precision from Z -12 mm to Z -9.617 mm"
)]
fn given_cylinder_geometry(world: &mut ApplicationWorld) {
    let state = world.state();
    let bodies = &state.browser.as_ref().expect("expected browser").bodies;
    assert_eq!(
        bodies.len(),
        1,
        "expected 1 solid body in candidate fixture"
    );
}

#[given(
    "Sketch3 on XY contains concentric circles centered at (5, 6.2) mm of diameters 8 mm and 4 mm"
)]
fn given_sketch3_concentric_circles(world: &mut ApplicationWorld) {
    let doc = h::active_doc(world);
    let id = h::sketch_id_by_name(world, "Sketch3");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let sketch = session
        .snapshot()
        .sketches
        .sketches()
        .iter()
        .find(|s| s.id() == id)
        .expect("expected Sketch3");
    let circles = sketch.geometry().circles();
    assert_eq!(circles.len(), 2, "expected 2 concentric circles in Sketch3");
    let mut radii: Vec<f64> = circles.iter().map(|c| c.radius * 20.0).collect();
    radii.sort_by(|a, b| a.total_cmp(b));
    assert!(
        (radii[0] - 4.0).abs() < 1e-3,
        "expected 4 mm circle, got {}",
        radii[0]
    );
    assert!(
        (radii[1] - 8.0).abs() < 1e-3,
        "expected 8 mm circle, got {}",
        radii[1]
    );
}

#[given("an empty 3D Sketch1 is present")]
fn given_empty_3d_sketch1(world: &mut ApplicationWorld) {
    let doc = h::active_doc(world);
    let id = h::sketch_id_by_name(world, "3D Sketch1");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let spatial = session
        .snapshot()
        .sketches
        .spatial(id)
        .expect("expected 3D Sketch1");
    assert!(
        spatial.lines().is_empty() && spatial.circles().is_empty(),
        "expected 3D Sketch1 to be empty"
    );
}

#[given("Sketch3 and the circular solid target face at Z -9.617 mm are visible")]
fn given_sketch3_and_target_face_visible(world: &mut ApplicationWorld) {
    let state = world.state();
    let browser = state.browser.as_ref().expect("expected browser");
    assert!(
        browser
            .sketches
            .iter()
            .any(|s| s.name == "Sketch3" && s.visible),
        "expected Sketch3 visible"
    );
    assert!(
        browser.bodies.first().is_some_and(|b| b.visible),
        "expected Solid1 visible"
    );
}

#[given("Sketch3 is active for editing")]
fn given_sketch3_active(world: &mut ApplicationWorld) {
    h::edit_planar_sketch(world, "Sketch3");
}

#[given("the user opens Project to 3D Sketch")]
#[when("the user opens Project to 3D Sketch")]
fn step_open_project_to_3d(world: &mut ApplicationWorld) {
    h::open_project_to_3d(world);
}

#[when("the user opens Project to 3D Sketch without selecting a target")]
#[when("the user opens Project to 3D Sketch without a target")]
fn when_open_project_to_3d_without_target(world: &mut ApplicationWorld) {
    h::open_project_to_3d(world);
}

#[given("no target is selected")]
fn given_no_target_selected(world: &mut ApplicationWorld) {
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectTo3d(status))
                if status.target == GuiProjectTo3dTarget::None
        ),
        "expected no target selected"
    );
}

#[when("the user edits `Sketch3` and opens Project to 3D Sketch")]
fn when_edit_sketch3_and_open_project_to_3d(world: &mut ApplicationWorld) {
    h::edit_planar_sketch(world, "Sketch3");
    h::open_project_to_3d(world);
}

#[when("the user selects the circular target face and accepts the dialog")]
fn when_select_target_face_and_accept(world: &mut ApplicationWorld) {
    h::select_target_face(world);
    h::click_dialog_button(world, "OK");
}

#[when("the user selects the visible planar circular face")]
fn when_select_visible_planar_circular_face(world: &mut ApplicationWorld) {
    h::select_target_face(world);
}

#[when("the user finishes `Sketch3`")]
fn when_finish_sketch3(world: &mut ApplicationWorld) {
    h::finish_planar_sketch(world);
}

#[when("the user cancels before selecting a target")]
fn when_cancel_before_selecting_target(world: &mut ApplicationWorld) {
    h::click_dialog_button(world, "Cancel");
}

#[then("the browser contains `3D Sketch2` with a `Project from Sketch3` child")]
fn then_browser_contains_3d_sketch2_and_child(world: &mut ApplicationWorld) {
    {
        let state = world.state();
        let browser = state.browser.as_ref().expect("expected browser");
        let sketch2 = browser
            .sketches
            .iter()
            .find(|s| s.name == "3D Sketch2")
            .expect("expected 3D Sketch2 in browser");
        assert!(
            browser
                .projected_2d_sketches
                .iter()
                .any(|row| row.sketch == sketch2.id && row.label == "Project from Sketch3"),
            "expected `Project from Sketch3` child under `3D Sketch2`"
        );
    }
    world.expect_text("3D Sketch2");
    world.expect_text("Project from Sketch3");
}

#[then("no `Project from Sketch3` child is added to the browser")]
fn then_no_project_from_sketch3_added(world: &mut ApplicationWorld) {
    assert!(
        !h::has_projection_child(world, "Project from Sketch3"),
        "expected no `Project from Sketch3` child in browser"
    );
    assert!(
        diagnostics::window_geometry(PROJECT_TO_3D_DIALOG_TITLE).is_none(),
        "expected Project to 3D Sketch dialog to be closed"
    );
}

#[then("the selected-face badge shows one face")]
fn then_selected_face_badge_shows_one_face(world: &mut ApplicationWorld) {
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectTo3d(status))
                if status.target == GuiProjectTo3dTarget::Face { count: 1 }
        ),
        "expected 1 selected face"
    );
    world.expect_text("1 Face");
}

#[then("the Faces selector is active")]
fn then_faces_selector_active(world: &mut ApplicationWorld) {
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectTo3d(status)) if status.faces_selector_active
        ),
        "expected Faces selector active"
    );
    world.expect_text("Faces");
}

#[when("the user expands Origin and selects XZ Plane")]
fn when_expand_origin_and_select_xz_plane(world: &mut ApplicationWorld) {
    if !world.shows("XZ Plane") {
        world.click_text("Origin");
        world.pump(Vec::new());
    }
    world.click_text("XZ Plane");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("its row and edge-on reference are highlighted and OK becomes enabled")]
fn then_xz_plane_highlighted_and_ok_enabled(world: &mut ApplicationWorld) {
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectTo3d(status))
                if status.target == GuiProjectTo3dTarget::OriginPlane(GuiOriginPlaneKind::Xz)
                    && status.can_ok()
        ),
        "expected XZ Plane target selected and OK enabled"
    );
    assert!(
        world.run_is_enabled("OK"),
        "expected OK button to be enabled after selecting XZ Plane"
    );
    let overlays = world
        .app()
        .owner
        .datum_planes_for_view_test()
        .expect("datum overlays");
    assert!(
        !overlays.planes.is_empty() && overlays.axes.iter().any(|a| a.selected),
        "expected selected-plane edge-on reference highlight in viewport"
    );
}

#[then("the dialog and selected-plane display disappear without adding a projection child")]
fn then_dialog_and_plane_disappear(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(PROJECT_TO_3D_DIALOG_TITLE).is_none(),
        "expected Project to 3D Sketch dialog closed"
    );
    assert!(
        !h::has_projection_child(world, "Project from Sketch3"),
        "expected no projection child added"
    );
    let overlays = world
        .app()
        .owner
        .datum_planes_for_view_test()
        .expect("datum overlays");
    assert!(
        overlays.planes.is_empty(),
        "expected selected-plane display cleared after Cancel"
    );
}
