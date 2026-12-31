// SPDX-License-Identifier: GPL-2.0-only
//! The boundary, ruled, network, fit, base, and mesh panels use each of their fields (#4308).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use crate::{
    feature::{
        part::PartFeatureDefinition as Definition,
        ruled_surface::RuledSurfaceType,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    surfacing::{primary_surfaces::NurbsSurfacePatch, tool_contract::ContinuityOrder},
    tolerances::COARSE_SOLVER_TOL,
    vec3,
};
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

fn surfacing(part: &Fixture) -> &SurfacingFeatureDefinition {
    match part.last() {
        Definition::Surfacing(surface) => surface,
        other => panic!("{other:?}"),
    }
}

fn patch(part: &Fixture) -> NurbsSurfacePatch {
    let surface = surfacing(part);
    let made = surface
        .operation()
        .build_patch_with_options(&surface.eval_options());
    made.unwrap()
}

/// The four corners of the newest surface.
fn corners(part: &Fixture) -> [[f64; 3]; 4] {
    let patch = patch(part);
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    [(u0, v0), (u1, v0), (u0, v1), (u1, v1)].map(|(u, v)| patch.eval(u, v))
}

pub(super) fn assert_corner(part: &Fixture, point: [f64; 3]) {
    let corners = corners(part);
    let is_at = |corner: &[f64; 3]| vec3::dist(*corner, point) < COARSE_SOLVER_TOL;
    assert!(corners.iter().any(is_at), "{point:?} in {corners:?}");
}

/// A sketch with lines between the given points; gives the selector of each line.
fn lines<const N: usize>(part: &mut Fixture, first: u64, ends: [[[f64; 2]; 2]; N]) -> Vec<String> {
    let mut sketch = Sketch2D::default();
    for (number, ends) in ends.iter().enumerate() {
        let id = first + 3 * number as u64;
        for (offset, at) in (1..).zip(ends) {
            sketch.add_point(SketchEntityId(id + offset), *at).unwrap();
        }
        let points = [id + 1, id + 2].map(SketchEntityId);
        sketch.add_line(SketchEntityId(id), points).unwrap();
    }
    let name = format!("Lines{first}");
    let sketch = part
        .doc
        .add_sketch(&name, SketchPlane::xy(), sketch)
        .unwrap()
        .0;
    let line = |number: usize| format!("sketch:{sketch}/entity/{}", first + 3 * number as u64);
    (0..N).map(line).collect()
}

fn only_sketch(part: &Fixture) -> u64 {
    part.doc.sketches().sketches()[0].id().0
}

#[test]
fn a_boundary_patch_fills_the_selected_profile_only() {
    let mut part = fixture();
    let profile = format!("sketch:{}/profile/0", only_sketch(&part));
    part.panel(Kind::BoundaryPatch, &[("edges", selected([&profile]))]);
    let Definition::BoundaryPatch(patch) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(patch.edge_sets()[0].edges.len(), 4);
    let tangent = [
        ("edges", selected([&profile])),
        ("condition", chosen("G1")),
        ("weight", typed("0.7")),
    ];
    part.panel(Kind::BoundaryPatch, &tangent);
    let Definition::BoundaryPatch(patch) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(patch.edge_sets()[0].condition.short_label(), "G1");
    assert!((patch.edge_sets()[0].weight - 0.7).abs() < 1e-9);
    let crowned = [("edges", selected([&profile])), ("crown", typed("1 cm"))];
    part.assert_panel_refused(Kind::BoundaryPatch, &crowned, "crown");
}

/// A rectangle of 2 x 1 cm and one chord of it, or no chord; gives the selector of each line.
fn rectangle(part: &mut Fixture, chord: bool) -> Vec<String> {
    let mut sketch = Sketch2D::default();
    let corners = [[5.0, 0.0], [7.0, 0.0], [7.0, 1.0], [5.0, 1.0]];
    for (id, at) in (201..).zip(corners) {
        sketch.add_point(SketchEntityId(id), at).unwrap();
    }
    let sides = [[201, 202], [202, 203], [203, 204], [204, 201]];
    let ends = sides.into_iter().chain(chord.then_some([201, 203]));
    let lines: Vec<u64> = (211..)
        .zip(ends)
        .map(|(id, ends)| {
            let ends = ends.map(SketchEntityId);
            sketch.add_line(SketchEntityId(id), ends).unwrap();
            id
        })
        .collect();
    let sketch = part.doc.add_sketch("Rectangle", SketchPlane::xy(), sketch);
    let sketch = sketch.unwrap().0;
    let item = |id: &u64| format!("sketch:{sketch}/entity/{id}");
    lines.iter().map(item).collect()
}

fn patch_edges(part: &Fixture) -> usize {
    let Definition::BoundaryPatch(patch) = part.last() else {
        panic!("{:?}", part.last());
    };
    patch.edge_sets()[0].edges.len()
}

