// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Polygon measurement scenarios (polygon-10, polygon-11, polygon-20).
use super::super::{ApplicationWorld, diagnostics};
use super::polygon_helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchPolygonMode;

#[given(
    "the fixture center is (-79.636, 9.477) mm and the size point is (-68.330, 9.477) mm in sketch coordinates"
)]
fn given_measurement_coords(_world: &mut ApplicationWorld) {
    h::CTX.with(|slot| slot.borrow_mut().use_measurement_coords = true);
}

#[given("the recorded measurement fixture is Ready")]
fn given_measurement_fixture_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[given(
    "the user creates a four-sided Circumscribed polygon using the fixture center and size point, exits Polygon, and undoes that creation in this session"
)]
fn given_circumscribed_undone(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    h::select_polygon_mode(world, GuiSketchPolygonMode::Circumscribed);
    h::focus_sides_and_replace(world, "4");
    world.open_precise_input();
    world.precise_point(h::MEASURE_CENTER_MM);
    world.precise_point(h::MEASURE_SIZE_MM);
    world.pump(Vec::new());
    h::click_polygon_button(world, "Done");
    world.expect_ready();
    world.undo();
    world.pump(Vec::new());
}

#[given("the temporary Circumscribed profile was undone in the recorded measurement fixture")]
fn given_temp_circumscribed_undone(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 0);
}

#[given("the resized polygon and d36 annotation 3 remain")]
fn given_sloped_resized_polygon(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 6);
    world.expect_ready();
}

#[when("the user invoke Polygon and choose Circumscribed")]
fn when_invoke_polygon_circumscribed(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    h::select_polygon_mode(world, GuiSketchPolygonMode::Circumscribed);
}

#[when("the user replace its side count with four")]
fn when_replace_sides_four(world: &mut ApplicationWorld) {
    h::focus_sides_and_replace(world, "4");
}

#[when("the user invoke Polygon with four sides and select Inscribed")]
fn when_invoke_polygon_4_inscribed(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    h::focus_sides_and_replace(world, "4");
    h::select_polygon_mode(world, GuiSketchPolygonMode::Inscribed);
}

#[when("the user reuse the fixture center and size point without changing the view")]
fn when_reuse_center_and_size(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Precise Input").is_none() {
        world.open_precise_input();
    }
    world.precise_point(h::MEASURE_CENTER_MM);
    world.precise_point(h::MEASURE_SIZE_MM);
    world.pump(Vec::new());
}

