// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for projected flat-pattern and projected solid-face Region Properties scenarios.
use super::super::super::{ApplicationWorld, diagnostics};
use super::{helpers as h, projected_helpers as ph};
use crate::HeadWindow;
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, wire::CreateWorkPlaneArgs};
use oblikovati_gui::GuiSketchProjectGeometryAction;
use oblikovati_model::{document_sketch::SketchPlacement, history::DocumentSketchCreation};

// --- Scenario 2: region-properties-02 ---

#[given(
    "the user adds a 30 mm flange at 90 degrees with a 1 mm bend radius along the profile edge from (0, 0) to (120, 0) mm"
)]
fn given_adds_30mm_flange(world: &mut ApplicationWorld) {
    ph::create_30mm_flange(world);
}

#[given(
    "the user creates a sketch on the base face and creates a Flat Pattern before returning to the folded part"
)]
fn given_creates_sketch_and_flat_pattern(world: &mut ApplicationWorld) {
    ph::create_base_sketch_and_flat_pattern(world);
}

#[given(
    "the user edits that sketch and projects both the base face and the reverse face of the long flange using Project Flat Pattern"
)]
fn given_edits_and_projects_base_and_flange(world: &mut ApplicationWorld) {
    let doc = h::active_doc(world);
    let sketch = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .snapshot()
        .sketches
        .sketches()
        .iter()
        .find(|s| s.name() == "Projection Sketch")
        .expect("Projection Sketch")
        .id();
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch)
        .expect("edit Projection Sketch");
    world.pump(Vec::new());
    ph::set_camera(
        world,
        [6.0, 4.0, 22.0],
        [6.0, 4.0, 0.1],
        [0.0, 1.0, 0.0],
        16.0,
    );
    h::send_project_action(world, GuiSketchProjectGeometryAction::ProjectFlatPattern);
    h::click_model_point(world, [6.0, 4.0, 0.1]);
    ph::set_camera(
        world,
        [6.0, -18.0, -8.0],
        [6.0, 0.0, 1.5],
        [0.0, 0.0, 1.0],
        16.0,
    );
    h::click_model_point(world, [6.0, -0.1, 1.5]);
    h::send_project_action(world, GuiSketchProjectGeometryAction::ConfirmOk);
    ph::set_camera(
        world,
        [6.0, 2.0, 24.0],
        [6.0, 2.0, 0.1],
        [0.0, 1.0, 0.0],
        20.0,
    );
}

#[given("the base-face and unfolded-flange projected contours remain visible in the sketch")]
fn given_base_and_flange_contours_visible(world: &mut ApplicationWorld) {
    let segs = ph::flat_pattern_segments(world);
    let has_base = segs.iter().any(|[a, b]| a[1] > 5.0 || b[1] > 5.0);
    let has_flange = segs.iter().any(|[a, b]| a[1] < -1.0 || b[1] < -1.0);
    assert!(
        has_base && has_flange,
        "expected both base-face and unfolded-flange projected contours, got {segs:?}"
    );
}

#[when("the user opens Region Properties and clicks the unfolded flange contour interior")]
fn when_open_region_props_click_unfolded_flange_interior(world: &mut ApplicationWorld) {
    h::open_region_properties_from_menu(world);
    let px = world.sketch_pixel_of([6.0, -1.5]);
    h::synthetic_click(world, px);
    world.pump(Vec::new());
}

#[when("the user clicks its projected boundary")]
fn when_click_unfolded_flange_boundary(world: &mut ApplicationWorld) {
    let px = world.sketch_pixel_of([6.0, -3.0]);
    h::synthetic_click(world, px);
    world.pump(Vec::new());
}

#[when("the user activate Click to add and click the boundary again")]
fn when_activate_click_to_add_and_click_boundary(world: &mut ApplicationWorld) {
    h::click_region_window_label(world, "Clicktoadd");
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(
        panel.click_to_add_active,
        "expected Click to add to be active"
    );
    let px = world.sketch_pixel_of([6.0, -3.0]);
    h::synthetic_click(world, px);
    world.pump(Vec::new());
}

#[then("no loop is listed and Calculate remains disabled")]
fn then_no_loop_listed_calculate_disabled(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(
        panel.loops.is_empty(),
        "expected no loop listed, got {:?}",
        panel.loops
    );
    assert!(
        !world
            .window_text("Region Properties")
            .contains("SketchLoop1"),
        "expected no Sketch Loop1 in Region Properties"
    );
}

