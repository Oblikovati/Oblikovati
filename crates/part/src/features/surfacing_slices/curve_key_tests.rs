// SPDX-License-Identifier: GPL-2.0-only
//! A curve on a surface keeps its key when another curve of its feature comes or goes (#4405).
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingFeatureDefinition},
    features::{
        PartFeatureKind,
        test_args_fixture::{Fixture, chosen, fixture, selected},
    },
};
use oblikovati_api::wire::{METHOD_FEATURES_EDIT, featureargs::KIND_CONTOUR_SECTIONS};
use serde_json::{Value, json};

fn surface(part: &mut Fixture, x: f64) -> Value {
    let body = part.add_surface(x, 0.0);
    json!({ "featureId": body.trim_start_matches("body:").parse::<u64>().unwrap() })
}

fn edit(part: &mut Fixture, args: &Value) {
    let id = part.doc.features().features().last().unwrap().id().0;
    let request = json!({ "id": id, "args": args });
    part.request(METHOD_FEATURES_EDIT, &request).unwrap();
}

/// A flat surface from X 0 to 6 cm with a section at each 1 cm from X 0.5 cm.
fn sections() -> Fixture {
    let mut part = fixture();
    let source = surface(&mut part, 0.0);
    let args = json!({ "surfaces": [source], "normal": [1, 0, 0], "stepSize": "1 cm",
        "rangeStart": "5 mm", "rangeEnd": "55 mm" });
    part.add(KIND_CONTOUR_SECTIONS, args);
    part
}

/// The key of the edge with its middle near `at`; the middle parameter is not the middle length.
fn key_at(part: &mut Fixture, at: [f64; 3]) -> String {
    const NEAR_CM: f64 = 0.05;
    let edges = part.edges();
    let is_near = |point: &[f64; 3]| crate::vec3::dist(*point, at) < NEAR_CM;
    let found = edges.iter().find(|(_, middle)| is_near(middle));
    let middles: Vec<_> = edges.iter().map(|(_, middle)| middle).collect();
    let (key, _) = found.unwrap_or_else(|| panic!("no edge at {at:?} in {middles:?}"));
    key.clone()
}

const MIDDLE: [f64; 3] = [2.5, 3.0, 0.0];

/// Read the part again as a file from before the curves had parents.
fn make_old(part: &mut Fixture) {
    let PartFeatureDefinition::Surfacing(made) = part.last() else {
        panic!("expected a surfacing feature, got {:?}", part.last());
    };
    let mut saved = serde_json::to_value(made.recipe()).unwrap();
    let operation = saved["operation"].as_object_mut().unwrap();
    for fields in operation.values_mut().filter_map(Value::as_object_mut) {
        fields.remove("parents");
        let curves = fields.get_mut("curves").and_then(Value::as_array_mut);
        for curve in curves.into_iter().flatten() {
            curve.as_object_mut().unwrap().remove("parents");
        }
    }
    let recipe = serde_json::from_value(saved).unwrap();
    let old = SurfacingFeatureDefinition::from_recipe(&recipe).unwrap();
    let id = part.doc.features().features().last().unwrap().id();
    let old = PartFeatureDefinition::Surfacing(Box::new(old));
    part.doc.replace_feature(id, old).unwrap();
}

#[test]
fn a_section_keeps_its_key_when_the_range_changes() {
    let mut part = sections();
    let key = key_at(&mut part, MIDDLE);
    let first = key_at(&mut part, [0.5, 3.0, 0.0]);
    for range in [["15 mm", "55 mm"], ["-25 mm", "35 mm"]] {
        edit(
            &mut part,
            &json!({ "rangeStart": range[0], "rangeEnd": range[1] }),
        );
        assert_eq!(key_at(&mut part, MIDDLE), key, "{range:?}");
    }
    assert_eq!(key_at(&mut part, [0.5, 3.0, 0.0]), first);
}

#[test]
fn a_section_keeps_its_key_when_another_surface_goes() {
    let mut part = fixture();
    let [near, far] = [0.0, 10.0].map(|x| surface(&mut part, x));
    let args = json!({ "surfaces": [near, far], "origin": [0, 1.5, 0], "normal": [0, 1, 0],
        "planeCount": 2 });
    part.add(KIND_CONTOUR_SECTIONS, args);
    let on_far = [13.0, 2.5, 0.0];
    let key = key_at(&mut part, on_far);
    edit(&mut part, &json!({ "surfaces": [far] }));
    assert_eq!(key_at(&mut part, on_far), key);
}

#[test]
fn an_old_file_keeps_the_keys_of_its_sections() {
    let mut part = sections();
    let new_key = key_at(&mut part, MIDDLE);
    make_old(&mut part);
    let old_key = key_at(&mut part, MIDDLE);
    assert_ne!(old_key, new_key);
    edit(&mut part, &json!({ "rangeEnd": "35 mm" }));
    assert_eq!(key_at(&mut part, MIDDLE), old_key);
}

/// A line above a pipe with a radius of 2 cm, projected on its top and its bottom.
fn projection() -> Fixture {
    let mut part = fixture();
    let pipe = json!({ "shape": "cylinder", "radius": "2 cm", "height": "10 cm",
        "position": [-5, 0, 0], "axis": [1, 0, 0] });
    let pipe = part.add("surfacePrimitive", pipe);
    let line = [0.2, 0.4, 0.6, 0.8].map(|x| json!([x, 0.3, 5.0]));
    let line = part.add("cvCurve", json!({ "points": line }))["id"].clone();
    let picks = [
        ("curve", selected([&format!("feature:{line}")])),
        ("surface", selected([&format!("body:{}", pipe["id"])])),
        ("vectorOptions", chosen("Z")),
    ];
    part.panel(PartFeatureKind::ProjectCurve, &picks);
    part
}

#[test]
fn a_projection_keeps_its_key_when_the_other_side_goes() {
    for is_old in [false, true] {
        let mut part = projection();
        if is_old {
            make_old(&mut part);
        }
        let height = 3.91_f64.sqrt();
        let sides = [height, -height].map(|z| key_at(&mut part, [0.5, 0.3, z]));
        assert_ne!(sides[0], sides[1]);
        let edges = part.edges().len();
        let reach = json!({ "limitProjection": true, "positiveDistance": "0 mm",
            "negativeDistance": "50 mm" });
        edit(&mut part, &reach);
        assert_eq!(part.edges().len(), edges - 1);
        let left = key_at(&mut part, [0.5, 0.3, height]);
        assert!(is_old || left == sides[0], "{left} {sides:?}");
    }
}
