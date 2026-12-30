// SPDX-License-Identifier: GPL-2.0-only
//! Detach through its panel and its `features.add` arguments (#4405).
use super::{COMMAND, DETACH_SPEC, KIND_DETACH, disabled, refusal};
use crate::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingFeatureRecipe},
    },
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    kernel::body_queries::hex_key,
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const TOL: f64 = 1e-9;

type Body = (String, [f64; 3], [f64; 3]);

/// The key of each body, and the low and the high corner of its box.
fn bodies(part: &mut Fixture) -> Vec<Body> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let read = |(_, body): (_, &crate::kernel::NamedSolid)| {
        let key = hex_key(body.body_reference_key(scope, guid).unwrap());
        let edges = body.edge_reference_keys(scope, guid).unwrap();
        let ends = edges.iter().flat_map(|edge| {
            let edge = body.body_edge_geometry(scope, guid, &hex_key(edge), true);
            let poles = edge.unwrap().curve.bspline.unwrap().poles;
            poles.into_iter().map(|p| [p.x, p.y, p.z])
        });
        let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
        for point in ends {
            for axis in 0..3 {
                low[axis] = low[axis].min(point[axis]);
                high[axis] = high[axis].max(point[axis]);
            }
        }
        (key, low, high)
    };
    let slots = evaluated.evaluation().ordered_body_slots();
    slots.map(read).collect()
}

fn assert_spans(part: &mut Fixture, axis: usize, expected: &[(f64, f64)]) {
    let found = bodies(part);
    let is_same = |(body, span): (&Body, &(f64, f64))| {
        (body.1[axis] - span.0).abs() < TOL && (body.2[axis] - span.1).abs() < TOL
    };
    let all = found.len() == expected.len() && found.iter().zip(expected).all(is_same);
    assert!(all, "{found:?} != {expected:?}");
}

fn keys(part: &mut Fixture) -> Vec<String> {
    bodies(part).into_iter().map(|(key, ..)| key).collect()
}

fn newest(part: &Fixture) -> u64 {
    part.doc.features().features().last().unwrap().id().0
}

fn line(part: &mut Fixture) -> PanelValue {
    part.panel(
        Kind::CvCurve,
        &[("points", selected(["0,0,0", "2,0,0", "4,0,0", "6,0,0"]))],
    );
    selected([&format!("feature:{}", newest(part))])
}

fn definition(part: &Fixture) -> SurfacingFeatureDefinition {
    match part.last() {
        PartFeatureDefinition::Surfacing(made) => (**made).clone(),
        other => panic!("{other:?}"),
    }
}

/// Divide a square patch in its middle, and give the model axis that the pieces divide.
fn divided_axis(direction: &str) -> usize {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    let direction = ("direction", chosen(direction));
    part.panel(Kind::Detach, &[("surface", selected([&patch])), direction]);
    let axis = usize::from(bodies(&mut part)[0].2[0] > 5.0);
    assert_spans(&mut part, axis, &[(0.0, 3.0), (3.0, 6.0)]);
    assert_spans(&mut part, 1 - axis, &[(0.0, 6.0), (0.0, 6.0)]);
    axis
}

#[test]
fn the_pieces_replace_a_patch_along_u_or_v() {
    assert_ne!(divided_axis("U"), divided_axis("V"));
}

#[test]
fn a_kept_curve_stays_beside_its_pieces() {
    let mut part = fixture();
    let curve = line(&mut part);
    let keep = ("keepOriginals", PanelValue::Toggle(true));
    part.panel(
        Kind::Detach,
        &[("curve", curve), ("at", typed("0.25")), keep],
    );
    assert_eq!(part.body_count(), 3);
    assert_eq!(part.shown("keepOriginals"), PanelValue::Toggle(true));
    let lengths: f64 = bodies(&mut part).iter().map(|b| b.2[0] - b.1[0]).sum();
    assert!((lengths - 12.0).abs() < TOL, "{lengths}");
}

#[test]
fn a_closed_curve_gives_one_curve() {
    let mut part = fixture();
    let circle = json!({ "shape": "circle", "points": [[0, 0, 0]], "radius": "2 cm" });
    part.add("keypointCurve", circle);
    let curve = json!({ "featureId": newest(&part) });
    part.add(KIND_DETACH, json!({ "curve": curve, "at": 0.3 }));
    assert_eq!(part.body_count(), 1);
}

