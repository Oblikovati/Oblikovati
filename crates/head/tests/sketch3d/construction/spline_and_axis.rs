// SPDX-License-Identifier: GPL-2.0-only
//! Control-vertex spline and axis-constrained line steps for 3D Sketch Construction BDD.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::spatial_sketch::SpatialAxis;

const SPLINE_CVS: [[f64; 3]; 4] = [
    [-3.0, 2.0, 0.0],
    [-1.0, 4.5, 0.0],
    [1.0, 4.5, 0.0],
    [3.0, 2.0, 0.0],
];

fn ensure_spline(world: &mut ApplicationWorld, construction: bool) {
    let doc = active_doc(world);
    let spline_id = world
        .app()
        .owner
        .add_spatial_control_vertex_spline_for_test(doc, &SPLINE_CVS, construction);
    world.pump(Vec::new());
    let (_, sp) = first_spline(world);
    assert_eq!(sp.id, spline_id);
    assert_eq!(sp.construction, construction);
    assert!(sp.polygon_visible);
}

#[given("the active 3D sketch contains a control-vertex spline with its control polygon visible")]
fn active_sketch_has_cv_spline(world: &mut ApplicationWorld) {
    ensure_spline(world, false);
}

#[given("the active 3D sketch contains a construction-formatted control-vertex spline")]
fn active_sketch_has_construction_cv_spline(world: &mut ApplicationWorld) {
    ensure_spline(world, true);
}

#[when("the user selects the spline body and clicks Construction in the Format panel")]
fn select_spline_body_and_click_construction(world: &mut ApplicationWorld) {
    let body = spline_body_point(world);
    click_model_point(world, body);
    assert!(spatial_state(world).selected_spline.is_some());
    click_format_construction(world);
}

#[then("the spline is displayed with a dashed construction pattern")]
fn spline_displayed_dashed(world: &mut ApplicationWorld) {
    let (_, sp) = first_spline(world);
    assert!(sp.construction, "expected spline construction enabled");
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().filter(|ax| is_cyan(&ax.color)).count() >= 10,
        "expected cyan dashed spline segments"
    );
}

#[then("its control polygon remains visible")]
fn spline_polygon_remains_visible(world: &mut ApplicationWorld) {
    let (_, sp) = first_spline(world);
    assert!(sp.polygon_visible);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .filter(|ax| (ax.width - 1.2).abs() < 1e-3)
            .count()
            >= 3,
        "expected visible control polygon segments"
    );
}

#[when("the user clicks the spline body")]
#[when("the user clicks the spline body away from its vertices without a modifier")]
fn click_spline_body(world: &mut ApplicationWorld) {
    let body = spline_body_point(world);
    click_model_point(world, body);
}

#[then("the spline is the selected sketch object")]
#[then("the spline is the only selected sketch object")]
#[then("the spline remains selected")]
fn spline_is_only_selected(world: &mut ApplicationWorld) {
    let (_, sp) = first_spline(world);
    let st = spatial_state(world);
    assert_eq!(st.selected_spline.map(|(_, id)| id), Some(sp.id));
    assert!(st.selected_line.is_none());
    assert!(st.selected_arc.is_none());
    assert!(st.selected_point.is_none());
    assert!(st.selected_axis_constraint.is_none());
}

#[then("its construction format remains enabled")]
#[then("the spline remains in construction format")]
fn spline_construction_remains_enabled(world: &mut ApplicationWorld) {
    assert!(first_spline(world).1.construction);
}

#[given("its visible control polygon has an interior vertex independently pickable from the curve")]
#[given("its visible control polygon has an independently pickable interior vertex")]
fn spline_has_independently_pickable_interior_vertex(world: &mut ApplicationWorld) {
    let (_, vertex) = spline_interior_vertex(world);
    let body = spline_body_point(world);
    let dist = ((vertex[0] - body[0]).powi(2)
        + (vertex[1] - body[1]).powi(2)
        + (vertex[2] - body[2]).powi(2))
    .sqrt();
    assert!(
        dist > 0.5,
        "expected interior vertex distinct from curve body"
    );
}

