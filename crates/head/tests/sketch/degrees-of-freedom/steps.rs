// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD steps for `features/sketch/degrees-of-freedom/scenario.feature`.
use super::super::{ApplicationWorld, diagnostics, scenario_root};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use oblikovati_model::sketch::FreedomIndicatorKind;
use oblikovati_viewport::{ViewportNavigation, ViewportPhysicalKey};

fn open_fixture_and_edit(
    world: &mut ApplicationWorld,
    relative: &str,
    sketch_name: &str,
    disposable: bool,
    expected_dof: Option<usize>,
) {
    let source = scenario_root().join(relative);
    let path = if disposable {
        let name = source.file_name().expect("fixture filename");
        let copy = world.scratch_folder().join(name);
        std::fs::copy(&source, &copy)
            .unwrap_or_else(|err| panic!("copy fixture {source:?} to {copy:?}: {err}"));
        world.saved_path = Some(copy.clone());
        copy
    } else {
        source
    };
    world.open_fixture(&path);
    world.previous_document = Some(world.active_id());
    edit_named_sketch(world, sketch_name);
    world.expect_ready();
    if let Some(dof) = expected_dof {
        world.expect_dimensions_needed(dof);
    }
}

fn edit_named_sketch(world: &mut ApplicationWorld, sketch_name: &str) {
    for _ in 0..3 {
        let row = diagnostics::pointer_pixels(world.run(sketch_name).center());
        world.right_click(row);
        world.pump(Vec::new());
        if world.shows("Edit Sketch") {
            world.click_text("Edit Sketch");
            world.pump(Vec::new());
        }
        if world.app().owner.active_sketch_edit().is_some() {
            break;
        }
    }
    assert!(
        world.app().owner.active_sketch_edit().is_some(),
        "expected {sketch_name} to be active for editing"
    );
    world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.25 })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn open_empty_canvas_menu(world: &mut ApplicationWorld) {
    let [left, _, _, bottom] = world.viewport_bounds();
    world.right_click([left as i32 + 60, bottom as i32 - 60]);
    world.pump(Vec::new());
}

fn has_red_pixels_near(world: &mut ApplicationWorld, pixels: &[[i32; 2]]) -> bool {
    let capture = super::super::super::capture_framebuffer(&mut world.app().window.native);
    let width = capture.extent[0] as i32;
    let height = capture.extent[1] as i32;
    pixels.iter().any(|&[px, py]| {
        let x0 = (px - 18).max(0);
        let x1 = (px + 18).min(width - 1);
        let y0 = (py - 18).max(0);
        let y1 = (py + 18).min(height - 1);
        (y0..=y1).any(|y| {
            (x0..=x1).any(|x| {
                let idx = ((y * width + x) * 4) as usize;
                let r = capture.rgba[idx];
                let g = capture.rgba[idx + 1];
                let b = capture.rgba[idx + 2];
                r > 110 && r > g.saturating_add(35) && r > b.saturating_add(35)
            })
        })
    })
}

fn assert_freedom_indicators_visible(world: &mut ApplicationWorld, require_rotation: bool) {
    let state = world.state();
    assert!(
        state.degrees_of_freedom_shown,
        "expected degrees_of_freedom_shown to be true"
    );
    assert!(
        !state.freedom_indicators.is_empty(),
        "expected freedom indicators"
    );
    let translations = state
        .freedom_indicators
        .iter()
        .filter(|i| i.kind == FreedomIndicatorKind::Translation)
        .count();
    let rotations = state
        .freedom_indicators
        .iter()
        .filter(|i| i.kind == FreedomIndicatorKind::Rotation)
        .count();
    assert!(translations > 0, "expected translation indicators");
    if require_rotation {
        assert!(rotations > 0, "expected rotation indicators");
    }
    let plane = state
        .active_sketch_plane
        .expect("expected active sketch plane");
    let pixels: Vec<[i32; 2]> = state
        .freedom_indicators
        .iter()
        .filter_map(|i| {
            world
                .app()
                .window
                .native
                .sketch_pixel(plane, i.position)
                .ok()
        })
        .collect();
    assert!(
        !pixels.is_empty() && has_red_pixels_near(world, &pixels),
        "expected red freedom indicator pixels in the rendered viewport"
    );
}

fn assert_freedom_indicators_hidden(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        !state.degrees_of_freedom_shown,
        "expected degrees_of_freedom_shown to be false"
    );
    assert!(
        state.freedom_indicators.is_empty(),
        "expected no freedom indicators while hidden"
    );
}

#[given(
    "`fixtures/cad/degrees-of-freedom/rectangle.opd` is open with Sketch1 active and 4 dimensions needed"
)]
fn open_rectangle(world: &mut ApplicationWorld) {
    open_fixture_and_edit(
        world,
        "fixtures/cad/degrees-of-freedom/rectangle.opd",
        "Sketch1",
        false,
        Some(4),
    );
}

#[given(
    "a disposable copy of `fixtures/cad/degrees-of-freedom/rectangle.opd` is open with Sketch1 active and 4 dimensions needed"
)]
fn open_disposable_rectangle(world: &mut ApplicationWorld) {
    open_fixture_and_edit(
        world,
        "fixtures/cad/degrees-of-freedom/rectangle.opd",
        "Sketch1",
        true,
        Some(4),
    );
}

#[given("`fixtures/cad/degrees-of-freedom/mixed-13.opd` is open with Sketch2 active")]
fn open_mixed(world: &mut ApplicationWorld) {
    open_fixture_and_edit(
        world,
        "fixtures/cad/degrees-of-freedom/mixed-13.opd",
        "Sketch2",
        false,
        None,
    );
}

