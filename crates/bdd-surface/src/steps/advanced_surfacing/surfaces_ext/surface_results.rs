// SPDX-License-Identifier: GPL-2.0-only
//! Steps for surfaces that must follow their driving curves and for flanges with a side or a
//! draft angle. Each check compares evaluated geometry with the step text (#4405).

use crate::{
    steps::advanced_surfacing::{
        assertions::live_bodies,
        domain_checks::{create_keypoint_line, live_feature_detail},
        geometry_probe::{
            Point3, SAME_POINT_CM, distance, dot, edge_key, edge_samples, edit_arguments,
            edit_first_scalar, face_key, feature_body, feature_id, gaps, largest, minus,
            nearest_on_surface, surface_at,
        },
        shared::{add_named_feature, create_cv_curve, exec_cmd, list_model_features},
        surfaces_ext::surface_edit::change_directions,
        tool_picks::made,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::FeatureRefArgs;
use serde_json::{Value, json};

/// The curves that `create_surface_from_boundaries` makes.
pub(crate) const SIDE_CURVES: [&str; 4] = ["SideC0", "SideC1", "SideD0", "SideD1"];
const FOLLOWING_SURFACE: &str = "FollowingSurface";
const PROCEDURAL_SURFACE: &str = "ProceduralSrf1";
const SCULPT_FEATURE: &str = "CV Sculpt1";
const MIDDLE_CURVE: &str = "MiddleCurve";
const GROWTH_SURFACE: &str = "GrowthSurface";
const DRAFT_FLANGE: &str = "DraftFlange";

/// Largest distance, in cm, between a flange and its definition (0.01 mm).
const FLANGE_CM: f64 = 1e-3;

/// Make a 100 x 100 mm surface from four boundary curves. Its first side is a cubic whose
/// second CV can move while the corners stay closed, and its last side is a line whose end can
/// move to open a corner.
///
/// # Example
/// `create_surface_from_boundaries(world, "Panel");`
pub(crate) fn create_surface_from_boundaries(world: &mut BddWorld, surface: &str) {
    let steps = [0.0, 3.0, 7.0, 10.0];
    create_cv_curve(world, SIDE_CURVES[0], &steps.map(|x| [x, 0.0, 0.0]));
    create_cv_curve(world, SIDE_CURVES[1], &steps.map(|x| [x, 10.0, 0.0]));
    create_cv_curve(world, SIDE_CURVES[2], &steps.map(|y| [0.0, y, 0.0]));
    create_keypoint_line(world, SIDE_CURVES[3], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0]);
    add_square_on_sides(world, surface);
}

fn add_square_on_sides(world: &mut BddWorld, surface: &str) {
    let side = |index: usize| json!({"featureId": feature_id(world, SIDE_CURVES[index])});
    let args = json!({"c0": side(0), "c1": side(1), "d0": side(2), "d1": side(3)});
    add_named_feature(world, "square", args, surface);
}

#[given("a surface feature was created from boundary curves")]
fn given_surface_from_boundary_curves(world: &mut BddWorld) {
    create_surface_from_boundaries(world, FOLLOWING_SURFACE);
}

#[when("I modify a boundary curve or its driving sketch dimension")]
#[when("I modify an upstream driving curve")]
fn when_modify_boundary_curve(world: &mut BddWorld) {
    lift_first_side(world);
}

/// Move the second CV of the first side curve 10 mm up.
///
/// # Example
/// `lift_first_side(world);`
pub(crate) fn lift_first_side(world: &BddWorld) {
    edit_first_scalar(world, SIDE_CURVES[0], "10 mm");
}

#[then("the surface feature rebuilds in dependency order to follow the modified boundary")]
fn then_surface_follows_boundary(world: &mut BddWorld) {
    assert_follows_boundary(world, FOLLOWING_SURFACE);
}

/// The first side has its new height, and all sides lie on the surface of the feature `surface`.
///
/// # Example
/// `assert_follows_boundary(world, "Panel");`
pub(crate) fn assert_follows_boundary(world: &BddWorld, surface: &str) {
    let moved = edge_samples(world, SIDE_CURVES[0], 0, 11);
    let height = moved.iter().map(|p| p[2]).fold(0.0, f64::max);
    assert!(height > 0.1, "expected a modified boundary, got {moved:?}");
    for side in SIDE_CURVES {
        let boundary = edge_samples(world, side, 0, 11);
        let (gap, _) = nearest_on_surface(world, surface, &boundary);
        assert!(gap <= SAME_POINT_CM, "{side}: {gap} cm from the surface");
    }
}

#[then(
    "if the boundaries no longer meet the build criteria the surface feature is marked as failed to build rather than deleted"
)]
fn then_open_boundary_marks_failure(world: &mut BddWorld) {
    let lifted = json!({"points": [[10.0, 0.0, 0.0], [10.0, 10.0, 4.0]]});
    edit_arguments(world, SIDE_CURVES[3], &lifted);
    let detail = live_feature_detail(world, FOLLOWING_SURFACE);
    assert!(
        !detail.feature_info.health.is_empty(),
        "expected a failure reason on the surface with an open corner, got {detail:?}"
    );
}

