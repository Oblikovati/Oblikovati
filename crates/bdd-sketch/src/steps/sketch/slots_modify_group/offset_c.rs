// SPDX-License-Identifier: GPL-2.0-only
//! Offset of an ellipse, and of a circle in a section sketch (#4306, #4430).

use super::{common, offset_tool};
use crate::steps::{
    expect,
    sketch::{
        curve_format,
        dimensions_group::annotation,
        model_checks,
        pick::{self, Target},
        splines_ellipse_group::{
            ellipse_draw::{self, Oval},
            ellipse_pick,
        },
        trace,
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    wire::{
        AddFeatureArgs, AddSketchEntityArgs, BodySetVisibleArgs, CreateSketchArgs,
        ProjectCutEdgesArgs,
    },
};

/// The distance that the scenarios type, in centimeters.
const DISTANCE: f64 = 0.1;
/// A place on the curve, away from its named points and from the text of the distance.
const ON_CURVE: f64 = 2.2;
const CURVE_PARTS: usize = 24;
/// The part of the major radius from the center to the pointer.
const POINTER_PART: f64 = 1.5;
const RADIUS_CM: f64 = 1.0;
const RESULT_CM: f64 = 0.8;
const SAME_CM: f64 = 1.0e-6; // tol:test

fn source_oval(world: &BddWorld) -> Oval {
    let fixture = world.sketch.kv.get(ellipse_draw::FIXTURE);
    match fixture.map(String::as_str) {
        Some("rotated-measured") => ellipse_draw::ROTATED,
        Some("horizontal-selection-candidate") => ellipse_draw::INITIAL,
        other => panic!("fixture {other:?}: expected one with a known ellipse"),
    }
}

/// The result has both radii longer by the distance.
fn outer_oval(world: &BddWorld) -> Oval {
    let source = source_oval(world);
    Oval {
        radii: source.radii.map(|radius| radius + DISTANCE),
        ..source
    }
}

fn on_oval(world: &BddWorld, oval: Oval) -> Target {
    Target::At(ellipse_draw::place_on_curve(world, oval, ON_CURVE))
}

fn oval_is_visible(world: &mut BddWorld, oval: Oval, shown: bool) {
    let turn = |part: usize| (part as f64 + 0.5) / CURVE_PARTS as f64 * std::f64::consts::TAU;
    let places: Vec<[f64; 2]> = (0..CURVE_PARTS)
        .map(|part| ellipse_draw::place_on_curve(world, oval, turn(part)))
        .collect();
    offset_tool::curve_is_visible(world, &places, shown);
}

fn point_outside(world: &mut BddWorld) {
    let mut oval = source_oval(world);
    oval.radii = oval.radii.map(|radius| radius * POINTER_PART);
    let at = on_oval(world, oval);
    pick::hover(world, at);
}

#[when("the user starts Offset and clicks the ellipse perimeter")]
fn start_offset_click_ellipse(world: &mut BddWorld) {
    offset_tool::open(world);
    let at = on_oval(world, source_oval(world));
    offset_tool::select(world, at);
}

#[then("an offset distance input appears near the pointer")]
fn offset_distance_input_appears(world: &mut BddWorld) {
    expect::field_enabled(world, "Distance", true);
    point_outside(world);
    let distance = expect::number_in_field(world, "Distance");
    assert!(distance > 0.0, "distance to the pointer: got {distance} mm");
}

#[when("the user types 1 into that input without accepting it")]
fn type_1_without_accepting(world: &mut BddWorld) {
    offset_tool::type_distance(world, "1");
}

#[then("the typed input is canceled and the pointer-derived distance is shown again")]
fn typed_input_canceled_pointer_restored(world: &mut BddWorld) {
    let shown = || expect::number_in_field(world, "Distance");
    let restored = crate::wait::wait_for(std::time::Duration::from_secs(3), || {
        ((shown() - 1.0).abs() > 0.1).then_some(())
    });
    assert!(
        restored.is_some(),
        "distance: expected the one of the pointer, got {}",
        shown()
    );
    expect::normal_text(world, "Distance");
}

#[then("the sketch returns to Ready without placing an offset")]
fn ready_without_offset(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[when("the user enters 1 mm and accepts the outward offset")]
fn enter_1mm_accept_outward_ellipse(world: &mut BddWorld) {
    point_outside(world);
    offset_tool::type_distance(world, "1 mm");
    common::tap_key_step(world, "Return");
}

#[then("a new outer curve appears and Offset requests another source curve")]
fn new_outer_ellipse_appears(world: &mut BddWorld) {
    trace::has_new(world, "ellipse", 1);
    offset_tool::asks_for_source(world);
    oval_is_visible(world, outer_oval(world), true);
}

#[when("the user presses Escape and selects the new outer curve")]
fn escape_and_select_outer_ellipse(world: &mut BddWorld) {
    offset_tool::leave(world);
    let at = on_oval(world, outer_oval(world));
    pick::click(world, at);
}

/// Only the ellipse `number` is selected, and its format is `construction`.
fn only_ellipse_selected(world: &mut BddWorld, number: usize, construction: bool) {
    expect::selected(world, 1);
    let ovals = [source_oval(world), outer_oval(world)];
    for (index, oval) in ovals.into_iter().enumerate() {
        let at = ellipse_draw::place_on_curve(world, oval, ON_CURVE + 1.5);
        pick::has_selection_color(world, at, index == number);
    }
    let rows = trace::shapes(world);
    let ellipses: Vec<_> = rows.iter().filter(|row| row.kind == "ellipse").collect();
    assert_eq!(
        ellipses[number].construction, construction,
        "format: {ellipses:?}"
    );
}

#[then("the new curve is the only selected object and is ordinary geometry")]
fn new_curve_selected_ordinary(world: &mut BddWorld) {
    only_ellipse_selected(world, 1, false);
}

#[when("the user clicks the original inner ellipse perimeter")]
fn click_original_inner_ellipse(world: &mut BddWorld) {
    let at = on_oval(world, source_oval(world));
    pick::click(world, at);
}

#[then("the original ellipse is the only selected object and remains construction geometry")]
fn original_ellipse_selected_construction(world: &mut BddWorld) {
    only_ellipse_selected(world, 0, true);
}

#[then("both curves remain visible")]
fn both_curves_remain_visible(world: &mut BddWorld) {
    trace::has_new(world, "ellipse", 1);
    oval_is_visible(world, outer_oval(world), true);
}

#[given("the user converts the ellipse to Construction and creates an outward 1 mm offset")]
fn convert_ellipse_construction_and_offset(world: &mut BddWorld) {
    ellipse_pick::ready(world);
    let source = on_oval(world, source_oval(world));
    curve_format::apply_and_clear(world, source, "Construction");
    start_offset_click_ellipse(world);
    enter_1mm_accept_outward_ellipse(world);
    new_outer_ellipse_appears(world);
}

#[given("the user exits Offset and restores the original ellipse to ordinary format")]
fn exit_offset_restore_original_ordinary(world: &mut BddWorld) {
    offset_tool::leave(world);
    let source = on_oval(world, source_oval(world));
    curve_format::apply_and_clear(world, source, "Construction");
    let rows = trace::shapes(world);
    let mut ellipses = rows.iter().filter(|row| row.kind == "ellipse");
    assert!(
        ellipses.all(|row| !row.construction),
        "format: got {rows:?}"
    );
}

#[when("the user clicks the original ellipse center and opens the nearby pick chooser")]
fn click_original_ellipse_center_open_chooser(world: &mut BddWorld) {
    ellipse_pick::click_center(world);
    pick::chooser_open(world);
}

#[then("the chooser lists \"1. Point (Sketch1)\" followed by \"2. Constraint\"")]
fn chooser_lists_point_then_constraint(world: &mut BddWorld) {
    pick::chooser_lists(world, &["Point", "Constraint"]);
}

#[then("the original ellipse and its major-axis indicator are highlighted")]
fn original_ellipse_and_axis_highlighted(world: &mut BddWorld) {
    let source = source_oval(world);
    let [x, y] = ellipse_draw::center(world);
    let on_axis = [0.3, 0.0].map(|part| part * source.radii[0]);
    pick::has_selection_color(world, [x + on_axis[0], y + on_axis[1]], true);
    let at = ellipse_draw::place_on_curve(world, source, ON_CURVE + 1.5);
    pick::has_selection_color(world, at, true);
}

#[then("the offset curve remains visible")]
fn offset_curve_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 2);
    oval_is_visible(world, outer_oval(world), true);
}

