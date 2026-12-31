// SPDX-License-Identifier: GPL-2.0-only
//! Blend curve constraint and freeform blend steps (#4304).

use crate::steps::advanced_surfacing::{
    assertions::assert_feature_healthy,
    audit::{
        blend_points::{BLEND, CURVE_A, CURVE_B, TARGET, add_attached_blend},
        notes::{recall, remember},
    },
    domain_checks::create_keypoint_line,
    edit_panel::{open as open_edit, set_choice, set_open_choice},
    eval::blackbox::ensure_cv_curve,
    geometry_probe::{
        Point3, distance, dot, edge_degree, edge_poles, edge_samples, edit_arguments, feature_id,
        minus,
    },
    nav_pick::view_pick::pick_place_with,
    shared::{add_named_feature, click_ui_widget, create_cv_curve, list_model_features, send_key},
    subd_mesh_ext::meshes::cross,
    tool_windows::{choose_in_tool, open_tool},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

/// Key of the note with the curve of a free point before a change of its options.
const FREE_CURVE: &str = "free-point-curve";
const SHAPE: &str = "blend-shape";
/// The notes with the shapes of two curves that share a point.
const SHAPES: [(&str, &str); 2] = [("shape-of-a", CURVE_A), ("shape-of-b", CURVE_B)];
/// The place in cm of the shared point.
pub(crate) const SHARED: Point3 = [10.0, 0.0, 0.0];
const INTERIOR: &str = "InteriorPointCurve";
/// Places in cm that the curve with interior points goes through.
const THROUGH: [Point3; 4] = [
    [0.0, 0.0, 0.0],
    [3.0, 2.0, 0.0],
    [6.0, 1.0, 0.0],
    [9.0, 3.0, 0.0],
];
const CONTINUITY: &str = "Continuity A";
const DIRECTION_TYPE: &str = "Constraint Direction Type";
const CURVATURE_TYPE: &str = "Constraint Curvature Type";
/// Largest distance in cm between two equal curves.
const SAME_CM: f64 = 1e-4;

/// Largest distance in cm from the first `count` poles to the line of the first two. The edge and
/// the lines of these scenarios are straight, thus G2 needs three poles in line, and G3 four.
fn out_of_line(world: &BddWorld, count: usize) -> f64 {
    let poles = edge_poles(world, BLEND, 0);
    let along = minus(poles[1], poles[0]);
    let size = dot(along, along).sqrt();
    let distances = poles[2..count].iter().map(|pole| {
        let away = cross(along, minus(*pole, poles[0]));
        dot(away, away).sqrt() / size
    });
    distances.fold(0.0, f64::max)
}

fn assert_in_line(world: &BddWorld, count: usize) {
    let gap = out_of_line(world, count);
    assert!(
        gap < SAME_CM,
        "expected {count} poles in line at the attachment, but one is {gap} cm away"
    );
}

fn keep_shape(world: &mut BddWorld, name: &str) {
    let shape = edge_samples(world, name, 0, 21).concat();
    remember(world, SHAPE, &shape);
}

/// Largest distance in cm along an axis between the kept shape and the curve `name` now.
fn change_of_shape(world: &BddWorld, name: &str) -> f64 {
    let now = edge_samples(world, name, 0, 21).concat();
    let before = recall(world, SHAPE);
    let changes = before.iter().zip(&now).map(|(a, b)| (a - b).abs());
    changes.fold(0.0, f64::max)
}

#[given("a blend curve attached to a surface edge at G1")]
#[given("a blend point with G1 continuity")]
fn given_blend_curve_attached_g1(world: &mut BddWorld) {
    add_attached_blend(world, ["g1", "g1"]);
}

#[when("I set the constraint continuity to G3")]
fn when_set_constraint_continuity_g3(world: &mut BddWorld) {
    set_choice(world, BLEND, CONTINUITY, "G3");
}

#[then("the curve's continuity evaluation at the attachment reports G3")]
fn then_curve_continuity_reports_g3(world: &mut BddWorld) {
    assert_in_line(world, 4);
    open_edit(world, BLEND);
    expect::field_value(world, CONTINUITY, "G3");
}

#[given("a degree 5 blend curve attached at both ends with G2")]
fn given_deg5_blend_curve_g2(world: &mut BddWorld) {
    add_attached_blend(world, ["g2", "g2"]);
    assert_eq!(edge_degree(world, BLEND, 0), 5, "degree with G2 ends");
}

#[when("I set both ends to G3")]
fn when_set_both_ends_g3(world: &mut BddWorld) {
    for end in [CONTINUITY, "Continuity B"] {
        set_choice(world, BLEND, end, "G3");
    }
}

#[then(regex = r"^the curve becomes degree (\d+)$")]
fn then_curve_becomes_degree(world: &mut BddWorld, expected: u64) {
    assert_eq!(edge_degree(world, BLEND, 0), expected, "degree of {BLEND}");
}

#[given("a blend point attached to a straight line")]
fn given_blend_point_on_straight_line(world: &mut BddWorld) {
    add_attached_blend(world, ["g1", "g1"]);
    keep_shape(world, BLEND);
}

/// The last point is on the line, thus its continuity changes.
#[when("I set it to G2")]
fn when_set_to_g2(world: &mut BddWorld) {
    open_edit(world, BLEND);
    set_open_choice(world, "Continuity B", "G2");
    click_ui_widget(world, "OK");
}

#[then("the request is refused and the point stays G1")]
fn then_refused_stays_g1(world: &mut BddWorld) {
    expect::text_shown(world, &["at most G1 at a straight curve"]);
    let change = change_of_shape(world, BLEND);
    assert!(change < SAME_CM, "the curve changed by {change} cm");
}

#[given("a blend curve with a G2 constraint")]
fn given_blend_curve_g2(world: &mut BddWorld) {
    add_attached_blend(world, ["g2", "g1"]);
    keep_shape(world, BLEND);
}

#[when("I switch the constraint to parametric curvature")]
fn when_switch_parametric_curvature(world: &mut BddWorld) {
    click_ui_widget(world, BLEND);
    choose_in_tool(world, CURVATURE_TYPE, "Curvature Type", "Parametric");
}

#[then("the curve shape near the point changes while G2 continuity is still reported")]
fn then_shape_changes_g2_kept(world: &mut BddWorld) {
    let change = change_of_shape(world, BLEND);
    assert!(change > SAME_CM, "expected a new shape, got {change} cm");
    assert_in_line(world, 3);
    open_edit(world, BLEND);
    expect::field_value(world, CONTINUITY, "G2");
}

#[when("I open the curvature type control")]
fn when_open_curvature_type_control(world: &mut BddWorld) {
    click_ui_widget(world, BLEND);
    open_tool(world, CURVATURE_TYPE);
}

#[then("it is greyed")]
fn then_control_is_greyed(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Curvature Type"], false);
}

const BENT_TARGET: [Point3; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 1.0, 0.0],
    [4.0, 1.0, 0.0],
    [6.0, 0.0, 0.0],
];

