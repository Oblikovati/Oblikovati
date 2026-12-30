// SPDX-License-Identifier: GPL-2.0-only
//! Attach through its panel and its `features.add` arguments (#4405).
use super::{ATTACH_SPEC, COMMAND, KIND_ATTACH, disabled, refusal, smoothness_note};
use crate::{
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingFeatureRecipe},
    },
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    kernel::{NamedSolid, body_queries::hex_key},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const TOL: f64 = 1e-6;

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

/// A line along X in the plane Z = 0, as a curve of a surface tool.
fn line(part: &mut Fixture, from: f64, to: f64) -> String {
    let at = |ratio: f64| format!("{},0,0", from + ratio * (to - from));
    let points = [0.0, 0.3, 0.7, 1.0].map(at);
    let points = PanelValue::Selection(points.to_vec());
    part.panel(Kind::CvCurve, &[("points", points)]);
    format!("feature:{}", newest(part).0)
}

/// The feature and the range in X of each body.
fn ranges(part: &mut Fixture) -> Vec<(FeatureId, f64, f64)> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let read = |((made_by, _), body): ((FeatureId, u32), &NamedSolid)| {
        let edges = body.edge_reference_keys(scope, guid).unwrap();
        let places = edges.iter().flat_map(|edge| {
            let edge = body.body_edge_geometry(scope, guid, &hex_key(edge), true);
            let poles = edge.unwrap().curve.bspline.unwrap().poles;
            poles.into_iter().map(|pole| pole.x)
        });
        let places: Vec<f64> = places.collect();
        let low = places.iter().copied().fold(f64::MAX, f64::min);
        (made_by, low, places.into_iter().fold(f64::MIN, f64::max))
    };
    let slots = evaluated.evaluation().ordered_body_slots();
    slots.map(read).collect()
}

fn assert_one_body(part: &mut Fixture, (low, high): (f64, f64)) {
    let (id, found) = (newest(part), ranges(part));
    let is_same = matches!(found.as_slice(), [(by, a, b)]
        if *by == id && (a - low).abs() < TOL && (b - high).abs() < TOL);
    assert!(is_same, "{found:?} != {low} to {high} of {id:?}");
}

fn definition(part: &Fixture) -> SurfacingFeatureDefinition {
    match part.last() {
        PartFeatureDefinition::Surfacing(made) => (**made).clone(),
        other => panic!("{other:?}"),
    }
}

fn unhealthy(part: &mut Fixture) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let health = evaluated.evaluation().health().iter();
    let failed = health.filter(|record| !format!("{:?}", record.status).contains("Healthy"));
    failed.map(|record| format!("{record:?}")).collect()
}

#[test]
fn one_curve_takes_the_place_of_two() {
    for joint in ["Blend", "Connect"] {
        let mut part = fixture();
        let (first, second) = (line(&mut part, 0.0, 4.0), line(&mut part, 4.0, 9.0));
        let values = [
            ("curves", selected([&first, &second])),
            ("type", chosen(joint)),
        ];
        part.panel(Kind::Attach, &values);
        assert_one_body(&mut part, (0.0, 9.0));
        assert_eq!(part.shown("type"), chosen(joint));
        let shown = part.shown("curves");
        assert!(
            matches!(&shown, PanelValue::Selection(two) if two.len() == 2),
            "{shown:?}"
        );
    }
}

#[test]
fn one_surface_takes_the_place_of_two() {
    let mut part = fixture();
    let (first, second) = (part.add_surface(0.0, 0.0), part.add_surface(6.0, 0.0));
    let surfaces = ("surfaces", selected([&first, &second]));
    part.panel(Kind::Attach, &[surfaces]);
    assert_one_body(&mut part, (0.0, 12.0));
}

#[test]
fn kept_originals_stay_beside_the_result() {
    let mut part = fixture();
    let (first, second) = (line(&mut part, 0.0, 4.0), line(&mut part, 4.0, 9.0));
    let keep = ("keepOriginals", PanelValue::Toggle(true));
    part.panel(
        Kind::Attach,
        &[("curves", selected([&first, &second])), keep],
    );
    assert_eq!(part.body_count(), 3);
    assert_eq!(part.shown("keepOriginals"), PanelValue::Toggle(true));
}

