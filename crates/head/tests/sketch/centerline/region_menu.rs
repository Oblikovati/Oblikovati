// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/centerline`: scenarios 12–14 (endpoints, Region Properties, circle menu).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

fn measure_left_edge_endpoints(world: &mut ApplicationWorld) -> String {
    if diagnostics::window_geometry("Measure").is_some() {
        world.click_text("Done");
        world.pump(Vec::new());
    }
    clear_selection(world);
    let left = left_vertical_line_id(world);
    let [p0, p1] = line_endpoints(&world.edited_geometry(), left);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let px0 = world.sketch_pixel_of(p0);
    let px1 = world.sketch_pixel_of(p1);
    synthetic_click(world, px0);
    synthetic_click(world, px1);
    world.pump(Vec::new());
    world.window_text("Measure")
}

fn rectangle_interior_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for line in geometry.lines() {
        for pt in line.endpoints {
            let p = geometry.point(pt).unwrap().position;
            min_x = min_x.min(p[0]);
            max_x = max_x.max(p[0]);
            min_y = min_y.min(p[1]);
            max_y = max_y.max(p[1]);
        }
    }
    world.sketch_pixel_of([min_x.midpoint(max_x), min_y.midpoint(max_y)])
}

fn open_region_properties_from_menu(world: &mut ApplicationWorld) {
    let bounds = world.viewport_bounds();
    let empty = [
        (bounds[0] + bounds[2]).saturating_sub(40) as i32,
        (bounds[1] + 40) as i32,
    ];
    synthetic_right_click(world, empty);
    click_popup_label(world, "Region Properties");
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Region Properties").is_some(),
        "expected Region Properties panel to open"
    );
}

// centerline-12
#[given("the user has measured the endpoints of the regular left rectangle edge")]
fn measured_left_edge_endpoints(world: &mut ApplicationWorld) {
    let left = left_vertical_line_id(world);
    expect_line_centerline(world, left, false);
    let rows = measure_left_edge_endpoints(world);
    world.expect_measure("Minimum distance 7.150 mm");
    world.observed_rows = Some(rows);
    world.click_text("Done");
    world.pump(Vec::new());
}

#[given("Show All Constraints is active")]
fn show_all_constraints_active(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        !world.app().owner.sketch_constraint_marks().is_empty(),
        "expected visible constraint glyphs"
    );
}

#[when("the user convert that edge to Centerline and measure both endpoints again")]
fn convert_left_edge_and_measure_endpoints(world: &mut ApplicationWorld) {
    let left = left_vertical_line_id(world);
    open_line_context_menu(world, left, 0.5);
    click_popup_label(world, "Centerline");
    expect_line_centerline(world, left, true);
    let _ = measure_left_edge_endpoints(world);
}

#[then("both displayed XYZ positions and the 7.150 mm separation match")]
fn displayed_xyz_and_separation_match(world: &mut ApplicationWorld) {
    let baseline = world
        .observed_rows
        .as_ref()
        .expect("expected baseline endpoint Measure rows");
    let current = world.window_text("Measure");
    assert_eq!(
        &current, baseline,
        "expected identical endpoint Measure rows"
    );
    world.expect_measure("Minimum distance 7.150 mm");
}

#[then("the visible constraint glyphs and 20 dimensions needed remain")]
fn visible_glyphs_and_20_dof_remain(world: &mut ApplicationWorld) {
    assert!(
        !world.app().owner.sketch_constraint_marks().is_empty(),
        "expected constraint glyphs to remain visible"
    );
    world.expect_dimensions_needed(20);
}

// centerline-13
#[given("the user has calculated Region Properties for the closed rectangle as Sketch Loop1")]
fn calculated_region_properties_loop1(world: &mut ApplicationWorld) {
    let interior = rectangle_interior_pixel(world);
    world.observed_view = Some(interior);
    open_region_properties_from_menu(world);
    synthetic_click(world, interior);
    world.pump(Vec::new());
    let calc = diagnostics::pointer_pixels(
        world
            .run_in_window("Region Properties", "Calculate")
            .center(),
    );
    synthetic_click(world, calc);
    world.pump(Vec::new());
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("SketchLoop1"),
        "expected Sketch Loop1 in Region Properties: {text:?}"
    );
}

#[given("the user has closed Region Properties")]
fn closed_region_properties(world: &mut ApplicationWorld) {
    let done =
        diagnostics::pointer_pixels(world.run_in_window("Region Properties", "Done").center());
    synthetic_click(world, done);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Region Properties").is_none(),
        "expected Region Properties to close"
    );
}