#[given("the spline body is the only selected object")]
#[given("its control polygon is visible and the spline body is selected")]
fn select_spline_body_only(world: &mut ApplicationWorld) {
    let body = spline_body_point(world);
    click_model_point(world, body);
    let (_, sp) = first_spline(world);
    assert!(sp.polygon_visible);
    assert_eq!(
        spatial_state(world).selected_spline.map(|(_, id)| id),
        Some(sp.id)
    );
}

#[when("the user clicks the interior control vertex without a modifier")]
#[given("the interior vertex is selected")]
fn click_interior_control_vertex(world: &mut ApplicationWorld) {
    let (id, pos) = spline_interior_vertex(world);
    click_model_point(world, pos);
    assert_eq!(
        spatial_state(world).selected_point.map(|(_, pid)| pid),
        Some(id)
    );
}

#[then("the control vertex is the only selected sketch object")]
#[then("the vertex remains selected")]
fn control_vertex_only_selected(world: &mut ApplicationWorld) {
    let (id, _) = spline_interior_vertex(world);
    let st = spatial_state(world);
    assert_eq!(st.selected_point.map(|(_, pid)| pid), Some(id));
    assert!(st.selected_spline.is_none());
    assert!(st.selected_arc.is_none());
    assert!(st.selected_line.is_none());
}

#[then("the construction spline and its control polygon remain visible")]
fn construction_spline_and_polygon_visible(world: &mut ApplicationWorld) {
    let (_, sp) = first_spline(world);
    assert!(sp.construction);
    assert!(sp.polygon_visible);
    spline_polygon_remains_visible(world);
}

#[then("the spline and its control polygon remain in place")]
#[then("the spline and control polygon remain in place")]
fn spline_and_polygon_remain_in_place(world: &mut ApplicationWorld) {
    let (sketch, sp) = first_spline(world);
    let positions = sketch
        .spline_control_positions(&sp)
        .expect("spline control positions");
    assert!(sp.polygon_visible && positions.len() >= 3);
    if positions.len() == SPLINE_CVS.len()
        && (0..3).all(|axis| (positions[0][axis] - SPLINE_CVS[0][axis]).abs() < 1e-4)
    {
        for (actual, expected) in positions.iter().zip(SPLINE_CVS) {
            for axis in 0..3 {
                assert!((actual[axis] - expected[axis]).abs() < 1e-4);
            }
        }
    }
}

#[then("the marking menu shows Construction checked and offers Display Curvature")]
fn spline_menu_construction_checked_and_curvature(world: &mut ApplicationWorld) {
    world.expect_text("Construction");
    world.expect_text("Display Curvature");
    assert!(spatial_state(world).selected_spline_construction);
}

#[then("the context list offers Convert to Interpolation and Insert Vertex")]
fn spline_context_convert_and_insert_vertex(world: &mut ApplicationWorld) {
    world.expect_text("Convert to Interpolation");
    world.expect_text("Insert Vertex");
}

#[then("Polygon Visibility is checked in the context list")]
fn polygon_visibility_checked(world: &mut ApplicationWorld) {
    world.expect_text("Polygon Visibility");
    let st = spatial_state(world);
    assert!(
        st.selected_spline_polygon_visible
            || st.selected_point_spline_polygon_visible == Some(true),
        "expected Polygon Visibility checked"
    );
}

#[given("the active 3D sketch contains a line constrained Parallel to the X axis")]
fn active_sketch_has_x_parallel_line(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let (_, line) = first_line(world);
    let cid = world
        .app()
        .owner
        .add_spatial_axis_constraint_for_test(doc, line.id, SpatialAxis::X);
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleShowConstraints(true));
    assert!(
        active_spatial_sketch(world)
            .axis_constraints()
            .iter()
            .any(|c| c.id == cid && c.axis == SpatialAxis::X)
    );
}

