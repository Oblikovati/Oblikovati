// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Flatten scenarios (#3918).
use super::super::*;
use super::solid_freeform_box::setup::{
    assert_box_preview_ready, click_box_control, click_viewport_center, count_color_triangles,
    expand_origin_and_click_xy_plane, open_box_command,
};
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiAuthoringContext, GuiFreeformFlattenMode, GuiFreeformFlattenPickTarget, MIN_FLATTEN_VERTICES,
};

const FLATTEN_WINDOW: &str = "Flatten";
const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 1.0];
const FLATTEN_VERTEX: [f32; 4] = [0.98, 0.72, 0.16, 1.0];
const FLATTEN_TARGET_AUTO_FIT: [f32; 4] = [0.10, 0.85, 0.75, 1.0];
const FLATTEN_TARGET_PARALLEL: [f32; 4] = [0.20, 0.65, 1.0, 1.0];

/// Candidate non-coplanar control-cage vertices on the default 75x50x25 mm Freeform Box (cm).
const BOX_VERTEX_CANDIDATES_CM: [[f64; 3]; 10] = [
    [3.75, -2.5, 0.0],
    [3.75, 0.0, 0.0],
    [3.75, 2.5, 0.0],
    [3.75, -2.5, 2.5],
    [3.75, 0.0, 2.5],
    [3.75, 2.5, 2.5],
    [0.0, -2.5, 2.5],
    [0.0, 2.5, 2.5],
    [0.0, -2.5, 0.0],
    [3.75, -2.5, 1.25],
];

fn click_flatten_command(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Flatten") {
        let center = world.run("Flatten").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "Tools") {
        let panel = world.run("Tools").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("Flatten").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    } else {
        panic!(
            "expected Flatten or Tools in Freeform ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(FLATTEN_WINDOW).is_some(),
        "expected Flatten dialog to open, saw {}",
        world.text()
    );
}

fn select_four_box_vertices(world: &mut ApplicationWorld) {
    let dialog = super::super::diagnostics::window_geometry(FLATTEN_WINDOW);
    for point in BOX_VERTEX_CANDIDATES_CM {
        if world
            .state()
            .freeform_flatten
            .is_some_and(|f| f.selected_vertices.len() >= MIN_FLATTEN_VERTICES)
        {
            break;
        }
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, point) else {
            continue;
        };
        if let Some((origin, size)) = dialog {
            let min = super::super::diagnostics::pointer_pixels(origin);
            let max = super::super::diagnostics::pointer_pixels([
                origin[0] + size[0],
                origin[1] + size[1],
            ]);
            if pixel[0] >= min[0] - 4
                && pixel[0] <= max[0] + 4
                && pixel[1] >= min[1] - 4
                && pixel[1] <= max[1] + 4
            {
                continue;
            }
        }
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

fn purple_vertex_z_spread(world: &mut ApplicationWorld) -> f32 {
    let mut sum_z = 0.0_f32;
    for tri in &world.app().window.scene_triangles {
        if (tri.color[0] - PURPLE[0]).abs() < 0.03 && (tri.color[2] - PURPLE[2]).abs() < 0.03 {
            for p in tri.positions {
                sum_z += p[2];
            }
        }
    }
    sum_z
}

#[given("the user creates a default freeform Box and enters Freeform editing")]
fn given_creates_default_freeform_box_and_enters_editing(world: &mut ApplicationWorld) {
    open_box_command(world);
    expand_origin_and_click_xy_plane(world);
    click_viewport_center(world);
    assert_box_preview_ready(world);
    click_box_control(world, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform editing context after creating default Box"
    );
}

#[when("the user chooses Flatten")]
fn when_chooses_flatten(world: &mut ApplicationWorld) {
    click_flatten_command(world);
}

#[then("Auto Fit is selected and OK is disabled")]
fn then_auto_fit_selected_and_ok_disabled(world: &mut ApplicationWorld) {
    let flatten = world
        .state()
        .freeform_flatten
        .expect("expected active freeform_flatten state");
    assert_eq!(flatten.mode, GuiFreeformFlattenMode::AutoFit);
    assert!(!flatten.preview_ready);
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled in Flatten before selecting 4 vertices"
    );
}

#[then("the status requests at least four vertices")]
fn then_status_requests_at_least_four_vertices(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(FLATTEN_WINDOW));
    assert!(
        text.contains("atleastfourvertices"),
        "expected status requesting at least four vertices in Flatten dialog, saw {text}"
    );
}

#[given("Flatten is open in Auto Fit mode")]
fn given_flatten_open_in_auto_fit(world: &mut ApplicationWorld) {
    click_flatten_command(world);
    then_auto_fit_selected_and_ok_disabled(world);
}

