// SPDX-License-Identifier: GPL-2.0-only
//! Each boundary of a patch keeps its own continuity (#4405).
use super::*;
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, ON, chosen, fixture},
    },
    surfacing::primary_surfaces::NurbsSurfacePatch,
    vec3,
};

/// A free curve through these points, as the selection of its edge.
fn free_curve(part: &mut Fixture, points: [[f64; 3]; 2]) -> String {
    part.add("cvCurve", json!({ "degree": 1, "points": points }));
    edge_near(part, points[0], points[1])
}

fn edge_near(part: &mut Fixture, from: [f64; 3], to: [f64; 3]) -> String {
    part.edge(vec3::lerp(from, to, 0.5))
}

/// Boundaries of a sloping square. The first one is on the XZ plane, and the last one is the edge of
/// a flat surface.
fn sides(part: &mut Fixture) -> Vec<String> {
    let [a, b, c, d] = [
        [0.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [4.0, 4.0, 2.0],
        [0.0, 4.0, 2.0],
    ];
    let strip = [[d, c], [[0.0, 8.0, 2.0], [4.0, 8.0, 2.0]]];
    part.add("networkSurface", json!({ "uCurves": strip }));
    let at_surface = edge_near(part, d, c);
    let [first, right, left] = [[a, b], [b, c], [d, a]].map(|line| free_curve(part, line));
    vec![first, right, at_surface, left]
}

fn last_patch(part: &mut Fixture) -> NurbsSurfacePatch {
    let last = part.doc.features().features().last().unwrap();
    let PartFeatureDefinition::Surfacing(surface) = last.definition() else {
        panic!("expected a surface");
    };
    let snapshot = part.doc.to_eval_snapshot();
    let resolved = surface.resolve_full_with_snapshot(&snapshot, Some(last.id()));
    resolved.unwrap().build_patch().unwrap()
}

fn slope_at_plane(patch: &NurbsSurfacePatch) -> f64 {
    let near = patch.closest_point_uv([2.0, 0.0, 0.0]).0;
    let normal = patch.normal(near[0], near[1]).unwrap();
    vec3::dot(normal, [0.0, 1.0, 0.0]).abs()
}

#[test]
fn an_implied_tangent_makes_the_patch_square_to_the_symmetry_plane() {
    let mut part = fixture();
    let picked = PanelValue::Selection(sides(&mut part));
    let mut values = vec![
        (EDGES, picked),
        (PER_EDGE, ON),
        (AT_SURFACE[2], chosen("G1 Tangent")),
    ];
    part.panel(Kind::BoundaryPatch, &values);
    let free = slope_at_plane(&last_patch(&mut part));
    for order in ["Implied Tangent", "Implied Curvature"] {
        values.push((AT_CURVE[0], chosen(order)));
        part.panel(Kind::BoundaryPatch, &values);
        let implied = slope_at_plane(&last_patch(&mut part));
        assert!(free > 0.2 && implied < 1e-9, "{free} {implied}");
        assert_eq!(part.shown(AT_CURVE[0]), chosen(order));
        assert_eq!(part.shown(AT_SURFACE[2]), chosen("G1 Tangent"));
    }
}

#[test]
fn an_implied_tangent_follows_its_curve() {
    let mut part = fixture();
    let picked = PanelValue::Selection(sides(&mut part));
    let implied = (AT_CURVE[0], chosen("Implied Tangent"));
    part.panel(
        Kind::BoundaryPatch,
        &[(EDGES, picked), (PER_EDGE, ON), implied],
    );
    let first = part.doc.features().features()[1].id();
    let bent =
        json!({ "degree": 2, "points": [[0.0, 0.0, 0.0], [2.0, 0.0, 1.0], [4.0, 0.0, 0.0]] });
    let (_, bent) = crate::features::wire_surfacing_curves::wire_add_cv_curve(
        &mut part.doc,
        &mut part.eval,
        &bent,
    )
    .unwrap();
    part.doc.replace_feature(first, bent).unwrap();
    let patch = last_patch(&mut part);
    let ([u, v], at, _) = patch.closest_point_uv([2.0, 0.0, 0.5]);
    assert!(vec3::dist(at, [2.0, 0.0, 0.5]) < 1e-6, "{at:?}");
    assert!(patch.normal(u, v).unwrap()[1].abs() < 1e-9);
}

#[test]
fn a_free_boundary_beside_the_symmetry_plane_has_no_implied_tangent() {
    let mut part = fixture();
    let picked = PanelValue::Selection(sides(&mut part));
    let values = [
        (EDGES, picked),
        (PER_EDGE, ON),
        (AT_CURVE[1], chosen("Implied Tangent")),
    ];
    let reason = "40.000 mm from the symmetry plane";
    part.assert_panel_refused(Kind::BoundaryPatch, &values, reason);
}

/// A client of the contract can send "g1" for a free curve, and the patch keeps the position there.
#[test]
fn only_an_implied_continuity_is_refused_at_the_edge_of_a_surface() {
    let mut part = fixture();
    let keys = sides(&mut part);
    let mut add = |orders: [&str; 4]| {
        let args = json!({ "sketchIndex": 0, "profileIndex": 0, "edgeLoopRefs": keys,
            "boundaryContinuities": orders, "condition": "" });
        part.try_add(KIND_BOUNDARY_PATCH, args)
    };
    let error = add(["g0", "g0", "impliedTangent", "g0"]).unwrap_err();
    assert!(error.contains("at the edge of a surface"), "{error}");
    add(["g1", "g0", "g0", "g0"]).unwrap();
}

#[test]
fn the_panel_shows_the_choices_for_the_type_of_each_boundary() {
    let picks = ["edge:a", "sketch:1/entity/5", "edge:b"].map(str::to_owned);
    let values = panel_map([
        (EDGES, PanelValue::Selection(picks.to_vec())),
        (PER_EDGE, ON),
        (FREE, PanelValue::Text("edge:b".into())),
    ]);
    let shown = |ids: [&str; 8]| ids.map(|id| is_shown(id, &values));
    let only = |all: [usize; 2]| [0, 1, 2, 3, 4, 5, 6, 7].map(|index| all.contains(&index));
    assert_eq!(shown(AT_SURFACE), only([0, 0]));
    assert_eq!(shown(AT_CURVE), only([1, 2]));
    assert!(!is_shown("condition", &values) && !is_shown(FREE, &values));
}
