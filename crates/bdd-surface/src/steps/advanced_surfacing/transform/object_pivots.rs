// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Set Pivot and Center Pivot: each check reads the panel and `objectTransforms.get`, and
//! measures the object (#4405).

use super::pivot_place::{
    MM_IN_CM, ON_SURFACE, SAME_PLACE_MM, ensure_pivot_surface, given_pivot_surface,
};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::body_box,
                notes::{recall, remember},
            },
            edit_panel::{self, set_open_choice},
            geometry_probe::{Point3, distance, edge_poles, edit_arguments, minus},
            shared::{click_ui_widget, create_cv_curve, list_model_features, start_named_tool},
            tool_picks::{accept, begin, pick_at},
            tool_windows::{fill_field, set_checked},
            transform::known_patch::{
                assert_each_cv, keep_cvs, patch_around, scale_surface, turn_surface, turned,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{ObjectTransformInfo, ObjectTransformsGetArgs};
use serde_json::json;

const SET: &str = "Set Pivot";
const CENTER: &str = "Center Pivot";
const CV_BOX: &str = "CV Bounding Box";
const FIELDS: [&str; 3] = ["Pivot X", "Pivot Y", "Pivot Z"];
/// The switches of the two tools.
const SET_SWITCHES: [&str; 2] = ["Rotation pivot", "Scaling pivot"];
const CENTER_SWITCHES: [&str; 2] = ["Rotation", "Scaling"];
const SPAN_CURVE: &str = "SpanCrvX";
/// Parts of the span for the CVs. The steps are not equal, thus the centroid is not the middle.
const SPAN_PARTS: [f64; 4] = [0.0, 0.1, 0.25, 1.0];
/// The note with the values of the placement.
const PLACEMENT: &str = "object-placement";

/// This feature changes only the values of an object, and its row in the browser is not the object.
const ZEROED: &str = "zero-transforms";

/// The feature that made the object as it is now.
fn object_name(world: &BddWorld) -> String {
    let features = list_model_features(world);
    let mut objects = features.iter().rev().filter(|it| it.kind != ZEROED);
    objects.next().expect("an object").name.clone()
}

fn open_with_object(world: &mut BddWorld, tool: &str) {
    let object = object_name(world);
    click_ui_widget(world, &object);
    start_named_tool(world, tool);
}

/// The values that the application gives for the one object of the part.
pub(super) fn placement(world: &BddWorld) -> ObjectTransformInfo {
    let client = world.client().expect("wire client");
    let found = client
        .object_transforms()
        .get(&ObjectTransformsGetArgs::default());
    let found = found.expect("objectTransforms.get").transforms;
    let mut found = found.unwrap_or_default();
    assert_eq!(found.len(), 1, "expected one object, got {found:?}");
    found.remove(0)
}

fn place_values(info: &ObjectTransformInfo) -> Vec<f64> {
    [info.translation, info.rotation_deg, info.scale].concat()
}

fn fill_places(world: &mut BddWorld, place_mm: Point3) {
    for (field, value) in FIELDS.into_iter().zip(place_mm) {
        fill_field(world, field, &format!("{value} mm"));
    }
}

/// Move the pivots with the switch `is_on` to a place in mm.
fn set_pivots(world: &mut BddWorld, place_mm: Point3, is_on: [bool; 2]) {
    open_with_object(world, SET);
    for (name, is_on) in SET_SWITCHES.into_iter().zip(is_on) {
        set_checked(world, name, is_on);
    }
    fill_places(world, place_mm);
    accept(world);
}

/// The panel shows the rotate pivot in its fields and both pivots as text, in mm.
fn assert_shown(world: &mut BddWorld, line: &str, place_mm: Point3) {
    open_with_object(world, SET);
    let [x, y, z] = place_mm;
    expect::text_shown(world, &[&format!("{line}: {x} {y} {z} mm")]);
    if line == ROTATE {
        let fields = FIELDS.map(|field| expect::number_in_field(world, field));
        assert!(
            distance(fields, place_mm) <= SAME_PLACE_MM,
            "expected the pivot at {place_mm:?} mm, got {fields:?} mm"
        );
    }
    edit_panel::close_with(world, "Cancel");
}

const ROTATE: &str = "Rotate pivot";
const SCALE: &str = "Scale pivot";

/// The object has no rotation and no translation, thus its own axes are those of the part.
fn assert_pivot(world: &mut BddWorld, line: &str, place_mm: Point3) {
    assert_shown(world, line, place_mm);
    let info = placement(world);
    let found = match line {
        ROTATE => info.rotate_pivot,
        _ => info.scale_pivot,
    };
    let found = found.map(|cm| cm * MM_IN_CM);
    assert!(
        distance(found, place_mm) <= SAME_PLACE_MM,
        "{line}: expected {place_mm:?} mm, got {found:?} mm"
    );
}

#[given("a surface with both pivots at the origin")]
fn given_surface_with_pivots_at_origin(world: &mut BddWorld) {
    given_pivot_surface(world);
    for line in [ROTATE, SCALE] {
        assert_pivot(world, line, [0.0; 3]);
    }
}

#[given("a surface whose rotate pivot is at \"7 8 9\" and whose scale pivot is at \"11 12 13\"")]
fn given_surface_with_two_pivots(world: &mut BddWorld) {
    given_pivot_surface(world);
    set_pivots(world, [7.0, 8.0, 9.0], [true, false]);
    set_pivots(world, [11.0, 12.0, 13.0], [false, true]);
}

#[given("a surface that has been rotated and scaled")]
fn given_rotated_and_scaled_surface(world: &mut BddWorld) {
    patch_around(world, [4.0, 0.0, 0.0]);
    turn_surface(world, 30.0);
    scale_surface(world, 2.0);
    keep_cvs(world);
    let values = place_values(&placement(world));
    remember(world, PLACEMENT, &values);
}

/// The numbers of the scenario are in the unit of the document, mm; the CVs are in cm.
#[given(
    regex = r#"^a curve whose CVs span (\d+) to (\d+) in X( with both pivots at the origin)?$"#
)]
fn given_curve_cvs_span_x(world: &mut BddWorld, from_mm: f64, to_mm: f64, at_origin: String) {
    create_cv_curve(world, SPAN_CURVE, &span_cvs(from_mm, to_mm));
    if !at_origin.is_empty() {
        assert_pivot(world, ROTATE, [0.0; 3]);
        assert_pivot(world, SCALE, [0.0; 3]);
    }
}

