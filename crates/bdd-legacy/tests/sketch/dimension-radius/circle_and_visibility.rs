// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 17–19 (circle radius) and visibility Scenario Outline (F8/F9 clearing dimension selection).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    annotation_pixel, arc_points, circle_geometry, circle_place_pixel, circle_point_pixel,
    expect_editor_selected, hover, left_click, open_dimension_type_submenu,
    open_radius_fixture_file, type_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("a circle exists in the active sketch")]
fn circle_exists(world: &mut ApplicationWorld) {
    let (_, r) = circle_geometry(world);
    with_state(|s| s.recorded_radius = Some(r));
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[when("D selects its circumference and Dimension Type is opened")]
fn d_selects_circle_opens_type(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let edge = circle_point_pixel(world, 0.4);
    left_click(world, edge);
    let place = circle_place_pixel(world, 0.6, 1.5);
    open_dimension_type_submenu(world, place);
}

#[then("Diameter is checked and Radius is offered")]
fn diameter_checked_radius_offered(world: &mut ApplicationWorld) {
    let menu = world
        .state()
        .dimension_type
        .expect("expected circle dimension type menu");
    assert_eq!(menu.current, "diameter");
    assert!(!menu.offers_arc_length);
    world.expect_text("Diameter");
    world.expect_text("Radius");
}

#[then("Arc Length is not listed")]
fn arc_length_not_listed(world: &mut ApplicationWorld) {
    assert!(
        !world.frame.runs.iter().any(|run| run.text == "Arc Length"),
        "expected Arc Length not to be listed for a circle"
    );
}

#[when("Radius is selected")]
fn select_radius_for_circle(world: &mut ApplicationWorld) {
    let item = diagnostics::pointer_pixels(world.run("Radius").center());
    left_click(world, item);
    let place = circle_place_pixel(world, 0.6, 1.5);
    hover(world, place);
    world.pump(Vec::new());
}

#[then("the preview becomes a radial leader rounded 16.771")]
fn preview_radial_leader_16_771(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let preview = annotations
        .labels
        .iter()
        .find(|label| label.role == oblikovati_gui::GuiDimensionLabelRole::Preview)
        .expect("expected radial preview");
    assert!(preview.line.is_some(), "expected radial leader line");
    assert!(
        preview.text.contains("16.771"),
        "expected preview rounded 16.771, got {:?}",
        preview.text
    );
}

#[when("placement is performed")]
fn perform_circle_placement(world: &mut ApplicationWorld) {
    let place = circle_place_pixel(world, 0.6, 1.5);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("d74 opens with 16.7706943 mm selected")]
fn d74_opens_16_7706943(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d74"), "16.7706943 mm");
}

#[given(
    "the user opens General Dimension, selects the circle, chooses Radius and places its preview to open the editor"
)]
fn open_circle_radius_editor(world: &mut ApplicationWorld) {
    let (_, r) = circle_geometry(world);
    with_state(|s| s.recorded_radius = Some(r));
    d_selects_circle_opens_type(world);
    select_radius_for_circle(world);
    perform_circle_placement(world);
}

#[given("the circle Radius editor")]
fn circle_radius_editor_open(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d74"), "16.7706943 mm");
}

#[when("separate keys 1 then 5 then Return are performed")]
fn keys_1_5_return(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["1", "5"]);
}

#[then("annotation 15 remains and the circle shrinks")]
fn annotation_15_circle_shrinks(world: &mut ApplicationWorld) {
    world.expect_annotation("15");
    let before = with_state(|s| s.recorded_radius.unwrap());
    let (_, after) = circle_geometry(world);
    assert!(
        after < before - 0.05,
        "expected circle to shrink from {before}, got {after}"
    );
}

#[when("the command is exited and Measure selects the circle")]
fn exit_and_measure_circle(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let edge = circle_point_pixel(world, 0.4);
    left_click(world, edge);
    world.pump(Vec::new());
}

#[then("Curve Radius is 15.000 mm and Diameter is 30.000 mm")]
fn measure_circle_15_30(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Radius 15.000 mm");
    world.expect_measure("Diameter 30.000 mm");
}

#[then("Length is 94.248 mm and Angle is 360.00 deg")]
fn measure_circle_94_248_360(world: &mut ApplicationWorld) {
    world.expect_measure("Length 94.248 mm");
    world.expect_measure("Angle 360.00 deg");
}

