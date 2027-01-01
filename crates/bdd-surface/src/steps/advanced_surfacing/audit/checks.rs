// SPDX-License-Identifier: GPL-2.0-only
//! Live wire/UI verification helpers for saved-document audit `Then` steps (#4405).

use super::super::{
    assertions::{assert_bodies_finite, assert_feature_healthy, live_bodies},
    domain_checks::{assert_feature_scalar_cm, live_feature_detail},
    edit_panel,
    geometry_probe::{
        Point3, SAME_POINT_CM, distance, edge_poles, edge_samples, eval_edge, feature_body, minus,
        points, surface_at,
    },
    ops::fillet_checks::{MADE_SETS, assert_circular_sections},
    shared::send_key,
};
use super::{
    curve_checks::quadrant,
    notes::{recall, remember},
};
use crate::{steps::expect, world::BddWorld};
use oblikovati_api::wire::EDGE_EVAL_CURVATURE;

/// Verify a curve feature is healthy and `degree` is the chosen Curve Degree of its edit panel.
pub(super) fn assert_curve_edit_degree(world: &mut BddWorld, name: &str, degree: &str) {
    assert_feature_healthy(world, name);
    edit_panel::open(world, name);
    expect::radio_chosen(world, degree);
    edit_panel::close_with(world, "Cancel");
}

/// Verify a rebuilt curve feature is healthy and its Edit Feature panel shows `degree` & `spans`.
pub(super) fn assert_curve_edit_degree_and_spans(
    world: &mut BddWorld,
    name: &str,
    degree: &str,
    spans: &str,
) {
    assert_feature_healthy(world, name);
    edit_panel::open(world, name);
    expect::field_value(world, "Degree", degree);
    let nodes = world.query_widgets().expect("query widgets");
    if let Some(spans_node) = nodes.into_iter().find(|n| n.name == "Spans") {
        let _ = world.scroll_into_view(spans_node);
    }
    expect::field_value(world, "Spans", spans);
    edit_panel::close_with(world, "Cancel");
}

/// Verify a curve feature is healthy and its edit panel has `degree` and `param` as the chosen options.
pub(super) fn assert_curve_edit_degree_and_param(
    world: &mut BddWorld,
    name: &str,
    degree: &str,
    param: &str,
) {
    assert_feature_healthy(world, name);
    edit_panel::open(world, name);
    expect::radio_chosen(world, degree);
    expect::radio_chosen(world, param);
    edit_panel::close_with(world, "Cancel");
}

/// Verify a curve feature is healthy and `param` is the chosen Knot Spacing of its edit panel. The panel
/// shows each of the options, thus the text alone proves nothing.
pub(super) fn assert_curve_edit_param(world: &mut BddWorld, name: &str, param: &str) {
    assert_feature_healthy(world, name);
    edit_panel::open(world, name);
    expect::radio_chosen(world, param);
    edit_panel::close_with(world, "Cancel");
}

/// Verify `ShellStitch21` created a single stitched shell body with 2 faces and >= 7 edges.
pub(super) fn assert_two_face_stitched_shell(world: &BddWorld, feature_name: &str) {
    assert_feature_healthy(world, feature_name);
    let bodies = live_bodies(world);
    let shell = bodies
        .iter()
        .find(|b| b.faces == 2 && b.edges >= 7)
        .unwrap_or_else(|| {
            panic!("expected a 2-face stitched shell body (>= 7 edges), got {bodies:?}")
        });
    assert!(
        !shell.solid,
        "expected open 2-face stitched shell, got solid body {shell:?}"
    );
    assert_bodies_finite(world, 1);
}

/// The Model Browser has a row for the body of `name`, and the feature has no sizes and no inputs.
///
/// # Example
/// `assert_listed_without_history(world, "Sphere1");`
pub(super) fn assert_listed_without_history(world: &BddWorld, name: &str) {
    expect::browser_rows(world, &[name], true);
    assert!(
        feature_body(world, name).faces > 0,
        "{name:?} has no surface"
    );
    let detail = live_feature_detail(world, name);
    let sizes = detail.scalars.unwrap_or_default();
    let has_size = |label: &str| sizes.iter().any(|size| size.label == label);
    assert!(
        !["Radius", "Sweep"].iter().any(|label| has_size(label)),
        "{name:?} keeps the sizes that made it: {sizes:?}"
    );
    assert_eq!(
        detail.feature_info.kind, "non-parametric-base",
        "kind of {name:?}"
    );
}

/// Edit Feature is not available in the context menu of the sphere, and a double click on its row
/// opens no panel.
///
/// # Example
/// `assert_primitive_not_editable(world);`
pub(super) fn assert_primitive_not_editable(world: &mut BddWorld) {
    world
        .right_click_widget("Sphere1")
        .unwrap_or_else(|e| panic!("right-click Sphere1 in Model Browser: {e}"));
    expect::menu_open(world, true);
    expect::widget_enabled(world, &["Edit Feature"], false);
    send_key(world, "Escape");
    world
        .double_click_widget("Sphere1")
        .unwrap_or_else(|e| panic!("double-click Sphere1 in Model Browser: {e}"));
    expect::dialog_open(world, false);
}

/// Keep the quadrant in which the curve fillet was made.
///
/// # Example
/// `remember_quadrant(world);`
pub(super) fn remember_quadrant(world: &mut BddWorld) {
    let signs =
        quadrant(world, "CurveFilletQuad").map(|positive| if positive { 1.0 } else { -1.0 });
    remember(world, "quadrant", &signs);
}

