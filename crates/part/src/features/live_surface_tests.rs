// SPDX-License-Identifier: GPL-2.0-only
//! Surfaces that read the evaluated geometry of other bodies (#4432).
use super::test_args_fixture::{Fixture, chosen, fixture, selected, typed};
use crate::{
    feature::{
        FeatureEvaluationStatus, FeatureHealthRecord, FeatureId,
        non_parametric_base::{NonParametricBaseDefinition, NonParametricBaseOutputType},
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::PartFeatureKind as Kind,
    kernel::ReferenceShape,
    tolerances::COARSE_SOLVER_TOL,
    vec3,
};
use oblikovati_api::wire::{METHOD_ANALYSIS_CONTINUITY, METHOD_FEATURES_EDIT};
use serde_json::{Value, json};

/// Rows of points of a surface from `start`, 6 cm along X and 6 cm along `up`.
fn rows(start: [f64; 3], up: [f64; 3]) -> Value {
    let point = |along: i32, high: i32| {
        let base = vec3::add(start, vec3::scale(up, 2.0 * f64::from(high)));
        vec3::add(base, [2.0 * f64::from(along), 0.0, 0.0])
    };
    let row = |high| (0..4).map(|along| point(along, high)).collect::<Vec<_>>();
    json!({ "uCurves": (0..4).map(row).collect::<Vec<_>>() })
}

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

/// The key of the first face of the body of `feature`.
fn face_of(part: &mut Fixture, feature: FeatureId) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let keys = evaluated.face_reference_keys(feature).unwrap();
    crate::kernel::body_queries::hex_key(&keys[0])
}

/// The key of the first edge of the body of `feature`.
fn edge_of(part: &mut Fixture, feature: FeatureId) -> String {
    edge_at(part, feature, 0)
}

fn edge_at(part: &mut Fixture, feature: FeatureId, index: usize) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let body = evaluated.evaluation().body(feature).unwrap();
    let keys = body.edge_reference_keys(evaluated.scope(), evaluated.document_guid());
    crate::kernel::body_queries::hex_key(&keys.unwrap()[index])
}

/// A floor at z = 0 and a wall at y = 0, with a fillet of 10 mm between them.
fn floor_and_wall(fillet: Value) -> (Fixture, [FeatureId; 3]) {
    let mut part = fixture();
    part.add("networkSurface", rows([0.0; 3], [0.0, 1.0, 0.0]));
    let floor = newest(&part);
    part.add("networkSurface", rows([0.0; 3], [0.0, 0.0, 1.0]));
    let wall = newest(&part);
    add_fillet(&mut part, [floor, wall], fillet);
    let fillet = newest(&part);
    (part, [floor, wall, fillet])
}

fn add_fillet(part: &mut Fixture, sides: [FeatureId; 2], mut args: Value) {
    let keys = sides.map(|side| face_of(part, side));
    args["setA"] = json!([{ "referenceKey": keys[0] }]);
    args["setB"] = json!([{ "referenceKey": keys[1] }]);
    if args["flipNormalB"].is_null() {
        args["flipNormalB"] = json!(true);
    }
    args["radius"] = json!("10 mm");
    part.add("surfaceFillet", args);
}

/// The same floor with a wall of an editable height, and a fillet of 10 mm.
fn floor_and_ruled_wall() -> (Fixture, FeatureId) {
    let mut part = fixture();
    part.add("networkSurface", rows([0.0; 3], [0.0, 1.0, 0.0]));
    let floor = newest(&part);
    let line = json!({ "shape": "line", "points": [[0, 0, 0], [6, 0, 0]] });
    part.add("keypointCurve", line);
    let line = newest(&part);
    let edge = edge_of(&mut part, line);
    let up = json!({ "edgeRefs": [edge], "direction": [0, 0, 1], "distance": "60 mm" });
    part.add("ruledSurface", up);
    let wall = newest(&part);
    add_fillet(&mut part, [floor, wall], json!({ "flipNormalB": false }));
    (part, wall)
}

fn set_height(part: &mut Fixture, wall: FeatureId, height: &str) {
    let scalars = json!([{ "index": 0, "value": height }]);
    let request = json!({ "id": wall.0, "scalars": scalars });
    part.request(METHOD_FEATURES_EDIT, &request).unwrap();
}

