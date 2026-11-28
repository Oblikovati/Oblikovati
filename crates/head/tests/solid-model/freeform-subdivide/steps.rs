// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Freeform Subdivide scenarios (#3918).
use super::super::*;
use super::solid_freeform_box::setup::{
    assert_box_preview_ready, click_box_control, click_control_in_window, click_viewport_center,
    count_color_triangles, expand_origin_and_click_xy_plane, open_box_command,
    replace_field_in_window,
};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformSubdivideMode, GuiFreeformSubdividePreview};

const SUBDIVIDE_WINDOW: &str = "Subdivide";
const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 1.0];
const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
const PREVIEW_LINE: [f32; 4] = [0.18, 0.83, 0.75, 1.0];

fn open_subdivide_command(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Subdivide") {
        let center = world.run("Subdivide").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "Edit") {
        let panel = world.run("Edit").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("Subdivide").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected Subdivide or Edit panel in Freeform ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(SUBDIVIDE_WINDOW).is_some(),
        "expected Subdivide dialog to open, saw {}",
        world.text()
    );
}

fn click_freeform_face_at(world: &mut ApplicationWorld, model_pt: [f64; 3]) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, model_pt)
        .unwrap_or_else(|e| panic!("model_pixel({model_pt:?}): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the user creates a default freeform Box and enters Freeform editing")]
fn given_default_freeform_box_in_freeform_editing(world: &mut ApplicationWorld) {
    open_box_command(world);
    expand_origin_and_click_xy_plane(world);
    click_viewport_center(world);
    assert_box_preview_ready(world);
    click_box_control(world, "OK");
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform editing context after accepting default Box"
    );
}

#[when("the user chooses Subdivide")]
fn when_user_chooses_subdivide(world: &mut ApplicationWorld) {
    open_subdivide_command(world);
}

#[then("the dialog requests Faces and shows Width 2, Length 2, and Simple mode")]
fn then_subdivide_defaults(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SUBDIVIDE_WINDOW));
    assert!(
        text.contains("SelectFaces") || text.contains("Faces"),
        "expected Faces request in Subdivide dialog, saw {text}"
    );
    assert!(
        text.contains("Width2-+"),
        "expected Width 2 in Subdivide dialog, saw {text}"
    );
    assert!(
        text.contains("Length2-+"),
        "expected Length 2 in Subdivide dialog, saw {text}"
    );
    assert!(
        text.contains("Mode:Simple"),
        "expected Simple mode in Subdivide dialog, saw {text}"
    );
}

#[given("Subdivide is open with no selected face")]
fn given_subdivide_open_no_face(world: &mut ApplicationWorld) {
    open_subdivide_command(world);
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled initially"
    );
}

#[when("the user selects a freeform face")]
fn when_user_selects_freeform_face(world: &mut ApplicationWorld) {
    click_freeform_face_at(world, [-1.875, -1.25, 2.5]);
}

#[then("OK is enabled and a subdivision preview appears")]
fn then_ok_enabled_and_subdivision_preview_appears(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_subdivide_preview
        .expect("expected freeform_subdivide_preview after selecting face");
    assert_eq!(preview.result, GuiFreeformSubdividePreview::Ready);
    assert!(
        !preview.request.faces.is_empty(),
        "expected at least one selected face in preview request"
    );
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        count_color_triangles(world, PREVIEW_LINE) > 0,
        "expected highlighted subdivision preview lines"
    );
    assert!(
        count_color_triangles(world, PURPLE) > 768,
        "expected subdivided preview purple triangles > 768, saw {}",
        count_color_triangles(world, PURPLE)
    );
}

#[when("the user increases Width to 3")]
fn when_user_increases_width_to_3(world: &mut ApplicationWorld) {
    let before_purple = count_color_triangles(world, PURPLE);
    replace_field_in_window(world, SUBDIVIDE_WINDOW, "Width", "3");
    let preview = world
        .state()
        .freeform_subdivide_preview
        .expect("expected preview after setting Width to 3");
    assert_eq!(preview.request.width, 3);
    assert!(
        count_color_triangles(world, PURPLE) > before_purple,
        "expected Width 3 preview to increase triangle density ({} > {before_purple})",
        count_color_triangles(world, PURPLE)
    );
}