fn span_cvs(from_mm: f64, to_mm: f64) -> [Point3; 4] {
    SPAN_PARTS.map(|part| [(from_mm + part * (to_mm - from_mm)) / MM_IN_CM, 0.0, 0.0])
}

/// The choice stays in the open panel, and the next step uses it.
#[given("Scaling is off")]
fn given_scaling_is_off(world: &mut BddWorld) {
    open_with_object(world, CENTER);
    set_checked(world, CENTER_SWITCHES[1], false);
}

#[given("Scaling pivot is off")]
fn given_scaling_pivot_is_off(world: &mut BddWorld) {
    open_with_object(world, SET);
    set_checked(world, SET_SWITCHES[1], false);
}

fn panel_is_open(world: &BddWorld, switch: &str) -> bool {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    nodes.iter().any(|node| node.name == switch)
}

#[when("I centre its pivot")]
fn when_center_pivot(world: &mut BddWorld) {
    open_with_object(world, CENTER);
    accept(world);
    let middle = box_middle_mm(world);
    assert_shown(world, ROTATE, middle);
}

#[when("I centre the pivot with CV Bounding Box")]
#[given("I have centred the pivot with CV Bounding Box")]
fn when_center_pivot_by_box(world: &mut BddWorld) {
    if !panel_is_open(world, CENTER_SWITCHES[1]) {
        open_with_object(world, CENTER);
    }
    set_open_choice(world, "Method", CV_BOX);
    accept(world);
}

/// A symmetric patch has the centroid of its CVs at the middle of its box.
fn box_middle_mm(world: &BddWorld) -> Point3 {
    let [low, high] = body_box(world, &object_name(world));
    let middle = [0, 1, 2].map(|axis| (low[axis] + high[axis]) * 0.5 * MM_IN_CM);
    // The panel has six digits after the point, and the sum changes a negative zero.
    middle.map(|mm| (mm * 1e6).round() / 1e6 + 0.0) // tol:display
}