/// The curve fillet has its new radius and is in the quadrant in which it was made.
///
/// # Example
/// `assert_same_quadrant(world);`
pub(super) fn assert_same_quadrant(world: &BddWorld) {
    assert_feature_scalar_cm(world, "CurveFilletQuad", "Radius", 0.8);
    let before = recall(world, "quadrant");
    let after = quadrant(world, "CurveFilletQuad");
    let same = before
        .iter()
        .zip(after)
        .all(|(sign, positive)| (*sign > 0.0) == positive);
    assert!(same, "expected the quadrant {before:?}, got {after:?}");
}

/// The round is one circular surface of 1 mm between the two sets, without a corner surface.
///
/// # Example
/// `assert_edge_fillet(world);`
pub(super) fn assert_edge_fillet(world: &BddWorld) {
    assert_circular_sections(world, "RoundFillet1", MADE_SETS, 0.1);
    let round = feature_body(world, "RoundFillet1");
    assert_eq!(
        round.faces, 3,
        "expected two trimmed sets and one fillet surface: {round:?}"
    );
}

/// The unit tangent and the curvature (1/cm) of the edge of `name` at its start or its end.
///
/// # Example
/// `let (tangent, curvature) = bend_at(world, "Blend1", true);`
pub(crate) fn bend_at(world: &BddWorld, name: &str, at_end: bool) -> (Point3, f64) {
    let range = eval_edge(world, name, 0, EDGE_EVAL_CURVATURE, vec![]).param_range;
    let at = range[usize::from(at_end)];
    let bend = eval_edge(world, name, 0, EDGE_EVAL_CURVATURE, vec![at]);
    let tangent = points(bend.tangents)[0];
    let size = distance(tangent, [0.0; 3]);
    let curvature = bend.curvatures.unwrap_or_default()[0];
    (tangent.map(|part| part / size), curvature)
}

/// Two times the area of the triangle of three CVs in the XY plane. Its sign is the side to which
/// the curve bends.
fn turn(cvs: &[Point3]) -> f64 {
    let [a, b] = [minus(cvs[1], cvs[0]), minus(cvs[2], cvs[1])];
    a[0] * b[1] - a[1] * b[0]
}

/// The blend curve starts at the end of the bent reference curve, with its direction and
/// curvature, and ends at the free point that it was made with.
///
/// # Example
/// `assert_snapped_blend_start(world);`
pub(super) fn assert_snapped_blend_start(world: &BddWorld) {
    let name = "BlendDeg7Uniform22";
    let ends = edge_samples(world, name, 0, 2);
    let joined = edge_samples(world, "BlendRefCurve22", 0, 2)[1];
    assert!(
        distance(ends[0], joined) <= SAME_POINT_CM,
        "{name}: {ends:?}, not {joined:?}"
    );
    assert!(
        distance(ends[1], [13.0, 2.5, 0.0]) <= SAME_POINT_CM,
        "{name}: {ends:?}"
    );
    let wanted = bend_at(world, "BlendRefCurve22", true);
    let found = bend_at(world, name, false);
    assert!(
        distance(found.0, wanted.0) <= 1e-3 && (found.1 - wanted.1).abs() <= 1e-3,
        "{name}: expected the tangent and the curvature {wanted:?}, got {found:?}"
    );
    let cvs = edge_poles(world, "BlendRefCurve22", 0);
    let sides = [
        turn(&cvs[cvs.len() - 3..]),
        turn(&edge_poles(world, name, 0)),
    ];
    assert!(
        sides[0] * sides[1] > 0.0,
        "{name} bends to the other side: {sides:?}"
    );
}

/// The alignment to position moved only the CV row of the edge of P2, onto the edge of P1.
///
/// P2 was flat from x = 10.5 cm to x = 20.5 cm, with three CVs in each direction. The edges give
/// the outer CVs, and the point in the middle shows that the CV in the middle did not move.
///
/// # Example
/// `assert_only_edge_row_moved(world);`
pub(super) fn assert_only_edge_row_moved(world: &BddWorld) {
    let body = feature_body(world, "AlignP2ToP1");
    assert_eq!((body.faces, body.edges), (1, 4), "{body:?}");
    let outer = (0..4).flat_map(|index| edge_poles(world, "AlignP2ToP1", index));
    let outer: Vec<Point3> = outer.collect();
    let is_at = |a: Point3, b: Point3| distance(a, b) <= SAME_POINT_CM;
    let sides = [0.0, 10.0].map(|y| [10.0, 15.5, 20.5].map(|x| [x, y, 0.0]));
    let ends = [[10.0, 5.0, 0.0], [20.5, 5.0, 0.0]];
    let wanted = [sides.concat(), ends.to_vec()].concat();
    assert!(
        outer.iter().all(|cv| wanted.iter().any(|w| is_at(*w, *cv)))
            && wanted.iter().all(|w| outer.iter().any(|cv| is_at(*w, *cv))),
        "expected the outer CVs {wanted:?}, got {outer:?}"
    );
    let (middle, _) = surface_at(world, "AlignP2ToP1", [0.5, 0.5]);
    assert!(
        is_at(middle, [15.375, 5.0, 0.0]),
        "the middle is at {middle:?}"
    );
}