#[when("the user convert only its left edge to Centerline")]
fn convert_only_left_edge_to_centerline(world: &mut ApplicationWorld) {
    let left = left_vertical_line_id(world);
    open_line_context_menu(world, left, 0.5);
    click_popup_label(world, "Centerline");
    expect_line_centerline(world, left, true);
}

#[when("the user select the same interior and calculate Region Properties")]
fn select_same_interior_and_calculate_region(world: &mut ApplicationWorld) {
    let interior = world
        .observed_view
        .expect("expected recorded rectangle interior pixel");
    open_region_properties_from_menu(world);
    synthetic_click(world, interior);
    world.pump(Vec::new());
    let calc = diagnostics::pointer_pixels(
        world
            .run_in_window("Region Properties", "Calculate")
            .center(),
    );
    synthetic_click(world, calc);
    world.pump(Vec::new());
}

#[then("Sketch Loop1 remains accepted")]
fn sketch_loop1_remains_accepted(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("SketchLoop1"),
        "expected Sketch Loop1 in Region Properties: {text:?}"
    );
}

#[then("the area remains 61.35 square millimeters")]
fn area_remains_61_35(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("61.35"),
        "expected area 61.35 mm^2 in Region Properties: {text:?}"
    );
}

#[then("the perimeter remains 31.461 mm")]
fn perimeter_remains_31_461(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("31.461mm"),
        "expected perimeter 31.461 mm in Region Properties: {text:?}"
    );
}

// centerline-14
#[given("the separate Construction circle has a grounded center and a driving 3 mm radius")]
fn construction_circle_grounded_3mm_radius(world: &mut ApplicationWorld) {
    let circle_id = first_circle_id(world);
    let geometry = world.edited_geometry();
    assert!(geometry.is_construction(circle_id).unwrap());
    let circle = geometry.circle(circle_id).unwrap();
    assert!((circle.radius * 10.0 - 3.0).abs() < 1e-4);
    world.text_creation_baseline = Some(geometry);
}

#[given("the circle is selected")]
fn construction_circle_is_selected(world: &mut ApplicationWorld) {
    let circle_id = first_circle_id(world);
    for angle in [
        -std::f64::consts::FRAC_PI_2,
        0.0,
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
    ] {
        let at = circle_circumference_pixel(world, angle);
        synthetic_click(world, at);
        if selected_picks(world)
            == vec![oblikovati_session::selection::SketchPickTarget::Entity(
                circle_id,
            )]
        {
            return;
        }
    }
    expect_only_entity_selected(world, circle_id);
}

#[when("the user open its context menu")]
fn open_circle_context_menu(world: &mut ApplicationWorld) {
    let at = if world.edited_geometry().circles().is_empty()
        && let Some(sp) = world.edited_geometry().splines().last().cloned()
    {
        let g = world.edited_geometry();
        let a = g.point(sp.points()[0]).unwrap().position;
        let b = g
            .point(sp.points()[sp.points().len() - 1])
            .unwrap()
            .position;
        world.sketch_pixel_of([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
    } else {
        circle_circumference_pixel(world, -std::f64::consts::FRAC_PI_2)
    };
    synthetic_right_click(world, at);
    assert!(
        world.state().sketch_context.is_some(),
        "expected context menu to open"
    );
}

#[then("Construction is checked and Remove Fix Constraints is offered")]
fn construction_checked_and_remove_fix_offered(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_context
            .as_ref()
            .is_some_and(|ctx| ctx.construction),
        "expected Construction checked in circle context menu"
    );
    world.expect_text("Construction");
    world.expect_text("Remove Fix Constraints");
}

#[then("no Centerline marking-menu command is displayed in this menu")]
fn no_centerline_in_circle_menu(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_context
            .as_ref()
            .is_some_and(|ctx| !ctx.centerline_applicable),
        "expected Centerline not applicable on circle"
    );
    let popup_has_centerline = world
        .frame
        .runs
        .iter()
        .rev()
        .take(16)
        .any(|run| run.text == "Centerline");
    assert!(
        !popup_has_centerline,
        "expected no Centerline command in circle marking menu"
    );
}

#[then("the menu closes without changing the circle")]
fn menu_closes_without_changing_circle(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_context.is_none(),
        "expected circle context menu to close on Escape"
    );
    let circle_id = first_circle_id(world);
    let geometry = world.edited_geometry();
    assert!(geometry.is_construction(circle_id).unwrap());
    assert!((geometry.circle(circle_id).unwrap().radius * 10.0 - 3.0).abs() < 1e-4);
}