fn surfacing(part: &Fixture) -> &SurfacingFeatureDefinition {
    match part.last() {
        PartFeatureDefinition::Surfacing(surface) => surface,
        other => panic!("{other:?}"),
    }
}

/// The middle points of the edges of one body.
fn middles(part: &mut Fixture, feature: FeatureId) -> Vec<[f64; 3]> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let body = evaluated.evaluation().body(feature).unwrap();
    let place = (evaluated.scope(), evaluated.document_guid());
    let keys = body.edge_reference_keys(place.0, place.1).unwrap();
    let middle = |key: &Vec<u8>| {
        let key = crate::kernel::body_queries::hex_key(key);
        let kind = oblikovati_api::wire::EDGE_EVAL_POINT;
        let at = body.body_edge_evaluate(place.0, place.1, &key, kind, &[]);
        let at = at.unwrap().points.unwrap();
        [at[0], at[1], at[2]]
    };
    keys.iter().map(middle).collect()
}

fn count_at(points: &[[f64; 3]], place: [f64; 3]) -> usize {
    let is_there = |point: &&[f64; 3]| vec3::dist(**point, place) < COARSE_SOLVER_TOL;
    points.iter().filter(is_there).count()
}

#[test]
fn a_negative_ruled_distance_goes_to_the_other_side() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let edge = part.edge([3.0, 6.0, 0.0]);
    let base = |distance: &str| {
        [
            ("edges", selected([&edge])),
            ("type", chosen("Sweep")),
            ("direction", selected(["origin/axis/z"])),
            ("distance", typed(distance)),
        ]
    };
    part.panel(Kind::RuledSurface, &base("-20 mm"));
    let wall = newest(&part);
    assert_eq!(count_at(&middles(&mut part, wall), [3.0, 6.0, -2.0]), 1);
    part.assert_panel_refused(Kind::RuledSurface, &base("0 mm"), "not zero");
}

#[test]
fn a_ruled_surface_from_a_free_line_is_a_source_for_other_surfaces() {
    let mut part = fixture();
    let line = json!({ "shape": "line", "points": [[0, 0, 0], [6, 0, 0]] });
    part.add("keypointCurve", line);
    let edge = part.edge([3.0, 0.0, 0.0]);
    let along = json!({ "edgeRefs": [edge], "direction": [0, 0, 1], "distance": "20 mm" });
    part.add("ruledSurface", along);
    let ruled = newest(&part);
    let key = face_of(&mut part, ruled);
    part.add(
        "surfaceOffset",
        json!({ "surfaceKeys": [key], "distance": "5 mm" }),
    );
    let offset = newest(&part);
    let moved = middles(&mut part, offset);
    assert!(
        moved
            .iter()
            .all(|at| (at[1].abs() - 0.5).abs() < COARSE_SOLVER_TOL),
        "{moved:?}"
    );
    assert!(
        moved
            .iter()
            .any(|at| (at[2] - 2.0).abs() < COARSE_SOLVER_TOL),
        "{moved:?}"
    );
}

#[test]
fn the_geometry_of_a_face_of_a_surface_body_is_available() {
    let (mut part, [_, wall, _]) = floor_and_wall(json!({}));
    let key = face_of(&mut part, wall);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let geometry = evaluated.solid_face_geometry(1, &key, false).unwrap();
    assert!(!geometry.surface.kind.is_empty());
    let missing = evaluated.solid_face_geometry(9, &key, false).unwrap_err();
    assert!(missing.to_string().contains('9'), "{missing}");
}

#[test]
fn a_new_surface_does_not_evaluate_the_surfaces_before_it_again() {
    let mut part = fixture();
    let line = |y: f64| json!({ "shape": "line", "points": [[0.0, y, 0.0], [6.0, y, 0.0]] });
    part.add("keypointCurve", line(0.0));
    let first = newest(&part);
    let edge = edge_of(&mut part, first);
    let up = json!({ "edgeRefs": [edge], "direction": [0, 0, 1], "distance": "20 mm" });
    part.add("ruledSurface", up.clone());
    part.add("ruledSurface", up);
    part.eval.evaluate(&mut part.doc).unwrap();
    part.doc.set_end_of_part(Some(2)).unwrap();
    part.eval.evaluate(&mut part.doc).unwrap();
    part.doc.set_end_of_part(None).unwrap();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    assert_eq!(evaluated.stats().evaluated_features, 1);
}