#[test]
fn a_boundary_patch_takes_the_loop_of_one_selected_curve() {
    let mut part = fixture();
    let sides = rectangle(&mut part, false);
    let chain = part.doc.sketch_curve_chain(&sides[2]).unwrap();
    assert_eq!((chain.len(), &chain[0]), (4, &sides[2]));
    part.panel(Kind::BoundaryPatch, &[("edges", selected([&sides[2]]))]);
    assert_eq!(patch_edges(&part), 4);
    part.panel(
        Kind::BoundaryPatch,
        &[("edges", PanelValue::Selection(chain))],
    );
    assert_eq!(patch_edges(&part), 4);
}

#[test]
fn a_boundary_patch_without_the_chain_needs_all_curves_of_the_loop() {
    let mut part = fixture();
    let sides = rectangle(&mut part, false);
    let single = |edges: PanelValue| {
        let chain = PanelValue::Toggle(false);
        [("edges", edges), ("automaticEdgeChain", chain)]
    };
    let one = single(selected([&sides[0]]));
    part.assert_panel_refused(Kind::BoundaryPatch, &one, "closed loop");
    part.panel(
        Kind::BoundaryPatch,
        &single(PanelValue::Selection(sides.clone())),
    );
    assert_eq!(patch_edges(&part), 4);
}

/// The corners of a square around (20, 0) with its sides `half` cm from there.
fn corners_around(half: f64) -> [[f64; 3]; 5] {
    let at = |x: f64, y: f64| [20.0 + x * half, y * half, 0.0];
    [
        at(-1.0, -1.0),
        at(1.0, -1.0),
        at(1.0, 1.0),
        at(-1.0, 1.0),
        at(-1.0, -1.0),
    ]
}

/// The first side of an outer square, and an inner square of one curve (set-planar-01, #4405).
fn add_two_loops(part: &mut Fixture) -> [String; 2] {
    let outer = corners_around(4.0);
    for side in outer.windows(2) {
        part.add("cvCurve", json!({ "points": side, "degree": 1 }));
    }
    part.add(
        "cvCurve",
        json!({ "points": corners_around(1.0), "degree": 1 }),
    );
    let inner = part.edges().pop().expect("the inner loop").0;
    [part.edge([20.0, -4.0, 0.0]), inner]
}

fn faces_and_loops(part: &Fixture) -> Vec<usize> {
    let loops = surfacing(part).operation().planar_loops();
    let loops = loops.unwrap_or_else(|| panic!("{:?}", part.last()));
    let body = crate::surfacing::advanced_ops::set_planar(&loops, COARSE_SOLVER_TOL);
    let faces = body.expect("a planar surface").faces;
    faces.iter().map(|face| face.loops.len()).collect()
}

#[test]
fn a_boundary_patch_of_two_loops_is_planar_with_a_hole() {
    let mut part = fixture();
    let picked = add_two_loops(&mut part).map(|key| format!("edge:{key}"));
    let picked = picked.each_ref().map(String::as_str);
    part.panel(Kind::BoundaryPatch, &[("edges", selected(picked))]);
    assert_eq!(faces_and_loops(&part), [2]);
    assert_eq!(surfacing(&part).input_refs().sketch_curve_refs.len(), 5);
    let crowned = [("edges", selected(picked)), ("crown", typed("1 cm"))];
    part.assert_panel_refused(Kind::BoundaryPatch, &crowned, "closed loops");
    let single = [
        ("edges", selected(picked)),
        ("automaticEdgeChain", PanelValue::Toggle(false)),
    ];
    part.assert_panel_refused(Kind::BoundaryPatch, &single, "only closed loops");
}

/// Two sides that meet hold a patch; its third side is free (boundary-patch-05, #4432).
#[test]
fn two_sides_that_meet_hold_an_open_boundary_patch() {
    let mut part = fixture();
    let sides = rectangle(&mut part, true);
    let single = |edges: [&String; 2]| {
        let chain = PanelValue::Toggle(false);
        [
            ("edges", selected(edges.map(String::as_str))),
            ("automaticEdgeChain", chain),
        ]
    };
    let apart = single([&sides[0], &sides[2]]);
    part.assert_panel_refused(Kind::BoundaryPatch, &apart, "two curves that meet");
    part.panel(Kind::BoundaryPatch, &single([&sides[0], &sides[1]]));
    let SurfacingOperation::Square { c0, c1, .. } = surfacing(&part).operation() else {
        panic!("{:?}", part.last());
    };
    let shared = [c0.eval(1.0), c1.eval(1.0)];
    assert!(
        shared
            .iter()
            .all(|end| (end[0] - 7.0).abs() < 1e-9 && end[1].abs() < 1e-9)
    );
}