#[then("no numeric result is displayed")]
fn then_no_numeric_result_displayed(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(
        panel.results.is_empty() && panel.dual_results.is_empty(),
        "expected no numeric results, got {:?} / {:?}",
        panel.results,
        panel.dual_results
    );
}

// --- Scenarios 3 & 4: Projected rectangular solid top face ---

fn create_top_face_sketch_and_project_four_edges(world: &mut ApplicationWorld) {
    let doc = h::active_doc(world);
    let [min, max] = world
        .app()
        .window
        .presentation_bounds()
        .expect("solid presentation bounds");
    let wp_reply = Client::new(world.app().owner.document_host())
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.0, max[2]]),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, 1.0, 0.0]),
            ..Default::default()
        })
        .expect("create top face work plane");
    let wp = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == wp_reply.name)
        .expect("top face work plane")
        .id();
    let sketch = world
        .app()
        .owner
        .document_commands(doc)
        .create_sketch(&DocumentSketchCreation {
            name: "TopFaceSketch".into(),
            placement: SketchPlacement::WorkPlane(wp),
            orientation: None,
            project_origin: false,
        })
        .expect("create TopFaceSketch");
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch)
        .expect("edit TopFaceSketch");
    world.pump(Vec::new());
    let mid_x = (min[0] + max[0]) * 0.5;
    let mid_y = (min[1] + max[1]) * 0.5;
    ph::set_camera(
        world,
        [mid_x, mid_y, max[2] + 14.0],
        [mid_x, mid_y, max[2]],
        [0.0, 1.0, 0.0],
        8.0,
    );
    h::send_project_action(world, GuiSketchProjectGeometryAction::Start);
    for edge_mid in [
        [min[0], mid_y, max[2]],
        [max[0], mid_y, max[2]],
        [mid_x, min[1], max[2]],
        [mid_x, max[1], max[2]],
    ] {
        h::click_model_point(world, edge_mid);
    }
    world.escape();
    world.pump(Vec::new());
    let lines = world.edited_geometry().lines().len();
    assert_eq!(lines, 4, "expected 4 projected top-face boundary edges");
}

#[given(
    "the user creates a sketch on the rectangular solid's top face and projects its four boundary edges"
)]
#[given(
    "the user creates a sketch on the rectangular solid's 40 by 30 mm top face and projects its four boundary edges"
)]
fn given_create_top_face_sketch_and_project(world: &mut ApplicationWorld) {
    create_top_face_sketch_and_project_four_edges(world);
}

#[when("the user open Region Properties without selecting a region")]
fn when_open_region_properties_no_selection(world: &mut ApplicationWorld) {
    h::open_region_properties_from_menu(world);
}

#[when("the user opens Region Properties and clicks inside the projected rectangle")]
fn when_open_region_properties_click_projected_rect(world: &mut ApplicationWorld) {
    h::open_region_properties_from_menu(world);
    let interior = h::rectangle_interior_point(&world.edited_geometry());
    let px = world.sketch_pixel_of(interior);
    h::synthetic_click(world, px);
    world.pump(Vec::new());
}

#[then("Sketch Loop1 is listed and the rectangular region is highlighted")]
fn then_loop1_listed_and_highlighted(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert_eq!(panel.loops, vec!["Sketch Loop1"]);
    assert!(
        h::region_highlight_count(world) > 0,
        "expected rectangular region highlight triangles"
    );
}

#[then("Calculate is enabled")]
fn then_calculate_enabled(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(!panel.loops.is_empty(), "expected Calculate to be enabled");
}

#[when("the user clicks Calculate")]
fn when_clicks_calculate(world: &mut ApplicationWorld) {
    h::click_region_window_label(world, "Calculate");
}

#[then("the report displays an area of 1200 square millimetres and a perimeter of 140 millimetres")]
fn then_report_1200_and_140(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("1200.000"),
        "expected area 1200.000 mm^2 in {text:?}"
    );
    assert!(
        text.contains("140.000"),
        "expected perimeter 140.000 mm in {text:?}"
    );
}

#[then("the dialog closes and the sketch returns to Ready")]
fn then_dialog_closes_ready(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Region Properties").is_none(),
        "expected Region Properties dialog to close"
    );
    world.expect_ready();
}

#[then("the projected contours remain visible")]
#[then("the projected boundary remains visible")]
fn then_projected_contours_remain(world: &mut ApplicationWorld) {
    assert_eq!(
        world.edited_geometry().lines().len(),
        4,
        "expected all 4 projected boundary edges to remain visible"
    );
}