fn is_healthy<Failure>(record: &FeatureHealthRecord<Failure>) -> bool {
    matches!(record.status, FeatureEvaluationStatus::Healthy)
}

#[test]
fn a_fillet_that_fails_keeps_its_accepted_shape() {
    let (mut part, wall) = floor_and_ruled_wall();
    let fillet = newest(&part);
    let before = middles(&mut part, fillet);
    set_height(&mut part, wall, "1 mm");
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let health = evaluated.evaluation().health().iter();
    let failed: Vec<_> = health.filter(|record| !is_healthy(record)).collect();
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert_eq!(failed[0].feature, fillet);
    assert_eq!(middles(&mut part, fillet), before);
    set_height(&mut part, wall, "60 mm");
    assert_eq!(middles(&mut part, fillet), before);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    assert!(evaluated.evaluation().health().iter().all(is_healthy));
}

#[test]
fn a_fillet_without_trim_keeps_its_contact_curves_in_its_body() {
    let (mut part, [.., fillet]) = floor_and_wall(json!({ "trimType": "curvesOnSurface" }));
    let points = middles(&mut part, fillet);
    // The side of the fillet strip, and the free contact curve on the support.
    assert_eq!(count_at(&points, [3.0, 1.0, 0.0]), 2, "{points:?}");
    assert_eq!(count_at(&points, [3.0, 0.0, 1.0]), 2, "{points:?}");
    let shape = surfacing(&part).operation();
    assert!(matches!(shape, SurfacingOperation::SurfaceFillet { .. }));
    part.assert_panel_shows_all_inputs();
}

/// Add an exact face that is 4 cm along Y, and that has the heights `z` of its control points at
/// equal steps of 1 cm from `start` along X. The rail tool only comes near such a surface.
fn add_exact_face(part: &mut Fixture, start: f64, z: [f64; 4]) {
    let pole = |i: usize, y: i32| json!({ "x": start + i as f64, "y": y, "z": z[i] });
    let poles: Vec<_> = (0..4).flat_map(|i| [pole(i, 0), pole(i, 4)]).collect();
    let bspline = json!({
        "degreeU": 3, "degreeV": 1, "polesU": 4, "polesV": 2, "poles": poles,
        "knotsU": [0, 0, 0, 0, 1, 1, 1, 1], "knotsV": [0, 0, 1, 1]
    });
    let body = json!({
        "faces": [{ "surface": { "kind": "bspline", "bspline": bspline } }],
        "lumps": [{ "shells": [{ "faces": [0] }] }]
    });
    add_exact(part, &format!("Face at {start}"), body);
}

fn add_exact(part: &mut Fixture, name: &str, body: Value) {
    let body = serde_json::from_value(body).unwrap();
    let base = NonParametricBaseDefinition::new(body, NonParametricBaseOutputType::Surface);
    let base = PartFeatureDefinition::NonParametricBase(Box::new(base.unwrap()));
    part.doc.append_feature(name, base).unwrap();
}

/// The first surface is flat. The second one starts at x = 0 with `z = height (x / 3)³`: the
/// curvature is 0 there, and it grows by `6 height / 27` for each centimeter.
#[test]
fn the_continuity_shows_how_fast_the_curvature_changes() {
    for height in [0.0, 0.9, -1.8] {
        let mut part = fixture();
        add_exact_face(&mut part, -3.0, [0.0; 4]);
        add_exact_face(&mut part, 0.0, [0.0, 0.0, 0.0, height]);
        let bent = newest(&part);
        let seam = |at: &[f64; 3]| vec3::dist(*at, [0.0, 2.0, 0.0]) < COARSE_SOLVER_TOL;
        let index = middles(&mut part, bent).iter().position(seam).unwrap();
        let edge = edge_at(&mut part, bent, index);
        let sides = json!({ "a": { "bodyIndex": 1, "edgeKey": edge }, "b": { "bodyIndex": 0 } });
        let found = part.request(METHOD_ANALYSIS_CONTINUITY, &sides).unwrap();
        // Two flat surfaces have the same rate, thus only they are G3.
        let expected = if height == 0.0 { "G3" } else { "G2" };
        assert_eq!(found["achieved"], expected, "{found}");
        let rate = found["maxG3RateDiff"].as_f64().unwrap_or(0.0);
        assert!(
            (rate - (6.0 * height / 27.0_f64).abs()).abs() < 1.0e-9,
            "{found}"
        );
    }
}

