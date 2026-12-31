// SPDX-License-Identifier: GPL-2.0-only
//! Curves that a user draws on a surface, and trims along them (#4405).
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::add_flat_patch,
                notes::{recall, remember},
            },
            geometry_probe::{
                Point3, edge_key, face_key, feature_body, feature_id, largest, nearest_on_edge,
                surface_at,
            },
            shared::{add_named_feature, click_ui_widget, list_model_features},
            tool_picks::{accept, begin, made, new_features, pick_at, pick_face_near},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{BodySetVisibleArgs, CurveOnSurfaceReport, FeatureRefArgs};
use serde_json::json;

const TOOL: &str = "New Curve on Surface";
const PATCH: &str = "DrawnPatch";
const CURVE: &str = "DrawnCurve";
const HIDDEN_CURVE: &str = "HiddenCurve";
/// The first surface of this feature of the fixture is patch P1.
const FIXTURE_PATCH: &str = "two-patch-g0-gap";
/// Four places on P1 in its parameters. The first and the last one are corners, thus the curve
/// divides the patch.
const ACROSS: [[f64; 2]; 4] = [[0.0, 0.0], [0.5, 0.3], [0.6, 0.7], [0.0, 1.0]];
/// A place on the part of P1 that is not between the curve and the edge.
const BESIDE: [f64; 2] = [0.85, 0.5];
/// Four places inside the patch.
const INSIDE: [Point3; 4] = [
    [3.0, 3.0, 0.0],
    [7.0, 3.0, 0.0],
    [7.0, 7.0, 0.0],
    [3.0, 7.0, 0.0],
];
/// A click has the accuracy of one pixel of the view.
const CLICK_CM: f64 = 0.05;

/// P1 is not flat, thus its places come from the surface.
fn places_on_p1(world: &BddWorld) -> [Point3; 4] {
    ACROSS.map(|place| surface_at(world, FIXTURE_PATCH, place).0)
}

fn click_places(world: &mut BddWorld, places: &[Point3]) {
    for at in places {
        pick_at(world, "Points", *at);
    }
}

/// Add a flat patch, start the tool, and click `places` on the patch.
fn begin_on_flat_patch(world: &mut BddWorld, places: &[Point3]) {
    add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
    begin(world, TOOL);
    pick_face_near(world, "Surface", [5.0, 5.0, 0.0]);
    click_places(world, places);
}

/// Draw a curve through `places` on a flat patch, and return its name.
pub(crate) fn draw_on_flat_patch(world: &mut BddWorld, places: &[Point3]) -> String {
    begin_on_flat_patch(world, places);
    accept(world);
    made(world)
}

/// Draw a curve through `INSIDE` with the panel; each of `toggles` is on.
fn draw_inside(world: &mut BddWorld, toggles: &[&str]) -> String {
    begin_on_flat_patch(world, &INSIDE);
    for toggle in toggles {
        click_ui_widget(world, toggle);
    }
    accept(world);
    made(world)
}

/// The state of the curve `name`, which the document reports.
fn state_of(world: &BddWorld, name: &str) -> CurveOnSurfaceReport {
    let args = FeatureRefArgs {
        id: feature_id(world, name),
    };
    let client = world.client().expect("wire client");
    let read = client.features().get(&args);
    let read = read.unwrap_or_else(|e| panic!("features.get({name:?}): {e}"));
    let report = read.feature.outputs.and_then(|made| made.surface_report);
    let state = report.and_then(|report| report.curve_on_surface);
    *state.unwrap_or_else(|| panic!("{name:?}: expected the report of a curve on a surface"))
}

/// Select the patch and the curve in the panel of the trim.
fn pick_trim(world: &mut BddWorld, target: Point3, on_curve: Point3) {
    begin(world, "Surface.Trim");
    pick_at(world, "Target Surface", target);
    pick_at(world, "Cutting Plane, Edge, or Curve", on_curve);
}

#[given("New Curve on Surface is active with degree 3")]
fn given_new_curve_on_surface(world: &mut BddWorld) {
    begin(world, TOOL);
    expect::field_value(world, "Degree", "3");
}

#[when("I pick patch P1 and click four points on it and finish")]
fn when_draw_on_patch(world: &mut BddWorld) {
    pick_face_near(world, "Surface", [5.0, 5.0, 0.0]);
    let places = places_on_p1(world);
    click_places(world, &places);
    accept(world);
}

#[then("a curve-on-surface lies on P1 through those points")]
fn then_curve_through_points(world: &mut BddWorld) {
    let name = made(world);
    let places = places_on_p1(world);
    let gaps = nearest_on_edge(world, &name, 0, &places).distances;
    let is_near = largest(&gaps) <= CLICK_CM;
    assert!(is_near, "distances in cm from the clicked places: {gaps:?}");
    let distance = state_of(world, &name).max_distance;
    assert!(distance <= 1e-4, "{distance} cm from the patch");
}