#[given(
    "a disposable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited"
)]
fn open_empty_xy(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given(
    "the user draws a 10 mm radius circle in Sketch1 and extrudes it symmetrically 20 mm to create a cylindrical solid"
)]
fn draw_circle_and_extrude(world: &mut BddWorld) {
    let circle = AddSketchEntityArgs {
        sketch_index: common::active_sketch_index(world),
        kind: "circle".into(),
        points: Some(vec![crate::mm_point([0.0, 0.0])]),
        radius: "10 mm".into(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    client
        .sketch()
        .add_entity(&circle)
        .expect("sketch.addEntity(circle)");
    common::open_ribbon_tool(world, "Sketch", "Finish Sketch");
    let args = serde_json::json!({"sketchIndex": 0, "distance": "20 mm", "direction": "symmetric"});
    let extrude = AddFeatureArgs {
        kind: "extrude".into(),
        args: JsonValue(Some(args)),
    };
    let client = world.client().expect("wire client");
    client
        .features()
        .add(&extrude)
        .expect("features.add(extrude)");
    model_checks::bodies_are_shown(world, true);
}

/// Create a sketch on the XY plane and open it.
fn add_sketch(world: &mut BddWorld) {
    let on_xy = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let created = client.sketch().create(&on_xy).expect("sketch.create(xy)");
    common::edit_and_sync(world, created.sketch_index);
}

#[given("the user creates and finishes an empty Sketch2")]
fn create_empty_sketch2(world: &mut BddWorld) {
    add_sketch(world);
    common::open_ribbon_tool(world, "Sketch", "Finish Sketch");
}

#[given("the user creates and edits Sketch3 on the original XY plane through the cylinder")]
fn create_and_edit_sketch3(world: &mut BddWorld) {
    add_sketch(world);
    assert_eq!(common::active_sketch_index(world), 2, "index of Sketch3");
}

#[given("the user invokes Project Cut Edges to create the circular section in Sketch3")]
fn invoke_project_cut_edges(world: &mut BddWorld) {
    let sketch_index = common::active_sketch_index(world);
    let client = world.client().expect("wire client");
    let section = client
        .sketch()
        .project_cut_edges(&ProjectCutEdgesArgs { sketch_index });
    section.expect("sketch.projectCutEdges");
    let circles = offset_tool::circles(world);
    let is_section = circles.len() == 1 && (circles[0].1 - RADIUS_CM).abs() < SAME_CM;
    assert!(
        is_section,
        "section: expected one circle of 1 cm, got {circles:?}"
    );
}

#[given(
    "the sketch is being edited with the solid body visible and obscuring the interior of the projected circle"
)]
fn solid_body_visible_obscuring(world: &mut BddWorld) {
    model_checks::bodies_are_shown(world, true);
    pick::look_at_sketch(world);
}