/// Add an exact curve of degree 3 through the plane y = 0 with these control points.
fn add_exact_curve(part: &mut Fixture, name: &str, poles: [[f64; 2]; 4]) {
    let pole = |[x, z]: [f64; 2]| json!({ "x": x, "y": 0, "z": z });
    let bspline = json!({
        "degree": 3, "poles": poles.map(pole), "knots": [0, 0, 0, 0, 1, 1, 1, 1]
    });
    let end = |[x, z]: [f64; 2]| json!({ "position": [x, 0, z] });
    let curve = json!({ "kind": "bspline", "bspline": bspline });
    let body = json!({
        "vertices": [end(poles[0]), end(poles[3])],
        "edges": [{ "startVertex": 0, "endVertex": 1, "curve": curve }],
        "lumps": [{ "wires": [{ "edges": [0] }] }]
    });
    add_exact(part, name, body);
}

/// The same shapes as curves. The direction in which a curve was drawn makes no difference.
#[test]
fn two_curves_show_how_fast_the_curvature_changes() {
    let mut bent = [[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [3.0, 0.9]];
    for _ in 0..2 {
        let mut part = fixture();
        let flat = [-3.0, -2.0, -1.0, 0.0].map(|x| [x, 0.0]);
        add_exact_curve(&mut part, "Flat", flat);
        add_exact_curve(&mut part, "Bent", bent);
        let sides = json!({ "a": { "bodyIndex": 0 }, "b": { "bodyIndex": 1 } });
        let found = part.request(METHOD_ANALYSIS_CONTINUITY, &sides).unwrap();
        assert_eq!(found["mode"], "curveEndpoint", "{found}");
        let rate = found["maxG3RateDiff"].as_f64().unwrap();
        assert!((rate - 0.2).abs() < 1.0e-9, "{found}");
        bent.reverse();
    }
}

#[test]
fn a_curvature_fillet_between_flat_faces_is_curvature_continuous() {
    let args = json!({ "sectionMode": "g2Curvature", "continuity": "g2", "trimType": "auto" });
    let (mut part, [.., fillet]) = floor_and_wall(args);
    let points = middles(&mut part, fillet);
    let seam = |place| {
        let near = points
            .iter()
            .position(|at| vec3::dist(*at, place) < COARSE_SOLVER_TOL);
        near.unwrap_or_else(|| panic!("{place:?} in {points:?}"))
    };
    let seams = [seam([3.0, 1.0, 0.0]), seam([3.0, 0.0, 1.0])];
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let body = evaluated.evaluation().body(fillet).unwrap();
    let keys = body.edge_reference_keys(evaluated.scope(), evaluated.document_guid());
    let keys = keys.unwrap();
    let index = evaluated
        .live_body_slots()
        .iter()
        .position(|slot| slot.0 == fillet);
    for seam in seams {
        let edge = crate::kernel::body_queries::hex_key(&keys[seam]);
        let side = json!({ "bodyIndex": index, "edgeKey": edge });
        let args = json!({ "a": side, "b": { "bodyIndex": index } });
        let found = part.request(METHOD_ANALYSIS_CONTINUITY, &args).unwrap();
        assert_eq!(found["achieved"], "G2", "{found}");
    }
}

/// An extruded surface has no caps, and its faces have names of their own (#4405).
#[test]
fn a_bridge_uses_each_face_of_an_extruded_surface() {
    let mut part = fixture();
    let sheet = json!({
        "sketchIndex": 0, "profileIndex": 0, "distance": "2 cm",
        "operation": "new", "surface": true
    });
    part.add("extrude", sheet);
    let sheet = newest(&part);
    part.add("networkSurface", rows([0.0, 9.0, 0.0], [0.0, 1.0, 0.0]));
    let other = newest(&part);
    let other = face_of(&mut part, other);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let keys = evaluated.face_reference_keys(sheet).unwrap();
    assert_eq!(keys.len(), 4);
    for key in keys {
        let key = crate::kernel::body_queries::hex_key(&key);
        let faces = json!({ "surfaceKeys": [key, other] });
        part.add("bridgeSurface", faces);
    }
}

/// The contract gives the edges of `alignSurface` as reference keys (#4405).
#[test]
fn an_alignment_accepts_the_keys_of_the_two_edges() {
    let mut part = fixture();
    let bodies = [0.0, 9.0].map(|y| {
        part.add("networkSurface", rows([0.0, y, 0.0], [0.0, 1.0, 0.0]));
        newest(&part)
    });
    let mut edge = |feature, y: f64| {
        let middle = middles(&mut part, feature);
        let near = |at: &[f64; 3]| vec3::dist(*at, [3.0, y, 0.0]) < COARSE_SOLVER_TOL;
        let index = middle.iter().position(near).unwrap();
        edge_at(&mut part, feature, index)
    };
    let edges = [edge(bodies[0], 6.0), edge(bodies[1], 9.0)];
    let faces = bodies.map(|body| face_of(&mut part, body));
    let args = json!({
        "masterFaceKey": faces[0], "masterEdgeKey": edges[0],
        "slaveFaceKey": faces[1], "slaveEdgeKey": edges[1], "continuity": "g1"
    });
    let mut wrong = args.clone();
    wrong["slaveEdgeKey"] = json!(edges[0]);
    let error = part.try_add("alignSurface", wrong).unwrap_err();
    assert!(
        error.contains("an edge on a side of the surface"),
        "{error}"
    );
    part.add("alignSurface", args);
    let aligned = newest(&part);
    let moved = middles(&mut part, aligned);
    let is_joined = |at: &[f64; 3]| vec3::dist(*at, [3.0, 6.0, 0.0]) < COARSE_SOLVER_TOL;
    assert!(moved.iter().any(is_joined), "{moved:?}");
}

#[test]
fn a_cv_sculpt_has_its_browser_name() {
    let mut part = fixture();
    part.add("networkSurface", rows([0.0; 3], [0.0, 1.0, 0.0]));
    let surface = newest(&part);
    let args = json!({
        "targetFaceKey": face_of(&mut part, surface),
        "deltas": [{ "i": 1, "j": 1, "dx": 0.0, "dy": 0.0, "dz": 0.2 }]
    });
    let reply = part.add("cvSculpt", args);
    assert_eq!(reply["name"], "CV Sculpt1", "{reply}");
}

/// A plate of a surface made its own body, thus a pattern repeats the body (#4405).
#[test]
fn a_pattern_repeats_the_plate_of_a_surface() {
    let mut part = fixture();
    part.add("networkSurface", rows([0.0; 3], [0.0, 1.0, 0.0]));
    let surface = newest(&part);
    let plate = json!({
        "thickness": "1 cm", "direction": "positive", "operation": "newSolid",
        "faceRefs": [face_of(&mut part, surface)], "name": "Plate"
    });
    part.add("thicken", plate);
    let args = json!({ "sourceFeatures": ["Plate"], "countX": 3, "stepX": [6.0, 0.0, 0.0] });
    part.add("patternRectangular", args);
    assert!((part.volume() - 108.0).abs() < COARSE_SOLVER_TOL);
}

/// The flat faces of a plate of a surface are splines. An assembly uses them as planes (#4405).
#[test]
fn a_flat_spline_face_of_a_plate_is_a_plane_to_an_assembly() {
    let mut part = fixture();
    part.add("networkSurface", rows([0.0; 3], [0.0, 1.0, 0.0]));
    let surface = newest(&part);
    let plate = json!({
        "thickness": "1 cm", "direction": "positive", "operation": "newSolid",
        "faceRefs": [face_of(&mut part, surface)]
    });
    part.add("thicken", plate);
    let plate = newest(&part);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let keys = evaluated.face_reference_keys(plate).unwrap();
    assert_eq!(keys.len(), 6);
    let planes: Vec<_> = keys
        .iter()
        .map(|key| {
            let key = crate::kernel::body_queries::hex_key(key);
            match evaluated.reference_shape(&key).unwrap() {
                ReferenceShape::Plane { at, normal, .. } => (at, normal),
                other => panic!("{other:?}"),
            }
        })
        .collect();
    let sum = planes
        .iter()
        .fold([0.0; 3], |sum, (at, _)| vec3::add(sum, *at));
    let middle = vec3::scale(sum, 1.0 / 6.0);
    for (at, normal) in planes {
        let outward = vec3::dot(vec3::sub(at, middle), normal);
        assert!(outward > 0.4, "{at:?} {normal:?}");
    }
}