#[test]
fn the_keys_of_the_pieces_stay_when_the_parameter_changes() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    part.panel(Kind::Detach, &[("surface", selected([&patch]))]);
    let before = keys(&mut part);
    assert_ne!(before[0], before[1]);
    let id = newest(&part);
    let edit = json!({ "id": id, "args": { "at": 0.25 } });
    part.request("features.edit", &edit).unwrap();
    assert_eq!(keys(&mut part), before);
    let saved = serde_json::to_string(&definition(&part).recipe()).unwrap();
    let opened: SurfacingFeatureRecipe = serde_json::from_str(&saved).unwrap();
    let opened = SurfacingFeatureDefinition::from_recipe(&opened).unwrap();
    assert_eq!(opened, definition(&part));
    assert_eq!(opened.detach().unwrap().at, 0.25);
}

/// A tool after the detach reads the second patch from its key and replaces only that patch.
#[test]
fn a_later_tool_takes_the_second_patch() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    part.panel(Kind::Detach, &[("surface", selected([&patch]))]);
    let made = bodies(&mut part);
    let again = json!({ "surface": made[1].0, "direction": "v" });
    part.add(KIND_DETACH, again);
    let found = bodies(&mut part);
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!(found[0].0, made[0].0, "the first patch keeps its key");
    for piece in &found[1..] {
        let area = (piece.2[0] - piece.1[0]) * (piece.2[1] - piece.1[1]);
        assert!((area - 9.0).abs() < 1e-6, "{piece:?}");
    }
}

#[test]
fn a_wrong_source_or_place_is_refused() {
    let mut part = fixture();
    part.assert_panel_refused(Kind::Detach, &[], "curve or a surface");
    line(&mut part);
    let base = json!({ "curve": { "featureId": newest(&part) } });
    part.assert_refused(KIND_DETACH, &base, "at", json!(0));
    part.assert_refused(KIND_DETACH, &base, "at", json!(1.5));
    part.assert_refused(KIND_DETACH, &base, "direction", json!("v"));
}

/// A flat subdivision body has one face in the part, but its definition has many small patches.
#[test]
fn a_subdivision_body_is_refused() {
    let mut part = fixture();
    part.add(
        "freeformPlane",
        json!({ "sizeX": "12 cm", "sizeY": "12 cm" }),
    );
    let plane = format!("body:{}", newest(&part));
    let source = [("surface", selected([&plane]))];
    part.assert_panel_refused(Kind::Detach, &source, "NURBS surface");
    assert_eq!(part.body_count(), 1);
}

/// A trim is a loop in the parameters of the whole surface, thus its pieces would lose it.
#[test]
fn a_trimmed_surface_is_refused() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let line = json!({ "shape": "line", "points": [[2, -1, 0], [2, 7, 0]] });
    part.add("keypointCurve", line);
    let tool = format!("edge:{}", part.edge([2.0, 3.0, 0.0]));
    let trim = [
        ("surfaces", selected([&surface])),
        ("tool", selected([&tool])),
    ];
    part.panel(Kind::Trim, &trim);
    let trimmed = format!("body:{}", newest(&part));
    let source = [("surface", selected([&trimmed]))];
    part.assert_panel_refused(Kind::Detach, &source, "without a trim");
}

/// The pieces of one side cannot take the place of the solid, but they can stay beside it.
#[test]
fn a_face_of_a_solid_needs_its_original() {
    let mut part = fixture();
    part.add_box();
    let face = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let base = json!({ "surface": face.trim_start_matches("face:") });
    let error = part.try_add(KIND_DETACH, base.clone()).unwrap_err();
    assert!(error.contains("keepOriginals"), "{error}");
    let mut kept: Value = base;
    kept["keepOriginals"] = json!(true);
    part.add(KIND_DETACH, kept);
    assert_eq!(part.body_count(), 3);
}

#[test]
fn the_panel_tells_which_selection_it_needs() {
    let values = |curve: &[&str], surface: &[&str]| {
        let items = |keys: &[&str]| {
            PanelValue::Selection(keys.iter().map(|key| (*key).to_owned()).collect())
        };
        [
            ("curve".to_owned(), items(curve)),
            ("surface".to_owned(), items(surface)),
        ]
        .into()
    };
    assert!(refusal("curve", &values(&[], &[])).is_some());
    assert!(refusal("surface", &values(&["a"], &["b"])).is_some());
    assert!(refusal("curve", &values(&["a"], &[])).is_none());
    assert_eq!(disabled(&values(&["a"], &[])), ["direction"]);
    assert!(disabled(&values(&[], &["b"])).is_empty());
    assert_eq!(COMMAND, DETACH_SPEC.meta.command_id);
}