#[when("the user invoke Offset and select the circle's right edge")]
fn invoke_offset_select_right_edge(world: &mut BddWorld) {
    offset_tool::open(world);
    let ([x, y], radius) = offset_tool::circles(world)[0];
    offset_tool::select(world, Target::At([x + radius, y]));
}

#[when("the user enter an offset distance of 2 mm and confirm")]
fn enter_offset_2mm_and_confirm(world: &mut BddWorld) {
    offset_tool::type_distance(world, "2 mm");
    common::tap_key_step(world, "Return");
}

#[then("a 2 mm annotation appears and Offset requests another source curve")]
fn two_mm_annotation_and_requests_curve(world: &mut BddWorld) {
    trace::has_new(world, "circle", 1);
    annotation::shown(world, &["2"]);
    offset_tool::asks_for_source(world);
}

#[when("the user press Escape and hide the solid body")]
fn escape_and_hide_solid_body(world: &mut BddWorld) {
    offset_tool::leave(world);
    let client = world.client().expect("wire client");
    let listed = client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    for body in listed.bodies.unwrap_or_default() {
        let hidden = BodySetVisibleArgs {
            body_index: body.index,
            visible: false,
        };
        client.body().set_visible(&hidden).expect("body.setVisible");
    }
    model_checks::bodies_are_shown(world, false);
}

#[then("the inner circle is visible and remains in the sketch")]
fn inner_circle_visible(world: &mut BddWorld) {
    let circles = offset_tool::circles(world);
    let ([x, y], radius) = *circles.get(1).expect("the inner circle in the sketch");
    assert!(
        (radius - RESULT_CM).abs() < SAME_CM,
        "inner circle: got {radius} cm"
    );
    let turn = |part: usize| (part as f64 + 0.5) / CURVE_PARTS as f64 * std::f64::consts::TAU;
    let place = |part| [x + radius * turn(part).cos(), y + radius * turn(part).sin()];
    let places: Vec<[f64; 2]> = (0..CURVE_PARTS).map(place).collect();
    offset_tool::curve_is_visible(world, &places, true);
}