#[when("the user open Measure and select the recorded right edge away from its midpoint")]
fn when_measure_right_edge(world: &mut ApplicationWorld) {
    zoom_fit(world);
    h::open_measure_tool(world);
    move_measure_panel_aside(world);
    let geom = world.edited_geometry();
    let right_line = geom
        .lines()
        .iter()
        .max_by(|a, b| {
            let ax = 0.5
                * (geom.point(a.endpoints[0]).unwrap().position[0]
                    + geom.point(a.endpoints[1]).unwrap().position[0]);
            let bx = 0.5
                * (geom.point(b.endpoints[0]).unwrap().position[0]
                    + geom.point(b.endpoints[1]).unwrap().position[0]);
            ax.total_cmp(&bx)
        })
        .expect("expected right edge");
    let p0 = geom.point(right_line.endpoints[0]).unwrap().position;
    let p1 = geom.point(right_line.endpoints[1]).unwrap().position;
    let pick = [
        p0[0] + 0.25 * (p1[0] - p0[0]),
        p0[1] + 0.25 * (p1[1] - p0[1]),
    ];
    let pixel = world.sketch_pixel_of(pick);
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

#[when("the user add the recorded center point")]
fn when_measure_add_center(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let circle = geom
        .circles()
        .last()
        .expect("expected polygon construction circle");
    let center = geom.point(circle.center).unwrap().position;
    let pixel = world.sketch_pixel_of(center);
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

#[when("the user measure its recorded upper-right edge and center point")]
fn when_measure_upper_right_and_center(world: &mut ApplicationWorld) {
    zoom_fit(world);
    h::open_measure_tool(world);
    move_measure_panel_aside(world);
    let geom = world.edited_geometry();
    let circle = geom
        .circles()
        .last()
        .expect("expected polygon construction circle");
    let center = geom.point(circle.center).unwrap().position;
    let upper_right = geom
        .lines()
        .iter()
        .max_by(|a, b| {
            let am = line_mid(&geom, a);
            let bm = line_mid(&geom, b);
            ((am[0] - center[0]) + (am[1] - center[1]))
                .total_cmp(&((bm[0] - center[0]) + (bm[1] - center[1])))
        })
        .expect("expected upper-right edge");
    let p0 = geom.point(upper_right.endpoints[0]).unwrap().position;
    let p1 = geom.point(upper_right.endpoints[1]).unwrap().position;
    let pick = [
        p0[0] + 0.25 * (p1[0] - p0[0]),
        p0[1] + 0.25 * (p1[1] - p0[1]),
    ];
    let edge_px = world.sketch_pixel_of(pick);
    world.sketch_click(edge_px);
    let center_px = world.sketch_pixel_of(center);
    world.sketch_click(center_px);
    world.pump(Vec::new());
}

#[when("the user open Measure and select the recorded upper side")]
fn when_measure_upper_side(world: &mut ApplicationWorld) {
    zoom_fit(world);
    h::open_measure_tool(world);
    move_measure_panel_aside(world);
    let geom = world.edited_geometry();
    let upper = geom
        .lines()
        .iter()
        .max_by(|a, b| line_mid(&geom, a)[1].total_cmp(&line_mid(&geom, b)[1]))
        .expect("expected upper side");
    let p0 = geom.point(upper.endpoints[0]).unwrap().position;
    let p1 = geom.point(upper.endpoints[1]).unwrap().position;
    let pick = [p0[0] + 0.3 * (p1[0] - p0[0]), p0[1] + 0.3 * (p1[1] - p0[1])];
    let pixel = world.sketch_pixel_of(pick);
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

#[then("the four-sided profile remains and Ready returns")]
fn then_four_sided_remains_ready(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 4);
    world.expect_ready();
}

#[then("the curve length is 22.612 millimeters")]
fn then_curve_length_22_612(world: &mut ApplicationWorld) {
    world.expect_measure("Length 22.612 mm");
}

#[then("minimum distance to the edge is 11.306 millimeters")]
fn then_min_distance_11_306(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 11.306 mm");
}

#[then("the point has global position X -79.636, Y 0.500, Z 9.477 millimeters")]
fn then_point_global_position(world: &mut ApplicationWorld) {
    world.expect_measure("X -79.636 Y 0.500 Z 9.477 mm");
    h::CTX.with(|slot| {
        slot.borrow_mut().last_center_global = Some("X -79.636 Y 0.500 Z 9.477 mm".into());
    });
}

#[then("Measure closes with the polygon retained")]
fn then_measure_closes_retained(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Measure").is_none());
    assert_eq!(h::new_line_count(world), 4);
}

#[then("the four-sided profile has a vertex at the size point")]
fn then_four_sided_vertex_at_size(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 4);
    let geom = world.edited_geometry();
    let target = [h::MEASURE_SIZE_MM[0] / 10.0, h::MEASURE_SIZE_MM[1] / 10.0];
    let has_vertex = geom.lines().iter().any(|line| {
        let s = geom.point(line.endpoints[0]).unwrap().position;
        let e = geom.point(line.endpoints[1]).unwrap().position;
        dist(s, target) < 1e-4 || dist(e, target) < 1e-4
    });
    assert!(has_vertex, "expected Inscribed vertex at size point");
}

#[then("edge length is 15.989 millimeters")]
fn then_edge_length_15_989(world: &mut ApplicationWorld) {
    world.expect_measure("Length 15.989 mm");
}

#[then("minimum distance is 7.995 millimeters and maximum distance is 11.306 millimeters")]
fn then_min_7_995_max_11_306(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 7.995 mm");
    world.expect_measure("Maximum distance 11.306 mm");
}

#[then("the center's displayed global coordinates match the Circumscribed trial")]
fn then_center_matches_circumscribed(world: &mut ApplicationWorld) {
    world.expect_measure("X -79.636 Y 0.500 Z 9.477 mm");
}

#[then("the Inscribed profile remains")]
fn then_inscribed_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Measure").is_none());
    assert_eq!(h::new_line_count(world), 4);
}

#[then("Length is 3.015 millimeters")]
fn then_length_3_015(world: &mut ApplicationWorld) {
    world.expect_measure("Length 3.015 mm");
}

#[then("this differs from the annotation value 3")]
fn then_differs_from_3(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(text.contains("3.015mm"));
}

#[then("Ready returns with the resized polygon retained")]
fn then_ready_resized_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().lines().len(), 6);
}

fn line_mid(
    geom: &oblikovati_model::sketch::Sketch2D,
    line: &oblikovati_model::sketch::SketchLine2D,
) -> [f64; 2] {
    let a = geom.point(line.endpoints[0]).unwrap().position;
    let b = geom.point(line.endpoints[1]).unwrap().position;
    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

fn zoom_fit(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.45 });
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn move_measure_panel_aside(world: &mut ApplicationWorld) {
    if let Some((position, _)) = diagnostics::window_geometry("Measure") {
        world.drag(
            [(position[0] + 60.) as i32, (position[1] + 10.) as i32],
            [1280, 200],
        );
    }
}