#[given("a blend point attached to an edge")]
#[given("a blend point attached G2 to a curve")]
fn given_blend_point_attached_g2(world: &mut BddWorld) {
    // A straight curve has no curvature for G2.
    create_cv_curve(world, TARGET, &BENT_TARGET);
    create_keypoint_line(world, CURVE_B, [12.0, 3.0, 0.0], [18.0, 6.0, 0.0]);
    let curve = |name| json!({ "featureId": feature_id(world, name) });
    let args = json!({
        "curveA": curve(TARGET), "curveB": curve(CURVE_B),
        "continuityA": "g2", "continuityB": "g1"
    });
    add_named_feature(world, "blendCurve", args, BLEND);
    keep_shape(world, BLEND);
}

/// The attached point is at the end of the line.
#[when(regex = r"^I detach (?:the constraint|it)$")]
fn when_detach_constraint(world: &mut BddWorld) {
    let at = edge_samples(world, BLEND, 0, 2)[0];
    pick_place_with(world, "Detach Constraint", at);
}

fn first_point_moved(world: &BddWorld) -> f64 {
    let now = edge_samples(world, BLEND, 0, 2)[0];
    let before = recall(world, SHAPE);
    distance(now, [before[0], before[1], before[2]])
}

#[then("moving the edge no longer moves the blend point")]
fn then_moving_edge_does_not_move_point(world: &mut BddWorld) {
    let moved = json!({ "points": BENT_TARGET.map(|[x, y, _]| [x, y + 5.0, 2.0]) });
    edit_arguments(world, TARGET, &moved);
    let gap = first_point_moved(world);
    assert!(gap < SAME_CM, "the blend point moved by {gap} cm");
}