/// A tool that names the first or the second source gets the joined curve, and takes its place.
#[test]
fn a_later_tool_follows_both_replaced_sources() {
    for source in 0..2 {
        let mut part = fixture();
        let lines = [line(&mut part, 0.0, 4.0), line(&mut part, 4.0, 9.0)];
        part.panel(
            Kind::Attach,
            &[("curves", selected([&lines[0], &lines[1]]))],
        );
        let replaced: u64 = lines[source]
            .trim_start_matches("feature:")
            .parse()
            .unwrap();
        part.add("detach", json!({ "curve": { "featureId": replaced } }));
        let found = ranges(&mut part);
        let id = newest(&part);
        assert!(found.iter().all(|(by, ..)| *by == id), "{found:?}");
        assert_eq!(found.len(), 2, "{found:?}");
        let length: f64 = found.iter().map(|(_, low, high)| high - low).sum();
        assert!((length - 9.0).abs() < TOL, "{found:?}");
    }
}

/// A request can have the number of a replaced source with the key of the joined body. The number
/// of the second source was refused (#4405).
#[test]
fn a_replaced_source_and_the_key_of_the_joined_curve_are_one_object() {
    for source in 0..2 {
        let mut part = fixture();
        let lines = [line(&mut part, 0.0, 4.0), line(&mut part, 4.0, 9.0)];
        let curves = ("curves", selected([&lines[0], &lines[1]]));
        part.panel(Kind::Attach, &[curves]);
        let replaced = lines[source].trim_start_matches("feature:");
        let replaced: u64 = replaced.parse().unwrap();
        let joined = joined_body_key(&mut part);
        let curve = json!({ "featureId": replaced, "referenceKey": joined });
        part.add("detach", json!({ "curve": curve }));
        assert_eq!(part.body_count(), 2, "source {source}");
    }
}

fn joined_body_key(part: &mut Fixture) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let mut slots = evaluated.evaluation().ordered_body_slots();
    let (_, body) = slots.next().unwrap();
    hex_key(body.body_reference_key(scope, guid).unwrap())
}

/// The two pieces of a detach are bodies of one feature, and the attach replaces both.
#[test]
fn the_pieces_of_a_detach_become_one_again() {
    let mut part = fixture();
    let whole = part.add_surface(0.0, 0.0);
    part.panel(Kind::Detach, &[("surface", selected([&whole]))]);
    let faces: Vec<String> = {
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
        let slots = evaluated.evaluation().ordered_body_slots();
        let key = |(_, body): (_, &NamedSolid)| {
            hex_key(&body.face_reference_keys(scope, guid).unwrap()[0])
        };
        slots.map(key).collect()
    };
    let args = json!({ "surface": faces[0], "secondSurface": faces[1] });
    part.add(KIND_ATTACH, args);
    assert_one_body(&mut part, (0.0, 6.0));
}

#[test]
fn a_gap_above_the_position_makes_nothing() {
    let mut part = fixture();
    let (first, second) = (line(&mut part, 0.0, 4.0), line(&mut part, 4.1, 9.0));
    let curves = ("curves", selected([&first, &second]));
    let refused = std::slice::from_ref(&curves);
    part.assert_panel_refused(Kind::Attach, refused, "gap exceeds Position");
    assert_eq!(part.body_count(), 2);
    part.panel(Kind::Attach, &[curves, ("position", typed("1 mm"))]);
    assert_one_body(&mut part, (0.0, 9.0));
}

/// The sources stay when a later edit moves them apart, and the health tells the cause.
#[test]
fn sources_that_move_apart_stay_and_the_feature_fails() {
    let mut part = fixture();
    let (first, second) = (line(&mut part, 0.0, 4.0), line(&mut part, 4.0, 9.0));
    let moved = part.doc.features().features()[1].id();
    part.panel(Kind::Attach, &[("curves", selected([&first, &second]))]);
    let mut apart = fixture();
    line(&mut apart, 5.0, 9.0);
    let far = apart.last().clone();
    part.doc.replace_feature(moved, far).unwrap();
    assert_eq!(ranges(&mut part).len(), 2);
    assert!(unhealthy(&mut part).contains("gap exceeds Position"));
}

#[test]
fn a_saved_recipe_opens_again() {
    let mut part = fixture();
    let (first, second) = (line(&mut part, 0.0, 4.0), line(&mut part, 4.0, 9.0));
    let bias = ("blendBias", typed("-0.5"));
    let spans = ("insertSpans", PanelValue::Toggle(true));
    let curves = ("curves", selected([&first, &second]));
    part.panel(Kind::Attach, &[curves, bias, spans]);
    let saved = serde_json::to_string(&definition(&part).recipe()).unwrap();
    let opened: SurfacingFeatureRecipe = serde_json::from_str(&saved).unwrap();
    let opened = SurfacingFeatureDefinition::from_recipe(&opened).unwrap();
    assert_eq!(opened, definition(&part));
    let attach = opened.attach().unwrap();
    assert_eq!((attach.blend_bias, attach.insert_spans), (Some(-0.5), true));
}