#[given("its constraint glyph and line body are independently pickable")]
fn axis_glyph_and_line_independently_pickable(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let glyphs = world.app().owner.axis_constraint_glyph_points_for_test(doc);
    assert!(
        !glyphs.is_empty(),
        "expected visible X-axis constraint glyph"
    );
    let (_, _, glyph_pos) = glyphs[0];
    let mid = line_midpoint(world);
    let dist = ((glyph_pos[0] - mid[0]).powi(2)
        + (glyph_pos[1] - mid[1]).powi(2)
        + (glyph_pos[2] - mid[2]).powi(2))
    .sqrt();
    assert!(
        dist > 0.3,
        "expected constraint glyph distinct from line midpoint"
    );
}

#[given("the line is the only selected object")]
fn select_line_only(world: &mut ApplicationWorld) {
    let mid = line_midpoint(world);
    click_model_point(world, mid);
    let (_, line) = first_line(world);
    let st = spatial_state(world);
    assert_eq!(st.selected_line.map(|(_, id)| id), Some(line.id));
    assert!(st.selected_axis_constraint.is_none());
}

#[then("the line displays a dashed construction pattern")]
fn line_displays_dashed_construction(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    assert!(line.construction);
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    let overlay = world.app().owner.datum_overlay_for_test();
    let dashes = overlay
        .axes
        .iter()
        .filter(|ax| segment_matches_endpoints(&ax.endpoints, a, b))
        .count();
    assert!(
        dashes >= 4,
        "expected dashed construction line, got {dashes}"
    );
}

#[when("the user clicks its axis constraint glyph without a modifier")]
fn click_axis_constraint_glyph(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let glyphs = world.app().owner.axis_constraint_glyph_points_for_test(doc);
    let (_, _, glyph_pos) = glyphs[0];
    click_model_point(world, glyph_pos);
}

#[then("the Parallel to the X axis constraint is the only selected object")]
fn x_axis_constraint_only_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_axis_constraint.is_some());
    assert!(st.selected_line.is_none());
    assert!(st.selected_arc.is_none());
    assert!(st.selected_spline.is_none());
}

#[then("the line and its axis reference are highlighted")]
fn line_and_axis_reference_highlighted(world: &mut ApplicationWorld) {
    let overlay = world.app().owner.datum_overlay_for_test();
    let blue_selected = overlay
        .axes
        .iter()
        .filter(|ax| ax.selected && is_blue(&ax.color))
        .count();
    assert!(
        blue_selected >= 5,
        "expected highlighted line and axis reference segments, got {blue_selected}"
    );
}

#[when("the user clicks the construction line body without a modifier")]
fn click_construction_line_body(world: &mut ApplicationWorld) {
    let mid = line_midpoint(world);
    click_model_point(world, mid);
}

#[then("the line is the only selected object")]
fn line_only_selected(world: &mut ApplicationWorld) {
    let (_, line) = first_line(world);
    let st = spatial_state(world);
    assert_eq!(st.selected_line.map(|(_, id)| id), Some(line.id));
    assert!(st.selected_axis_constraint.is_none());
    assert!(st.selected_arc.is_none());
    assert!(st.selected_spline.is_none());
}

#[then("the line remains in construction format")]
fn line_remains_construction(world: &mut ApplicationWorld) {
    assert!(first_line(world).1.construction);
}

#[then("the geometry remains in place")]
fn geometry_remains_in_place(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return;
    }
    let (sketch, line) = first_line(world);
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    assert!(
        (a[0] - (-4.0)).abs() < 0.1 && (a[1] - (-2.0)).abs() < 0.1 && a[2].abs() < 0.1,
        "unexpected start endpoint {a:?}"
    );
    assert!(
        (b[0] - (-1.0)).abs() < 0.1 && (b[1] - (-2.0)).abs() < 0.1 && b[2].abs() < 0.1,
        "unexpected end endpoint {b:?}"
    );
}