#[then("the surface rebuilds")]
fn then_surface_rebuilds(world: &mut BddWorld) {
    // A change of the directions replaces the surface in its body.
    let surface = panel_name(world);
    assert_follows_boundary(world, &surface);
}

/// The point at (u, v) of the boundary surface is at `place([u, v])` of the changed surface. The
/// boundary surface is made again from the same curves, because the change replaces it.
fn assert_directions(world: &mut BddWorld, place: fn([f64; 2]) -> [f64; 2]) {
    let changed = made(world);
    add_square_on_sides(world, "FirstDirections");
    for uv in [[0.25, 0.5], [0.1, 0.3], [0.9, 0.4]] {
        let (expected, _) = surface_at(world, "FirstDirections", uv);
        let (found, _) = surface_at(world, &changed, place(uv));
        assert!(
            distance(expected, found) <= SAME_POINT_CM,
            "{uv:?} is at {expected:?} cm, and {changed} has {found:?} cm there"
        );
    }
}

/// The surface of the curves has the opposite U direction in the result.
///
/// # Example
/// `assert_u_still_reversed(world);`
pub(crate) fn assert_u_still_reversed(world: &mut BddWorld) {
    assert_directions(world, |[u, v]| [1.0 - u, v]);
}

/// U and V of the surface of the curves are V and U of the result.
///
/// # Example
/// `assert_uv_still_exchanged(world);`
pub(crate) fn assert_uv_still_exchanged(world: &mut BddWorld) {
    assert_directions(world, |[u, v]| [v, u]);
}

/// A place on the surface of `create_surface_from_boundaries`.
const ON_SURFACE: Point3 = [5.0, 5.0, 0.0];

#[given("the U direction of its result surface was reversed")]
fn given_u_direction_reversed(world: &mut BddWorld) {
    change_directions(world, ON_SURFACE, "Reverse U");
}

#[given("a committed Class-A surface feature whose result surface had U and V exchanged")]
fn given_surface_with_exchanged_uv(world: &mut BddWorld) {
    create_surface_from_boundaries(world, PROCEDURAL_SURFACE);
    change_directions(world, ON_SURFACE, "Swap UV");
}

#[given("a committed Class-A surface feature driven by upstream curves")]
#[given("a procedural surface feature driven by upstream curves")]
fn given_procedural_surface(world: &mut BddWorld) {
    create_surface_from_boundaries(world, PROCEDURAL_SURFACE);
}

#[then("the procedural surface rebuilds and CV Sculpt reapplies the 1.5 mm local normal offset")]
fn then_sculpt_follows_rebuilt_surface(world: &mut BddWorld) {
    // The same curves without the sculpt give the surface that the offset starts from.
    add_square_on_sides(world, "UnsculptedSurface");
    let uv = [1.0 / 3.0, 1.0 / 3.0];
    let (base, normal) = surface_at(world, "UnsculptedSurface", uv);
    let (sculpted, _) = surface_at(world, SCULPT_FEATURE, uv);
    assert!(base[2] > 0.1, "expected a rebuilt surface, got {base:?}");
    // CV (1, 1) of a bicubic patch has the weight (4/9)^2 at u = v = 1/3.
    let offset = minus(sculpted, base);
    let expected = normal.map(|n| n * 0.15 * (4.0_f64 / 9.0).powi(2));
    assert!(
        distance(offset, expected) <= SAME_POINT_CM,
        "expected the offset {expected:?} cm along the local normal, got {offset:?}"
    );
}

/// Make (or make again) the surface that grows 20 mm from the middle curve.
fn grow_from_middle_curve(world: &mut BddWorld, flip: bool) {
    let args = json!({
        "sketchIndex": 0, "profileIndex": 0, "edgeRefs": [edge_key(world, MIDDLE_CURVE, 0)],
        "type": "sweep", "direction": [0.0, 1.0, 0.0], "distance": "20 mm", "flip": flip
    });
    replace_feature(world, "ruledSurface", args, GROWTH_SURFACE);
}