#[test]
fn wrong_sources_and_values_are_refused() {
    let mut part = fixture();
    let [first, second] = [(0.0, 4.0), (4.0, 9.0)].map(|(from, to)| {
        line(&mut part, from, to);
        json!({ "featureId": newest(&part).0 })
    });
    let base = json!({ "curve": first, "secondCurve": second, "type": "connect" });
    part.assert_refused(KIND_ATTACH, &base, "secondCurve", first.clone());
    part.assert_refused(KIND_ATTACH, &base, "surface", json!("face"));
    part.assert_refused(KIND_ATTACH, &base, "blendBias", json!(0.5));
    let mut wide = base.clone();
    wide["position"] = json!("20 mm");
    let error = part.try_add(KIND_ATTACH, wide).unwrap_err();
    assert!(error.contains("Position 20 mm"), "{error}");
    part.assert_refused(KIND_ATTACH, &base, "type", json!("weld"));
    assert!(part.try_add(KIND_ATTACH, json!({})).is_err());
}

/// The solid would lose its other sides, thus it can only stay in the part.
#[test]
fn a_face_of_a_solid_needs_its_original() {
    let mut part = fixture();
    part.add_box();
    let middles = [[2.0, 0.5, 1.0], [1.5, 0.5, 2.0]];
    let [side, top] = [0, 1].map(|at| {
        let normal = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]][at];
        part.face(middles[at], normal)
            .trim_start_matches("face:")
            .to_owned()
    });
    let args = json!({ "surface": side, "secondSurface": top, "type": "connect" });
    let error = part.try_add(KIND_ATTACH, args.clone()).unwrap_err();
    assert!(error.contains("keepOriginals"), "{error}");
    let mut kept = args;
    kept["keepOriginals"] = json!(true);
    part.add(KIND_ATTACH, kept);
    assert_eq!(part.body_count(), 2);
}

#[test]
fn the_panel_tells_which_selection_it_needs() {
    let values = |curves: usize, surfaces: usize| {
        let items = |count| PanelValue::Selection(vec!["key".to_owned(); count]);
        let fields = [("curves", items(curves)), ("surfaces", items(surfaces))];
        fields.map(|(name, value)| (name.to_owned(), value)).into()
    };
    let refused = |field, counts: (usize, usize)| refusal(field, &values(counts.0, counts.1));
    assert!(refused("curves", (0, 0)).is_some());
    assert!(refused("surfaces", (0, 0)).is_none());
    assert!(refused("curves", (1, 0)).is_some());
    assert!(refused("surfaces", (0, 1)).is_some());
    assert!(refused("curves", (1, 1)).is_some());
    assert!(refused("curves", (2, 0)).is_none());
    assert!(refused("surfaces", (0, 2)).is_none());
    let joint = |name: &str| [("type".to_owned(), chosen(name))].into();
    assert_eq!(disabled(&joint("Connect")), ["blendBias", "insertSpans"]);
    assert!(disabled(&joint("Blend")).is_empty());
    assert_eq!(COMMAND, ATTACH_SPEC.meta.command_id);
}

/// A curve along X with the given number of points and the degree below it.
fn arch(from: f64, points: usize) -> Value {
    // The height follows the place, thus one curve starts where the other ends.
    let place = |at: usize| [from + at as f64, (from + at as f64) % 2.0, 0.0];
    let points: Vec<[f64; 3]> = (0..points).map(place).collect();
    json!({ "points": points, "degree": points.len() - 1 })
}

#[test]
fn a_blend_of_degree_2_tells_that_only_the_tangent_is_continuous() {
    let note = |points: usize, joint: &str| {
        let mut part = fixture();
        let curves = [0.0, (points - 1) as f64].map(|from| {
            part.add("cvCurve", arch(from, points));
            json!({ "featureId": newest(&part).0 })
        });
        let args = json!({ "curve": curves[0], "secondCurve": curves[1], "type": joint });
        part.add(KIND_ATTACH, args);
        let shown = (ATTACH_SPEC.hydrate_edit)(part.last(), &part.doc);
        smoothness_note(&shown).map(|(_, text)| text)
    };
    let text = note(3, "blend").expect("a note");
    assert!(text.contains("degree 2: only the tangent"), "{text}");
    assert_eq!(note(4, "blend"), None, "the curvature is continuous");
    assert_eq!(note(3, "connect"), None, "a connection keeps its corner");
}

#[test]
fn a_new_blend_tells_which_degree_it_needs() {
    let joint = |name: &str| [("type".to_owned(), chosen(name))].into();
    let (above, text) = smoothness_note(&joint("Blend")).expect("a note");
    assert_eq!(above, "type");
    assert!(text.contains("from degree 3"), "{text}");
    assert_eq!(smoothness_note(&joint("Connect")), None);
}