#[then("Width displays 3")]
fn then_width_displays_3(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SUBDIVIDE_WINDOW));
    assert!(
        text.contains("Width3-+"),
        "expected Width 3 in Subdivide dialog, saw {text}"
    );
}

#[given("Subdivide is open with a face selected, Width 3, and Length 2")]
fn given_subdivide_open_face_w3_l2(world: &mut ApplicationWorld) {
    open_subdivide_command(world);
    click_freeform_face_at(world, [-1.875, -1.25, 2.5]);
    replace_field_in_window(world, SUBDIVIDE_WINDOW, "Width", "3");
    let preview = world
        .state()
        .freeform_subdivide_preview
        .expect("expected preview");
    assert_eq!(preview.request.width, 3);
    assert_eq!(preview.request.length, 2);
    assert_eq!(preview.request.mode, GuiFreeformSubdivideMode::Simple);
}

#[when("the user selects Exact")]
fn when_user_selects_exact(world: &mut ApplicationWorld) {
    click_control_in_window(world, SUBDIVIDE_WINDOW, "Exact");
}

#[then("the displayed subdivision changes")]
fn then_displayed_subdivision_changes(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_subdivide_preview
        .expect("expected preview after selecting Exact");
    assert_eq!(preview.request.mode, GuiFreeformSubdivideMode::Exact);
    let purple = count_color_triangles(world, PURPLE);
    assert!(
        purple > 928,
        "expected Exact mode to propagate splits beyond Simple 3x2 (928 tris), saw {purple}"
    );
    let preview_lines = count_color_triangles(world, PREVIEW_LINE);
    assert!(
        preview_lines > 0,
        "expected Exact mode subdivision preview lines, saw {preview_lines}"
    );
}

#[then("the denser grid remains visible in Freeform")]
fn then_denser_grid_remains_visible_in_freeform(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(state.authoring, GuiAuthoringContext::Freeform);
    assert!(
        state.freeform_subdivide_preview.is_none(),
        "expected subdivide preview cleared after OK"
    );
    let purple = count_color_triangles(world, PURPLE);
    let subdiv_lines = count_color_triangles(world, SUBDIV_LINE);
    assert!(
        purple > 928,
        "expected accepted denser Exact subdivision (> 928 purple tris) to remain visible, saw {purple}"
    );
    assert!(
        subdiv_lines > 450,
        "expected denser subdivision grid lines (> 450 tris) to remain visible, saw {subdiv_lines}"
    );
}

#[given("a prior subdivision has been accepted on the form")]
fn given_prior_subdivision_accepted(world: &mut ApplicationWorld) {
    given_subdivide_open_face_w3_l2(world);
    click_control_in_window(world, SUBDIVIDE_WINDOW, "Exact");
    click_control_in_window(world, SUBDIVIDE_WINDOW, "OK");
    then_denser_grid_remains_visible_in_freeform(world);
}

#[given("Subdivide is reopened with another face selected")]
fn given_subdivide_reopened_another_face(world: &mut ApplicationWorld) {
    let accepted_purple = count_color_triangles(world, PURPLE);
    open_subdivide_command(world);
    then_subdivide_defaults(world);
    click_freeform_face_at(world, [1.875, 1.25, 2.5]);
    let preview = world
        .state()
        .freeform_subdivide_preview
        .expect("expected preview after selecting second face");
    assert_eq!(preview.result, GuiFreeformSubdividePreview::Ready);
    assert!(
        count_color_triangles(world, PURPLE) > accepted_purple,
        "expected second face preview to add triangles beyond accepted form ({} > {accepted_purple})",
        count_color_triangles(world, PURPLE)
    );
}

#[then("the prior form remains visible")]
fn then_prior_form_remains_visible(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(state.authoring, GuiAuthoringContext::Freeform);
    assert!(
        state.freeform_subdivide_preview.is_none(),
        "expected subdivide preview cleared after Cancel"
    );
    assert_eq!(
        count_color_triangles(world, PREVIEW_LINE),
        0,
        "expected preview highlight lines removed after Cancel"
    );
    let purple = count_color_triangles(world, PURPLE);
    assert!(
        purple > 928,
        "expected previously accepted subdivided form (> 928 purple tris) to remain visible, saw {purple}"
    );
}