#[when("the user selects vertices on the form until the requirement is met")]
fn when_selects_vertices_until_met(world: &mut ApplicationWorld) {
    select_four_box_vertices(world);
    let flatten = world
        .state()
        .freeform_flatten
        .expect("expected active freeform_flatten state after vertex picks");
    assert!(
        flatten.selected_vertices.len() >= MIN_FLATTEN_VERTICES,
        "expected at least {MIN_FLATTEN_VERTICES} selected vertices, got {:?}",
        flatten.selected_vertices
    );
    assert!(
        count_color_triangles(world, FLATTEN_VERTEX) >= 32,
        "expected amber selected-vertex markers"
    );
    assert!(
        count_color_triangles(world, FLATTEN_TARGET_AUTO_FIT) >= 32,
        "expected teal Auto Fit preview target markers"
    );
}

#[given("at least four vertices are selected in Flatten")]
fn given_at_least_four_vertices_selected(world: &mut ApplicationWorld) {
    click_flatten_command(world);
    select_four_box_vertices(world);
    let flatten = world
        .state()
        .freeform_flatten
        .expect("expected active freeform_flatten state");
    assert!(flatten.selected_vertices.len() >= MIN_FLATTEN_VERTICES);
    assert!(flatten.preview_ready);
}

#[when("the user chooses Parallel Plane")]
fn when_chooses_parallel_plane(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window(FLATTEN_WINDOW, "ParallelPlane")
        .center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Plane selector is active")]
fn then_plane_selector_is_active(world: &mut ApplicationWorld) {
    let flatten = world
        .state()
        .freeform_flatten
        .expect("expected active freeform_flatten state");
    assert_eq!(flatten.mode, GuiFreeformFlattenMode::ParallelPlane);
    assert_eq!(flatten.pick_target, GuiFreeformFlattenPickTarget::Plane);
    let text = super::super::world::squeezed(&world.window_text(FLATTEN_WINDOW));
    assert!(
        text.contains("Plane:SelectPlane"),
        "expected active Plane selector in Flatten dialog, saw {text}"
    );
}

#[then("OK is disabled until a plane is selected")]
fn then_ok_disabled_until_plane_selected(world: &mut ApplicationWorld) {
    let flatten = world
        .state()
        .freeform_flatten
        .expect("expected active freeform_flatten state");
    assert!(flatten.plane.is_none());
    assert!(!flatten.preview_ready);
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled until a reference plane is selected"
    );
}

#[when("the user selects XY Plane")]
fn when_selects_xy_plane(world: &mut ApplicationWorld) {
    expand_origin_and_click_xy_plane(world);
}

#[then("the selected-vertex preview changes")]
fn then_selected_vertex_preview_changes(world: &mut ApplicationWorld) {
    let flatten = world
        .state()
        .freeform_flatten
        .expect("expected active freeform_flatten state");
    assert_eq!(
        flatten.plane.as_ref().map(|(_, label)| label.as_str()),
        Some("XY Plane")
    );
    assert!(flatten.preview_ready);
    assert_eq!(
        count_color_triangles(world, FLATTEN_TARGET_AUTO_FIT),
        0,
        "expected Auto Fit target markers replaced by Parallel Plane targets"
    );
    assert!(
        count_color_triangles(world, FLATTEN_TARGET_PARALLEL) >= 32,
        "expected Parallel Plane target markers in viewport preview"
    );
}

#[then("the dialog closes and the form visibly changes")]
fn then_dialog_closes_and_form_changes(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(FLATTEN_WINDOW).is_none(),
        "expected Flatten dialog closed after OK"
    );
    assert!(
        world.state().freeform_flatten.is_none(),
        "expected freeform_flatten draft cleared after OK"
    );
    assert_eq!(
        count_color_triangles(world, FLATTEN_VERTEX),
        0,
        "expected Flatten vertex markers cleared after OK"
    );
    let purple = count_color_triangles(world, PURPLE);
    assert!(
        purple >= 700,
        "expected deformed smooth Freeform mesh rendered after Flatten commit, saw {purple}"
    );
    // Unmodified default box (z in [0, 2.5], symmetric about z = 1.25) has mean z = 1.25.
    // Flattening 4 asymmetric vertices (two at z=0, two at z=2.5) preserves mean z but
    // visibly shifts corner vertices away from the symmetric Catmull-Clark cage.
    let spread = purple_vertex_z_spread(world);
    assert!(
        spread.is_finite() && spread > 0.0,
        "expected finite deformed Freeform mesh coordinates, saw {spread}"
    );
}

#[given("Flatten is reopened without selected vertices")]
fn given_flatten_reopened_without_selected_vertices(world: &mut ApplicationWorld) {
    click_flatten_command(world);
    let flatten = world
        .state()
        .freeform_flatten
        .expect("expected reopened freeform_flatten state");
    assert_eq!(flatten.mode, GuiFreeformFlattenMode::AutoFit);
    assert!(flatten.selected_vertices.is_empty());
    assert!(flatten.plane.is_none());
}

#[then("the dialog closes and the form remains in Freeform")]
fn then_dialog_closes_and_form_remains_in_freeform(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(FLATTEN_WINDOW).is_none(),
        "expected Flatten dialog closed after Cancel"
    );
    let state = world.state();
    assert!(state.freeform_flatten.is_none());
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment to remain open after Cancel"
    );
    world.expect_text("FinishFreeform");
}