/// A curve of a sketch is a guide rail, as it is a side of the patch (boundary-patch-06, #4432).
#[test]
fn a_sketch_curve_guides_an_open_boundary_patch() {
    let mut part = fixture();
    let sides = rectangle(&mut part, true);
    let with_rail = |edges: PanelValue| {
        [
            ("edges", edges),
            ("automaticEdgeChain", PanelValue::Toggle(false)),
            ("guideRails", selected([&sides[2]])),
        ]
    };
    let open = with_rail(selected([&sides[0], &sides[1]]));
    part.panel(Kind::BoundaryPatch, &open);
    let rails = surfacing(&part).boundary_options().unwrap();
    assert_eq!(rails.guide_rail_refs.len(), 1);
    assert_eq!(part.shown("guideRails"), selected([&sides[2]]));
    let closed = with_rail(selected([sides[0].as_str(), &sides[1], &sides[4]]));
    part.assert_panel_refused(Kind::BoundaryPatch, &closed, "no rail");
}

/// The panel of a patch from the API shows its condition and its weight (boundary-patch-04, #4432).
#[test]
fn the_panel_shows_a_boundary_patch_of_a_profile_with_a_condition() {
    let mut part = fixture();
    let args = json!({ "sketchIndex": 0, "profileIndex": 0, "condition": "tangent",
        "tangentWeight": 0.7 });
    part.add("boundaryPatch", args);
    part.assert_panel_shows_all_inputs();
    assert_eq!(part.shown("condition"), chosen("G1"));
    assert_eq!(part.shown("weight"), typed("0.7"));
}

#[test]
fn the_chain_of_a_boundary_stops_at_a_chord() {
    let mut part = fixture();
    let sides = rectangle(&mut part, true);
    let chain = |item: &String| part.doc.sketch_curve_chain(item).unwrap();
    assert_eq!(chain(&sides[0]), sides[..2]);
    assert_eq!(chain(&sides[4]), [sides[4].clone()]);
    let crosses = |item: &String| part.doc.crosses_a_boundary(item);
    assert_eq!(
        sides
            .iter()
            .filter(|item| crosses(item))
            .collect::<Vec<_>>(),
        [&sides[4]]
    );
}

#[test]
fn a_boundary_patch_holds_the_condition_weight_and_crown_at_its_edges() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let edges: Vec<String> = part.edges().into_iter().map(|(key, _)| key).collect();
    let values = [
        ("edges", PanelValue::Selection(edges)),
        ("condition", chosen("G1")),
        ("weight", typed("1.5")),
        ("crown", typed("5 mm")),
    ];
    part.panel(Kind::BoundaryPatch, &values);
    let constraints = &surfacing(&part).boundary_options().unwrap().constraints;
    assert_eq!(constraints.len(), 4);
    let is_set = |order, weight| order == ContinuityOrder::G1Tangent && weight == 1.5;
    assert!(
        constraints
            .iter()
            .all(|edge| is_set(edge.continuity, edge.tangent_scale))
    );
    let SurfacingOperation::Square { crown, .. } = surfacing(&part).operation() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(*crown, 0.5);
}

#[test]
fn a_ruled_surface_starts_at_the_selected_edge_in_the_selected_direction() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let edge = part.edge([3.0, 6.0, 0.0]);
    let base = |ruling: &str| {
        vec![
            ("edges", selected([&edge])),
            ("type", chosen(ruling)),
            ("distance", typed("20 mm")),
        ]
    };
    part.panel(Kind::RuledSurface, &base("Tangent"));
    assert_corner(&part, [0.0, 8.0, 0.0]);
    part.panel(Kind::RuledSurface, &base("Normal"));
    let up = corners(&part)[0][2] + corners(&part)[1][2] + corners(&part)[2][2];
    assert!(up.abs() > 1.0, "{:?}", corners(&part));
    let mut sweep = base("Sweep");
    sweep.push(("direction", selected(["origin/axis/z"])));
    sweep.push(("flip", PanelValue::Toggle(true)));
    part.panel(Kind::RuledSurface, &sweep);
    assert_corner(&part, [6.0, 6.0, -2.0]);
    part.assert_panel_refused(Kind::RuledSurface, &base("Sweep"), "direction");
}

#[test]
fn a_ruled_surface_tilts_by_its_angle() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let edge = part.edge([3.0, 6.0, 0.0]);
    let values = [
        ("edges", selected([&edge])),
        ("type", chosen("Sweep")),
        ("direction", selected(["origin/axis/z"])),
        ("distance", typed("20 mm")),
        ("draftAngle", typed("30 deg")),
    ];
    part.panel(Kind::RuledSurface, &values);
    assert_corner(&part, [6.0, 7.0, 3.0_f64.sqrt()]);
}