#[given("the user edits d74 from 16.7706943 mm to 15 mm and accepts it in this session")]
fn edit_d74_to_15_in_session(world: &mut ApplicationWorld) {
    let (_, r) = circle_geometry(world);
    with_state(|s| s.recorded_radius = Some(r));
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pos = annotation_pixel(world, "d74");
    left_click(world, pos);
    world.pump(Vec::new());
    type_keys_and_return(world, &["1", "5"]);
    world.escape();
    world.pump(Vec::new());
}

#[then("the larger circle and annotation 16.771 return")]
fn larger_circle_and_16_771_return(world: &mut ApplicationWorld) {
    world.expect_annotation("16.771");
    let before = with_state(|s| s.recorded_radius.unwrap());
    let (_, now) = circle_geometry(world);
    assert!(
        (now - before).abs() < 1e-3,
        "expected radius {before}, got {now}"
    );
}

#[then("the smaller circle and annotation 15 return")]
fn smaller_circle_and_15_return(world: &mut ApplicationWorld) {
    world.expect_annotation("15");
    let (_, now) = circle_geometry(world);
    assert!(
        (now - 1.5).abs() < 1e-3,
        "expected radius 1.5 cm, got {now}"
    );
}

#[given(
    "a native part fixture contains an editable 2D sketch with a dimensioned arc and separate geometrically constrained geometry"
)]
fn open_visibility_candidate_fixture(world: &mut ApplicationWorld) {
    open_radius_fixture_file(world, "arc-horizontal-line-candidate", "Sketch1");
    let pts = arc_points(world);
    with_state(|s| s.recorded_arc_points = Some(pts));
}

#[given("geometric constraint glyphs are hidden and no sketch command is active")]
fn glyphs_hidden_and_ready(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F9, false);
    world.pump(Vec::new());
    if world.state().active_spatial_sketch.is_some() {
        let st = world.state().spatial_line.expect("spatial sketch state");
        assert!(!st.show_constraints && !st.active && st.arc_mode.is_none());
        return;
    }
    assert!(world.app().owner.sketch_constraint_marks().is_empty());
    world.expect_ready();
}

fn selected_sketch_picks(
    world: &mut ApplicationWorld,
) -> Vec<oblikovati_session::selection::SketchPick> {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .selected_sketch_picks(edit.sketch)
}

#[given("the arc radius dimension is selected")]
fn select_arc_radius_dimension(world: &mut ApplicationWorld) {
    let pos = annotation_pixel(world, "d44");
    left_click(world, pos);
    world.pump(Vec::new());
    let picks = selected_sketch_picks(world);
    assert!(
        picks.iter().any(|p| matches!(
            p.target(),
            oblikovati_session::selection::SketchPickTarget::Dimension(_)
        )),
        "expected arc radius dimension to be selected, got {picks:?}"
    );
}

#[then("geometric constraint glyphs are hidden")]
fn glyphs_are_hidden(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        world.app().owner.sketch_constraint_marks().is_empty(),
        "expected geometric constraint glyphs to be hidden"
    );
}

#[then("geometric constraint glyphs are shown")]
fn glyphs_are_shown(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        !world.app().owner.sketch_constraint_marks().is_empty(),
        "expected geometric constraint glyphs to be shown"
    );
}

#[then("no sketch object is selected")]
fn no_sketch_object_selected(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_some() {
        let st = world.state().spatial_line.expect("spatial sketch state");
        assert!(
            st.selected_line.is_none()
                && st.selected_arc.is_none()
                && st.selected_point.is_none()
                && st.selected_constraint.is_none(),
            "expected empty 3D sketch selection after F8/F9, got {st:?}"
        );
        return;
    }
    let picks = selected_sketch_picks(world);
    assert!(
        picks.is_empty(),
        "expected empty sketch selection after F8/F9, got {picks:?}"
    );
}

#[then("the radius dimension and arc remain visible in place")]
fn radius_and_arc_remain_in_place(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
    let before = with_state(|s| s.recorded_arc_points.unwrap());
    let now = arc_points(world);
    for (a, b) in before.iter().zip(now.iter()) {
        assert!(
            (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-4,
            "expected arc to remain in place: before={before:?}, now={now:?}"
        );
    }
}