/// A G0 end has no tangent of the line, thus the second pole can be out of line.
#[then("it is free G0 at the same position")]
fn then_free_g0_same_position(world: &mut BddWorld) {
    let gap = first_point_moved(world);
    assert!(gap < SAME_CM, "the blend point moved by {gap} cm");
    open_edit(world, BLEND);
    expect::field_value(world, CONTINUITY, "G0");
}

#[given("a blend curve with an interior blend point")]
fn given_blend_curve_interior_point(world: &mut BddWorld) {
    let args = json!({ "points": THROUGH, "degree": 3 });
    add_named_feature(world, "editPointCurve", args, INTERIOR);
}

/// Pick the interior point, and make its direction parallel to X.
fn direct_to_x(world: &mut BddWorld) {
    pick_place_with(world, DIRECTION_TYPE, THROUGH[1]);
    click_ui_widget(world, "Directed");
    send_key(world, "x");
}

#[when("I set the point's direction type to a fixed direction")]
#[when("I set Directed and press X")]
fn when_set_direction_fixed(world: &mut BddWorld) {
    direct_to_x(world);
}

#[then("the curve's tangent at the point keeps that direction when neighbouring points move")]
fn then_tangent_keeps_fixed_direction(world: &mut BddWorld) {
    assert_along_x(world);
    let mut moved = THROUGH;
    moved[2] = [6.0, -3.0, 0.0];
    edit_arguments(world, INTERIOR, &json!({ "points": moved }));
    assert_along_x(world);
}

/// The curve goes along X where it goes through the interior point.
fn assert_along_x(world: &BddWorld) {
    let places = edge_samples(world, INTERIOR, 0, 1001);
    let gap = |index: &usize| distance(places[*index], THROUGH[1]);
    let nearest = (1..places.len() - 1).min_by(|a, b| gap(a).total_cmp(&gap(b)));
    let nearest = nearest.expect("places inside the curve");
    let [x, y, z] = minus(places[nearest + 1], places[nearest - 1]);
    let slope = y.hypot(z) / x.abs();
    assert!(
        slope < 0.01,
        "expected a tangent along X, got a slope of {slope}"
    );
}

#[given("a free blend point")]
fn given_free_blend_point(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
    given_blend_curve_interior_point(world);
}

#[then("the tangent at that point is parallel to world X")]
fn then_tangent_parallel_world_x(world: &mut BddWorld) {
    assert_along_x(world);
}

#[when("I change the point's interpolation type")]
fn when_change_interp_type(world: &mut BddWorld) {
    keep_shape(world, INTERIOR);
    pick_place_with(world, "Blend Point Interpolation Type", THROUGH[1]);
    click_ui_widget(world, "Chord Length");
}

/// The curve keeps its points, and it goes through them in a different direction.
#[then("the curve's direction through the point follows the new interpolation rule")]
fn then_curve_follows_new_interp(world: &mut BddWorld) {
    let change = change_of_shape(world, INTERIOR);
    assert!(change > SAME_CM, "expected a new shape, got {change} cm");
    let places = edge_samples(world, INTERIOR, 0, 1001);
    for point in THROUGH {
        let gaps = places.iter().map(|place| distance(*place, point));
        let gap = gaps.fold(f64::MAX, f64::min);
        assert!(gap < 0.01, "{point:?} cm is {gap} cm away from the curve");
    }
}

#[when("I set interpolation to Geometry")]
fn when_set_interp_geometry(world: &mut BddWorld) {
    let points = edge_samples(world, "BaseCurve", 0, 5).concat();
    let text = serde_json::to_string(&points).expect("serialize the curve");
    world.sketch.kv.insert(FREE_CURVE.into(), text);
    click_ui_widget(world, "Geometry");
}

/// The refusal names the option, and the curve of the free point does not change.
#[then("the request is refused")]
fn then_request_refused(world: &mut BddWorld) {
    expect::red_text(world, "Geometry");
    let points = edge_samples(world, "BaseCurve", 0, 5).concat();
    let after = serde_json::to_string(&points).expect("serialize the curve");
    let before = world.sketch.kv.get(FREE_CURVE);
    assert_eq!(before, Some(&after), "curve of the free point");
}

#[given("two blend curves share a dependent blend point")]
#[given("two blend curves sharing a point where curve A is master")]
#[given("two blend curves that share one blend point")]
fn given_two_blend_curves_sharing_point(world: &mut BddWorld) {
    add_blends_with_shared_point(world);
    for (note, name) in SHAPES {
        let shape = edge_samples(world, name, 0, 21).concat();
        remember(world, note, &shape);
    }
}