#[test]
fn a_ruled_surface_uses_all_selected_edges_of_a_solid() {
    let mut part = fixture();
    part.add_box();
    let edges: Vec<String> = part
        .edges()
        .into_iter()
        .map(|(key, _)| key)
        .take(2)
        .collect();
    let values = [
        ("edges", PanelValue::Selection(edges)),
        ("distance", typed("10 mm")),
    ];
    part.panel(Kind::RuledSurface, &values);
    let Definition::RuledSurface(ruled) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert_eq!((ruled.edges().len(), ruled.distance()), (2, 1.0));
    assert_eq!(ruled.ruled_type(), RuledSurfaceType::Normal);
    assert!(ruled.automatic_edge_chain());
}

#[test]
fn edge_group_chain_collects_all_four_boundary_edges_of_a_surface_body() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let edge = part.edge([3.0, 6.0, 0.0]);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let chained = evaluated.edge_group(&[edge], "Chain", [0.0; 3]).unwrap();
    assert_eq!(chained.len(), 4, "surface boundary edge chain: {chained:?}");
}

#[test]
fn a_ruled_surface_makes_a_wall_from_all_lines_of_a_profile() {
    let mut part = fixture();
    let profile = format!("sketch:{}/profile/0", only_sketch(&part));
    part.panel(Kind::RuledSurface, &[("edges", selected([&profile]))]);
    assert_eq!(surfacing(&part).input_refs().sketch_curve_refs.len(), 4);
    let corners = corners(&part);
    assert!(
        corners
            .iter()
            .any(|corner| (corner[2] - 2.0).abs() < COARSE_SOLVER_TOL),
        "{corners:?}"
    );
    let line = lines(&mut part, 50, [[[10.0, 0.0], [10.0, 3.0]]]).remove(0);
    let values = [
        ("edges", selected([&line])),
        ("flip", PanelValue::Toggle(true)),
    ];
    part.panel(Kind::RuledSurface, &values);
    assert_corner(&part, [10.0, 3.0, -2.0]);
    let tilted = [("edges", selected([&line])), ("draftAngle", typed("5 deg"))];
    part.assert_panel_refused(Kind::RuledSurface, &tilted, "draftAngle");
}

#[test]
fn a_network_goes_through_the_selected_curves() {
    let mut part = fixture();
    let along = lines(
        &mut part,
        50,
        [[[0.0, 0.0], [6.0, 0.0]], [[0.0, 4.0], [6.0, 4.0]]],
    );
    let across = lines(
        &mut part,
        70,
        [
            [[0.0, 0.0], [0.0, 4.0]],
            [[3.0, 0.0], [3.0, 4.0]],
            [[6.0, 0.0], [6.0, 4.0]],
        ],
    );
    let along = PanelValue::Selection(along);
    part.panel(Kind::NetworkSurface, &[("uCurves", along.clone())]);
    assert!(matches!(
        surfacing(&part).operation(),
        SurfacingOperation::Skin { .. }
    ));
    let values = [
        ("uCurves", along),
        ("vCurves", PanelValue::Selection(across)),
    ];
    part.panel(Kind::NetworkSurface, &values);
    let SurfacingOperation::Network {
        u_curves, v_curves, ..
    } = surfacing(&part).operation()
    else {
        panic!("{:?}", part.last());
    };
    assert_eq!((u_curves.len(), v_curves.len()), (2, 3));
    assert_corner(&part, [6.0, 4.0, 0.0]);
}

#[test]
fn a_fit_uses_the_degree_and_the_vertex_counts() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let values = [
        ("body", selected([&surface])),
        ("degree", typed("2")),
        ("nu", typed("5")),
        ("nv", typed("6")),
    ];
    part.panel(Kind::FitSurface, &values);
    let patch = patch(&part);
    assert_eq!((patch.u_degree, patch.v_degree), (2, 2));
    assert_eq!((patch.poles_u(), patch.poles_v()), (5, 6));
}

const TRIANGLE: &str = "solid t
facet normal 0 0 1
outer loop
vertex 0 0 0
vertex 1 0 0
vertex 0 1 0
endloop
endfacet
endsolid t";

#[test]
fn a_mesh_reads_the_given_file_and_a_base_feature_copies_the_given_body() {
    let mut part = fixture();
    let made = part.try_panel(Kind::Mesh, &[("path", PanelValue::Text(TRIANGLE.into()))]);
    assert_eq!(made.unwrap()["healthy"], true);
    assert!(matches!(
        surfacing(&part).operation(),
        SurfacingOperation::MeshSurface { .. }
    ));
    part.assert_panel_refused(Kind::Mesh, &[], "a text that is not empty");
    let surface = part.add_surface(0.0, 0.0);
    let made = part.try_panel(
        Kind::ConvertToBaseFeature,
        &[("body", selected([&surface]))],
    );
    assert_eq!(made.unwrap()["healthy"], true);
    assert!(matches!(part.last(), Definition::NonParametricBase(_)));
}