#[given(
    "`fixtures/cad/degrees-of-freedom/mixed-13.opd` is open with Sketch2 active and 13 dimensions needed"
)]
fn open_mixed_13(world: &mut ApplicationWorld) {
    open_fixture_and_edit(
        world,
        "fixtures/cad/degrees-of-freedom/mixed-13.opd",
        "Sketch2",
        false,
        Some(13),
    );
}

#[given("freedom indicators are hidden")]
fn freedom_hidden(world: &mut ApplicationWorld) {
    assert_freedom_indicators_hidden(world);
}

#[given("the user shows all degrees of freedom")]
fn given_show_all_dof(world: &mut ApplicationWorld) {
    open_empty_canvas_menu(world);
    world.click_text("Show All Degrees of Freedom");
    world.pump(Vec::new());
}

#[given("red freedom indicators are visible on the rectangle")]
fn given_red_on_rectangle(world: &mut ApplicationWorld) {
    assert_freedom_indicators_visible(world, false);
}

#[given("the user shows constraint glyphs and hides freedom indicators")]
fn show_constraints_hide_freedom(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    assert!(
        !world.app().owner.sketch_constraint_marks().is_empty(),
        "expected constraint glyphs to be visible after F8"
    );
    assert_freedom_indicators_hidden(world);
}

#[given("Ready reports 13 dimensions needed")]
fn ready_reports_13(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(13);
}

#[when("the user open the empty-canvas context menu and choose Show All Degrees of Freedom")]
#[when("the user choose Show All Degrees of Freedom from the canvas context menu")]
fn choose_show_all_dof(world: &mut ApplicationWorld) {
    open_empty_canvas_menu(world);
    world.click_text("Show All Degrees of Freedom");
    world.pump(Vec::new());
}

#[when("the user open the empty-canvas context menu")]
#[when("the user open the canvas context menu")]
fn open_canvas_menu(world: &mut ApplicationWorld) {
    open_empty_canvas_menu(world);
}

#[then("it offers Hide All Degrees of Freedom")]
#[then("Hide All Degrees of Freedom is available")]
fn offers_hide_all_dof(world: &mut ApplicationWorld) {
    world.expect_text("Hide All Degrees of Freedom");
}

#[when("the user choose it")]
fn choose_hide_all_dof(world: &mut ApplicationWorld) {
    world.click_text("Hide All Degrees of Freedom");
    world.pump(Vec::new());
}

#[then("red arrows appear at the rectangle corners and side midpoints")]
fn red_arrows_on_rectangle(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state
            .freedom_indicators
            .iter()
            .filter(|i| i.kind == FreedomIndicatorKind::Translation)
            .count(),
        8,
        "expected 4 corner + 4 side midpoint translation arrows on the rectangle"
    );
    assert_freedom_indicators_visible(world, false);
}

#[then("the status remains Ready with 4 dimensions needed")]
fn status_ready_4(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(4);
}

#[then("the freedom indicators disappear while the rectangle remains visible")]
fn hidden_rectangle_remains(world: &mut ApplicationWorld) {
    assert_freedom_indicators_hidden(world);
    assert_eq!(world.edited_geometry().lines().len(), 4);
}

#[then("red translation and rotation indicators are visible")]
fn red_translation_and_rotation_visible(world: &mut ApplicationWorld) {
    assert_freedom_indicators_visible(world, true);
}

#[then("the red indicators disappear while geometry and constraint glyphs remain visible")]
fn hidden_geometry_and_glyphs_remain(world: &mut ApplicationWorld) {
    assert_freedom_indicators_hidden(world);
    assert!(!world.edited_geometry().lines().is_empty());
    assert!(
        !world.app().owner.sketch_constraint_marks().is_empty(),
        "expected constraint glyphs to remain visible after undoing DOF display"
    );
}

#[then("the red indicators return")]
fn red_indicators_return(world: &mut ApplicationWorld) {
    assert_freedom_indicators_visible(world, true);
}

#[then("the status remains 13 dimensions needed")]
#[then("the status reports 13 dimensions needed")]
fn status_13(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(13);
}

#[when("the user click Finish Sketch")]
fn click_finish_sketch(world: &mut ApplicationWorld) {
    world.click_text("Finish Sketch");
    world.pump(Vec::new());
}

#[then("the 3D Model ribbon appears and red freedom indicators are not visible in that view")]
fn model_ribbon_no_freedom(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(state.authoring, GuiAuthoringContext::Part);
    assert!(!state.degrees_of_freedom_shown);
    assert!(state.freedom_indicators.is_empty());
}

#[when("the user right-click the sketch in the browser and choose Edit Sketch")]
fn reenter_sketch2(world: &mut ApplicationWorld) {
    edit_named_sketch(world, "Sketch2");
}

#[then("the sketch returns in RIGHT view with red freedom indicators displayed")]
fn sketch_returns_right_with_freedom(world: &mut ApplicationWorld) {
    assert_eq!(world.state().authoring, GuiAuthoringContext::Sketch);
    let normal = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch")
        .plane
        .normal();
    assert!(
        normal[0].abs() > 0.99,
        "expected RIGHT view (YZ plane normal along X), got {normal:?}"
    );
    assert_freedom_indicators_visible(world, true);
}

#[then("the red indicators disappear and Ready still reports 13 dimensions needed")]
fn hidden_and_ready_13(world: &mut ApplicationWorld) {
    assert_freedom_indicators_hidden(world);
    world.expect_ready();
    world.expect_dimensions_needed(13);
}