#[then("the pivot lies at the centre of the surface's bounding box")]
fn then_pivot_at_box_centre(world: &mut BddWorld) {
    let middle = box_middle_mm(world);
    assert_pivot(world, ROTATE, middle);
    assert_pivot(world, SCALE, middle);
}

#[when(
    regex = r#"^I set (?:the|a) pivot to "?(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"?$"#
)]
fn when_set_pivot(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    ensure_pivot_surface(world);
    if !panel_is_open(world, SET_SWITCHES[1]) {
        open_with_object(world, SET);
    }
    fill_places(world, [x, y, z]);
    accept(world);
    assert_shown(world, ROTATE, [x, y, z]);
}

#[when("I set both pivots to \"10 10 0\"")]
fn when_set_both_pivots(world: &mut BddWorld) {
    let place = [10.0, 10.0, 0.0];
    set_pivots(world, place, [true; 2]);
    assert_shown(world, ROTATE, place);
    assert_shown(world, SCALE, place);
}

/// Another place of the end CV only; the pivot is not a part of the curve.
#[when("I move one end CV so that the CVs span 0 to 200 in X")]
fn when_move_end_cv(world: &mut BddWorld) {
    let mut cvs = span_cvs(0.0, 100.0);
    cvs[3] = [20.0, 0.0, 0.0];
    edit_arguments(world, SPAN_CURVE, &json!({ "points": cvs }));
    let end = edge_poles(world, SPAN_CURVE, 0)[3];
    assert!(distance(end, cvs[3]) * MM_IN_CM <= SAME_PLACE_MM, "{end:?}");
}

#[then(
    regex = r#"^subsequent rotations turn about (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn then_rotations_turn_about(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    let pivot = [x, y, z].map(|value| value / MM_IN_CM);
    begin(world, "Rotational Scale");
    pick_at(world, "Objects", ON_SURFACE);
    fill_field(world, "Angle", "90 deg");
    accept(world);
    assert_each_cv(world, |start| {
        let arm = turned(minus(start, pivot), 90.0);
        std::array::from_fn(|axis| pivot[axis] + arm[axis])
    });
}

/// The pivots are equal here, and a "50" at another place of the window is not the pivot.
#[then(regex = r#"^the pivot X is (\d+)$"#)]
fn then_pivot_x(world: &mut BddWorld, x: f64) {
    assert_pivot(world, ROTATE, [x, 0.0, 0.0]);
    assert_pivot(world, SCALE, [x, 0.0, 0.0]);
}

#[then(regex = r#"^the (rotate|scale) pivot X is (\d+)$"#)]
fn then_one_pivot_x(world: &mut BddWorld, which: String, x: f64) {
    assert_pivot(world, line_of(&which), [x, 0.0, 0.0]);
}

fn line_of(which: &str) -> &'static str {
    if which == "rotate" { ROTATE } else { SCALE }
}

#[then(regex = r#"^the (rotate|scale) pivot is at "(\d+) (\d+) (\d+)"$"#)]
fn then_one_pivot_at(world: &mut BddWorld, which: String, x: f64, y: f64, z: f64) {
    assert_pivot(world, line_of(&which), [x, y, z]);
}

#[then("its rotate pivot and its scale pivot are at the local origin")]
fn then_both_pivots_at_origin(world: &mut BddWorld) {
    for line in [ROTATE, SCALE] {
        assert_pivot(world, line, [0.0; 3]);
    }
}

#[then("the scale pivot is at the origin")]
fn then_scale_pivot_at_origin(world: &mut BddWorld) {
    assert_pivot(world, SCALE, [0.0; 3]);
}

#[then("every control vertex of the surface has the same world position as before")]
fn then_cvs_stay(world: &mut BddWorld) {
    assert_each_cv(world, |start| start);
}

#[then("the translation, rotation and scale values of the surface are unchanged")]
fn then_placement_stays(world: &mut BddWorld) {
    let values = place_values(&placement(world));
    assert_eq!(values, recall(world, PLACEMENT), "the placement");
}