/// Delete the feature `name`, when the model has it.
///
/// # Example
/// `delete_feature_named(world, "EditedSrf");`
pub(crate) fn delete_feature_named(world: &mut BddWorld, name: &str) {
    let features = list_model_features(world);
    if let Some(old) = features.iter().find(|f| f.name == name) {
        let client = world.client().expect("wire client");
        let target = FeatureRefArgs { id: old.id };
        client
            .features()
            .delete(&target)
            .unwrap_or_else(|e| panic!("features.delete({name:?}): {e}"));
    }
}

fn replace_feature(world: &mut BddWorld, kind: &str, args: Value, name: &str) {
    delete_feature_named(world, name);
    add_named_feature(world, kind, args, name);
}

/// Smallest and largest Y of the edges of the surface that grows from the middle curve.
fn growth_range(world: &BddWorld) -> [f64; 2] {
    let edges = feature_body(world, GROWTH_SURFACE).edges;
    let edges = 0..usize::try_from(edges).expect("edge count");
    let points = edges.flat_map(|index| edge_samples(world, GROWTH_SURFACE, index, 5));
    points.fold([f64::MAX, f64::MIN], |[low, high], p| {
        [low.min(p[1]), high.max(p[1])]
    })
}

fn assert_growth_range(world: &BddWorld, expected: [f64; 2]) {
    let [low, high] = growth_range(world);
    let error = (low - expected[0]).abs().max((high - expected[1]).abs());
    assert!(
        error <= FLANGE_CM,
        "expected growth over y {expected:?} cm, got {low}..{high}"
    );
}

#[given("a curve-on-surface across the middle of a flat surface is picked")]
fn given_middle_curve_picked(world: &mut BddWorld) {
    let rows = [0.0, 5.0, 10.0].map(|y| [[0.0, y, 0.0], [5.0, y, 0.0], [10.0, y, 0.0]]);
    add_named_feature(
        world,
        "networkSurface",
        json!({"uCurves": rows}),
        "MiddleFlat",
    );
    let above = [0.0, 3.0, 7.0, 10.0].map(|x| [x, 5.0, 3.0]);
    create_cv_curve(world, "MiddleSource", &above);
    let args = json!({
        "curve": {"featureId": feature_id(world, "MiddleSource")},
        "operation": "project", "surface": face_key(world, "MiddleFlat")
    });
    add_named_feature(world, "editCurve", args, MIDDLE_CURVE);
    grow_from_middle_curve(world, false);
    assert_growth_range(world, [5.0, 7.0]);
}

#[when("I click the flip arrow")]
fn when_click_flip_arrow(world: &mut BddWorld) {
    grow_from_middle_curve(world, true);
}

#[then("the new surface grows on the other side of the curve")]
fn then_grows_other_side(world: &mut BddWorld) {
    assert_growth_range(world, [3.0, 5.0]);
}

/// Make (or make again) a 15 mm flange along -Z on `edges`. A negative angle of the application
/// tilts the flange away from the inner side of its edges.
fn draft_flange(world: &mut BddWorld, name: &str, edges: &[String], degrees: f64) {
    let args = json!({
        "sketchIndex": 0, "profileIndex": 0, "edgeRefs": edges, "type": "sweep",
        "direction": [0.0, 0.0, -1.0], "distance": "15 mm", "draftAngle": format!("{degrees} deg")
    });
    replace_feature(world, "ruledSurface", args, name);
}

#[given("Multi-Surface Draft is active with Type Draft, vector -Z, Angle 3 degrees, Length 15 mm")]
fn given_multi_surface_draft_active(world: &mut BddWorld) {
    exec_cmd(world, "Surface.RuledSurface");
}

/// Name of the feature that owns the first surface body: the panel of the fixture.
fn panel_name(world: &BddWorld) -> String {
    let bodies = live_bodies(world);
    let panel = bodies.iter().find(|b| b.faces > 0);
    panel
        .unwrap_or_else(|| panic!("expected the panel body, got {bodies:?}"))
        .feature_name
        .clone()
}

/// An edge on the outline of the panel, and the horizontal direction away from the panel.
struct OuterEdge {
    index: usize,
    outward: Point3,
}