/// The start of curve B follows the end of curve A, thus A is the master.
fn add_blends_with_shared_point(world: &mut BddWorld) {
    let own = json!({ "points": [[0.0, 0.0, 0.0], [5.0, 3.0, 0.0], SHARED], "degree": 3 });
    add_named_feature(world, "editPointCurve", own, CURVE_A);
    let snap = json!({
        "target": { "featureId": feature_id(world, CURVE_A) }, "at": "end", "continuity": "g0"
    });
    let follows = json!({
        "points": [[11.0, 1.0, 0.0], [14.0, 2.0, 0.0], [18.0, 0.0, 1.0]],
        "degree": 3,
        "startSnap": snap
    });
    add_named_feature(world, "editPointCurve", follows, CURVE_B);
}

/// Pick the shared point with the tool, and choose the curve whose point becomes the master.
#[when("I make the dependent point the master")]
#[when("I make curve B master at that point")]
fn when_make_b_master(world: &mut BddWorld) {
    pick_place_with(world, "Blend Pt Make Master", SHARED);
    expect::status(world, &["follows now"]);
}

/// A move of the start of curve B moves the end of curve A.
fn assert_curve_b_drives(world: &BddWorld) {
    let to = [10.0, 2.0, 1.0];
    let points = json!({ "points": [to, [14.0, 2.0, 0.0], [18.0, 0.0, 1.0]] });
    edit_arguments(world, CURVE_B, &points);
    let follows = edge_samples(world, CURVE_A, 0, 2)[1];
    let gap = distance(follows, to);
    assert!(
        gap < SAME_CM,
        "expected the point at {to:?} cm, got {follows:?}"
    );
}

#[then("editing that point now drives the other curve's point")]
fn then_editing_drives_other_curve(world: &mut BddWorld) {
    assert_curve_b_drives(world);
}

#[then("both curves are geometrically unchanged and B now drives the point")]
fn then_curves_unchanged_b_drives(world: &mut BddWorld) {
    for (note, name) in SHAPES {
        let now = edge_samples(world, name, 0, 21).concat();
        let before = recall(world, note);
        let changes = before.iter().zip(&now).map(|(a, b)| (a - b).abs());
        let change = changes.fold(0.0, f64::max);
        assert!(change < SAME_CM, "{name} changed by {change} cm");
    }
    assert_curve_b_drives(world);
}

const FREEFORM_BLEND_A: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 1.0, 0.0],
    [4.0, 1.0, 0.0],
    [6.0, 0.0, 0.0],
];
const FREEFORM_BLEND_B: [[f64; 3]; 4] = [
    [12.0, 0.0, 0.0],
    [14.0, 1.0, 0.0],
    [16.0, 1.0, 0.0],
    [18.0, 0.0, 0.0],
];

#[given("two separated curves are present")]
fn given_two_separated_curves(world: &mut BddWorld) {
    create_cv_curve(world, "BlendSrcA", &FREEFORM_BLEND_A);
    create_cv_curve(world, "BlendSrcB", &FREEFORM_BLEND_B);
}

#[when("I blend from the end of the first to the end of the second with G2 at both ends")]
fn when_blend_separated_curves_g2(world: &mut BddWorld) {
    let features = list_model_features(world);
    let id_a = features
        .iter()
        .find(|f| f.name == "BlendSrcA")
        .expect("BlendSrcA in model.tree")
        .id;
    let id_b = features
        .iter()
        .find(|f| f.name == "BlendSrcB")
        .expect("BlendSrcB in model.tree")
        .id;
    add_named_feature(
        world,
        "blendCurve",
        json!({
            "curveA": { "featureId": id_a },
            "curveB": { "featureId": id_b },
            "continuityA": "g2",
            "continuityB": "g2",
            "scaleA": "1.0",
            "scaleB": "1.0"
        }),
        "FreeformBlendCrv1",
    );
}

#[then("a blend curve connects both ends with curvature continuity")]
fn then_blend_connects_g2(world: &mut BddWorld) {
    assert_feature_healthy(world, "BlendSrcA");
    assert_feature_healthy(world, "BlendSrcB");
    assert_feature_healthy(world, "FreeformBlendCrv1");
}

#[given("side 1 is a free 3D curve")]
fn given_side1_free_3d_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[then("Surface Flow is unavailable for side 1")]
fn then_surface_flow_unavailable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Surface Flow"], false);
}