/// The trim takes the curve as its tool, and it then makes a surface with a smaller boundary.
#[then("it can be used as a trim boundary")]
fn then_curve_trims_patch(world: &mut BddWorld) {
    let curve = made(world);
    let target = surface_at(world, FIXTURE_PATCH, BESIDE).0;
    let on_curve = places_on_p1(world)[1];
    pick_trim(world, target, on_curve);
    accept(world);
    assert_eq!(new_features(world).len(), 1, "the trimmed patch");
    assert!(state_of(world, &curve).used_by_trim, "{curve:?}");
}

#[given("a Visual curve on surface")]
fn given_visual_curve(world: &mut BddWorld) {
    let name = draw_inside(world, &["Closed", "Visual"]);
    assert_eq!(state_of(world, &name).usage, "visual");
}

#[when("I use it as a trim input")]
fn when_trim_with_visual_curve(world: &mut BddWorld) {
    pick_trim(world, [9.0, 5.0, 0.0], INSIDE[1]);
}

/// The tool gives a reason, and OK stays unavailable.
#[then("it is rejected")]
fn then_visual_curve_rejected(world: &mut BddWorld) {
    expect::text_shown(world, &["visual curve cannot trim"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[given("a patch with a closed curve-on-surface that no trim uses")]
fn given_unused_closed_curve(world: &mut BddWorld) {
    let name = draw_inside(world, &["Closed"]);
    assert!(!state_of(world, &name).used_by_trim, "{name:?}");
    let patch = face_key(world, PATCH);
    remember(world, PATCH, &as_numbers(&patch));
}

/// A note of a scenario has only numbers.
fn as_numbers(key: &str) -> Vec<f64> {
    key.bytes().map(f64::from).collect()
}

#[when("I trim the patch along that curve")]
fn when_trim_along_curve(world: &mut BddWorld) {
    pick_trim(world, [9.0, 5.0, 0.0], INSIDE[1]);
    accept(world);
    made(world);
}

/// The curve of the panel is the only one in the part.
fn drawn_curve(world: &BddWorld) -> String {
    let features = list_model_features(world).into_iter();
    let mut names = features.map(|feature| feature.name);
    let found = names.find(|name| name.starts_with("CurveOnSurface"));
    found.expect("a curve on the surface in the model")
}

#[then("the curve is reported as part of the trim boundary of the patch")]
fn then_curve_is_trim_boundary(world: &mut BddWorld) {
    let name = drawn_curve(world);
    assert!(state_of(world, &name).used_by_trim, "{name:?}");
}

/// The trimmed surface takes the place of the patch, and the curve keeps its reference to the patch.
#[then("it is still listed among the curves-on-surface of the patch")]
fn then_curve_is_on_patch(world: &mut BddWorld) {
    let name = drawn_curve(world);
    let surface = state_of(world, &name).surface_key;
    // The user selected the face of the patch.
    let is_patch = as_numbers(&surface) == recall(world, PATCH);
    assert!(is_patch, "{name:?} is on {surface:?}, expected the patch");
}

#[given("a patch with one hidden curve-on-surface and one curve-on-surface used by a trim")]
fn given_hidden_and_used_curve(world: &mut BddWorld) {
    add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
    let surface = json!({ "referenceKey": face_key(world, PATCH) });
    let line = json!({ "surface": surface, "points": [[1, 1, 0], [9, 1, 0]] });
    add_named_feature(world, "curveOnSurface", line, HIDDEN_CURVE);
    let round = json!({ "surface": surface, "points": INSIDE, "closed": true });
    add_named_feature(world, "curveOnSurface", round, CURVE);
    let trim = json!({ "targetFaceKey": face_key(world, PATCH),
        "toolRef": edge_key(world, CURVE, 0), "trimMode": "keepOutside" });
    add_named_feature(world, "trim", trim, "DrawnTrim");
    hide_curve(world, HIDDEN_CURVE);
    assert_hidden_and_used(world);
}

fn hide_curve(world: &BddWorld, name: &str) {
    let args = BodySetVisibleArgs {
        body_index: feature_body(world, name).index,
        visible: false,
    };
    let client = world.client().expect("wire client");
    let reply = client.body().set_visible(&args);
    reply.unwrap_or_else(|e| panic!("body.setVisible({args:?}): {e}"));
}

fn assert_hidden_and_used(world: &BddWorld) {
    let [hidden, used] = [HIDDEN_CURVE, CURVE].map(|name| state_of(world, name));
    let hidden = (hidden.visible, hidden.used_by_trim);
    assert_eq!(hidden, (false, false), "{HIDDEN_CURVE}: visible, used");
    let used = (used.visible, used.used_by_trim);
    assert_eq!(used, (true, true), "{CURVE}: visible, used");
}

#[then("the first curve is still hidden and the second is still part of the trim boundary")]
fn then_curves_keep_their_state(world: &mut BddWorld) {
    assert_hidden_and_used(world);
}