/// The edges of `panel` whose points all lie on one side of its range in X or Y.
fn outer_edges(world: &BddWorld, panel: &str) -> Vec<OuterEdge> {
    let edges = feature_body(world, panel).edge_keys.unwrap_or_default();
    let samples: Vec<_> = (0..edges.len())
        .map(|index| edge_samples(world, panel, index, 9))
        .collect();
    let sides = [
        [-1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    let mut found = Vec::new();
    for outward in sides {
        let reach = |p: &Point3| dot(*p, outward);
        let limit = samples.iter().flatten().map(reach).fold(f64::MIN, f64::max);
        let on_side = |edge: &Vec<Point3>| edge.iter().all(|p| limit - reach(p) <= SAME_POINT_CM);
        let on_limit = samples.iter().enumerate().filter(|(_, edge)| on_side(edge));
        found.extend(on_limit.map(|(index, _)| OuterEdge { index, outward }));
    }
    found
}

#[when("I select the panel outer boundary")]
fn when_select_panel_outer_boundary(world: &mut BddWorld) {
    let panel = panel_name(world);
    let edges = outer_edges(world, &panel);
    assert_eq!(edges.len(), 4, "expected the four sides of {panel:?}");
    let keys: Vec<_> = edges
        .iter()
        .map(|edge| edge_key(world, &panel, edge.index))
        .collect();
    draft_flange(world, DRAFT_FLANGE, &keys, -3.0);
}

/// Where the far edge of a 15 mm flange along -Z is when it tilts `degrees` to `outward`.
fn far_edge(near: &[Point3], outward: Point3, degrees: f64) -> Vec<Point3> {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let step = [outward[0] * sin, outward[1] * sin, -cos].map(|v| v * 1.5);
    let far = near.iter().map(|p| minus(*p, step.map(|v| -v)));
    far.collect()
}

/// One edge of the flange `name` goes through all points of `expected`.
fn assert_flange_has_edge(world: &BddWorld, name: &str, expected: &[Point3]) {
    let edges = feature_body(world, name).edge_keys.unwrap_or_default();
    let mut reversed = expected.to_vec();
    reversed.reverse();
    let miss = |index: usize| {
        let live = edge_samples(world, name, index, expected.len());
        largest(&gaps(&live, expected)).min(largest(&gaps(&live, &reversed)))
    };
    let best = (0..edges.len()).map(miss).fold(f64::MAX, f64::min);
    assert!(
        best <= FLANGE_CM,
        "{name}: expected an edge through {expected:?} cm, nearest is {best} cm away"
    );
}

#[then("a flange 15 mm long is extruded along -Z tilted outward by 3 degrees")]
fn then_drafted_flange_15mm(world: &mut BddWorld) {
    let panel = panel_name(world);
    for edge in outer_edges(world, &panel) {
        let near = edge_samples(world, &panel, edge.index, 9);
        assert_flange_has_edge(world, DRAFT_FLANGE, &near);
        let far = far_edge(&near, edge.outward, 3.0);
        assert_flange_has_edge(world, DRAFT_FLANGE, &far);
    }
}

#[given("two picked curves")]
fn given_two_picked_curves(world: &mut BddWorld) {
    for (name, y) in [("DraftC1", 0.0), ("DraftC2", 5.0)] {
        create_keypoint_line(world, name, [0.0, y, 0.0], [10.0, y, 0.0]);
        draft_picked_curve(world, name, 3.0);
    }
}

fn draft_picked_curve(world: &mut BddWorld, curve: &str, degrees: f64) {
    let key = edge_key(world, curve, 0);
    draft_flange(world, &format!("{curve}Flange"), &[key], degrees);
}

#[when("I shift-click one manipulator and set 10 degrees")]
fn when_set_one_draft_to_10_degrees(world: &mut BddWorld) {
    draft_picked_curve(world, "DraftC1", 10.0);
}

#[then("only that curve's draft uses 10 degrees")]
fn then_only_one_draft_uses_10_degrees(world: &mut BddWorld) {
    for (curve, degrees) in [("DraftC1", 10.0), ("DraftC2", 3.0)] {
        let near = edge_samples(world, curve, 0, 9);
        let far = far_edge(&near, [0.0, 1.0, 0.0], degrees);
        assert_flange_has_edge(world, &format!("{curve}Flange"), &far);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_far_edge_keeps_its_length_and_tilts_outward() {
        let far = far_edge(&[[1.0, 2.0, 3.0]], [0.0, 1.0, 0.0], 30.0);
        assert!(distance(far[0], [1.0, 2.75, 3.0 - 1.5 * 0.75_f64.sqrt()]) < 1e-12);
        assert!((distance(far[0], [1.0, 2.0, 3.0]) - 1.5).abs() < 1e-12);
    }
}
