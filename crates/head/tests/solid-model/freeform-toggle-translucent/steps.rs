// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Toggle Translucent scenarios (#3918).
use super::super::*;
use super::solid_freeform_box::setup::{
    assert_box_preview_ready, click_box_control, click_viewport_center,
    expand_origin_and_click_xy_plane, open_box_command, reopen_form1_for_editing,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;

const PURPLE_OPAQUE: [f32; 4] = [0.54, 0.34, 0.72, 1.0];
const PURPLE_TRANSLUCENT: [f32; 4] = [0.54, 0.34, 0.72, 0.35];
const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
const TRANSLUCENT_MESH_LINE: [f32; 4] = [0.36, 0.20, 0.56, 0.90];

fn count_exact_rgba(world: &mut ApplicationWorld, target: [f32; 4]) -> usize {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| {
            (tri.color[0] - target[0]).abs() < 0.03
                && (tri.color[1] - target[1]).abs() < 0.03
                && (tri.color[2] - target[2]).abs() < 0.03
                && (tri.color[3] - target[3]).abs() < 0.05
        })
        .count()
}

fn click_toggle_translucent(world: &mut ApplicationWorld) {
    if world
        .frame
        .runs
        .iter()
        .any(|r| r.text == "ToggleTranslucent")
    {
        let center = world.run("ToggleTranslucent").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "Tools") {
        let panel = world.run("Tools").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("ToggleTranslucent").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected ToggleTranslucent or Tools in Freeform ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn assert_translucent_active(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(state.authoring, GuiAuthoringContext::Freeform);
    assert!(
        state.freeform_translucent,
        "expected freeform_translucent to be true"
    );
    let translucent_surfaces = count_exact_rgba(world, PURPLE_TRANSLUCENT);
    let opaque_surfaces = count_exact_rgba(world, PURPLE_OPAQUE);
    let extra_mesh_lines = count_exact_rgba(world, TRANSLUCENT_MESH_LINE);
    assert!(
        translucent_surfaces > 100,
        "expected translucent purple form surface triangles, saw {translucent_surfaces}"
    );
    assert_eq!(
        opaque_surfaces, 0,
        "expected no opaque purple surface triangles while translucent"
    );
    assert!(
        extra_mesh_lines > 500,
        "expected additional mesh lines visible through translucent form, saw {extra_mesh_lines}"
    );
}

#[given(
    "the user creates a freeform box using the captured default setup: 75 mm length, 50 mm width, 25 mm height, two faces in each axis, and symmetry off"
)]
fn given_creates_default_freeform_box(world: &mut ApplicationWorld) {
    open_box_command(world);
    expand_origin_and_click_xy_plane(world);
    click_viewport_center(world);
    assert_box_preview_ready(world);
    click_box_control(world, "OK");
    world.pump(Vec::new());
}

#[given("the freeform is being edited in its opaque appearance")]
fn given_freeform_edited_in_opaque_appearance(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform editing context"
    );
    assert!(
        !state.freeform_translucent,
        "expected freeform_translucent to start false"
    );
    assert!(
        count_exact_rgba(world, PURPLE_OPAQUE) > 100,
        "expected opaque purple form surface triangles"
    );
    assert!(
        count_exact_rgba(world, SUBDIV_LINE) > 100,
        "expected surface subdivision grid lines"
    );
    assert_eq!(
        count_exact_rgba(world, TRANSLUCENT_MESH_LINE),
        0,
        "expected no additional translucent mesh lines while opaque"
    );
}

#[given("Toggle Translucent has been clicked once and the translucent appearance is active")]
fn given_toggle_translucent_active(world: &mut ApplicationWorld) {
    click_toggle_translucent(world);
    assert_translucent_active(world);
}

#[when("Toggle Translucent is clicked")]
#[when("Toggle Translucent is clicked again")]
fn when_toggle_translucent_clicked(world: &mut ApplicationWorld) {
    click_toggle_translucent(world);
}

#[then("additional mesh lines become visible through the form")]
fn then_additional_mesh_lines_visible(world: &mut ApplicationWorld) {
    assert_translucent_active(world);
}

#[then("no dialog opens")]
fn then_no_dialog_opens(_world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry("Box").is_none(),
        "expected no Box dialog to open"
    );
    assert!(
        super::super::diagnostics::window_geometry("Toggle Translucent").is_none(),
        "expected no Toggle Translucent dialog to open"
    );
    assert!(
        super::super::diagnostics::window_geometry("Properties").is_none(),
        "expected no Properties dialog to open"
    );
}

#[then("the previous opaque appearance returns")]
fn then_previous_opaque_appearance_returns(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(state.authoring, GuiAuthoringContext::Freeform);
    assert!(
        !state.freeform_translucent,
        "expected freeform_translucent to return to false"
    );
    assert!(
        count_exact_rgba(world, PURPLE_OPAQUE) > 100,
        "expected opaque purple form surface triangles to return"
    );
    assert_eq!(
        count_exact_rgba(world, PURPLE_TRANSLUCENT),
        0,
        "expected translucent purple surface triangles cleared"
    );
    assert_eq!(
        count_exact_rgba(world, TRANSLUCENT_MESH_LINE),
        0,
        "expected additional translucent mesh lines cleared"
    );
}

#[when("Freeform is finished")]
fn when_freeform_is_finished(world: &mut ApplicationWorld) {
    let center = world.run("FinishFreeform").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Part,
        "expected Part authoring context after Finish Freeform"
    );
}

#[then("the resulting solid appears opaque")]
fn then_resulting_solid_appears_opaque(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(!state.freeform_translucent);
    let browser = state.browser.expect("expected browser");
    assert_eq!(browser.bodies.len(), 1, "expected 1 finished solid body");
    let triangles = &world.app().window.scene_triangles;
    assert!(
        !triangles.is_empty(),
        "expected finished solid triangles in viewport scene"
    );
    assert!(
        triangles.iter().all(|tri| tri.color[3] >= 0.99),
        "expected all finished solid triangles to be opaque"
    );
}

#[when("the form is reopened for editing in the same document session")]
fn when_form_reopened_for_editing(world: &mut ApplicationWorld) {
    reopen_form1_for_editing(world);
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform authoring context after reopening Form1"
    );
}

#[then("the earlier opaque editing appearance returns")]
fn then_earlier_opaque_editing_appearance_returns(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(state.authoring, GuiAuthoringContext::Freeform);
    assert!(
        !state.freeform_translucent,
        "expected reopened form to start opaque (freeform_translucent == false)"
    );
    assert_eq!(
        count_exact_rgba(world, PURPLE_TRANSLUCENT),
        0,
        "expected no translucent purple triangles when reopening form"
    );
    assert_eq!(
        count_exact_rgba(world, TRANSLUCENT_MESH_LINE),
        0,
        "expected no additional translucent mesh lines when reopening form"
    );
    let triangles = &world.app().window.scene_triangles;
    assert!(
        !triangles.is_empty() && triangles.iter().all(|tri| tri.color[3] >= 0.99),
        "expected opaque form appearance upon reopening"
    );
}
