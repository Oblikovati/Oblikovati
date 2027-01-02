// SPDX-License-Identifier: GPL-2.0-only
//! Region pins, stages and the projection limit as `features.add` arguments (#4405).
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind,
        test_args_fixture::{Fixture, fixture, identity_in, selected, typed},
    },
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions};
use serde_json::{Value, json};

/// The flat surface from 0 to 6 cm, and the sketch lines x = 2 and x = 4 at a height in cm.
fn surface_and_lines(height: f64) -> (Fixture, [String; 2]) {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let mut lines = Sketch2D::default();
    for (first, x) in [(110_u64, 2.0), (120, 4.0)] {
        let id = |more| SketchEntityId(first + more);
        lines.add_point(id(0), [x, 0.0]).unwrap();
        lines.add_point(id(1), [x, 6.0]).unwrap();
        lines.add_line(id(2), [id(0), id(1)]).unwrap();
    }
    let (origin, options) = ([0.0, 0.0, height], SketchPlaneOptions::default());
    let plane = SketchPlane::new(origin, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], options).unwrap();
    let sketch = part.doc.add_sketch("Cuts", plane, lines).unwrap();
    let line = |entity: u64| format!("sketch:{}/entity/{entity}", sketch.0);
    (part, [line(112), line(122)])
}

/// A pin at a part of the width of the surface.
fn pin(at: f64, action: &str) -> Value {
    json!({ "uv": [at, 0.5], "action": action })
}

fn face_count(part: &Fixture) -> usize {
    let PartFeatureDefinition::Surfacing(made) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert!(matches!(
        made.operation(),
        SurfacingOperation::TrimSurface { .. }
    ));
    made.operation().build_body_model().unwrap().faces.len()
}

#[test]
fn a_pin_selects_what_happens_with_its_region() {
    for (action, span, faces) in [
        ("keep", [0.0, 2.0], 1),
        ("discard", [2.0, 6.0], 1),
        ("divide", [0.0, 6.0], 2),
    ] {
        let (mut part, [line, _]) = surface_and_lines(0.0);
        part.add(
            "trim",
            json!({ "toolRef": line, "regionPins": [pin(0.1, action)] }),
        );
        assert_eq!(
            (part.span_x(), face_count(&part)),
            (span, faces),
            "{action}"
        );
        part.assert_panel_shows_all_inputs();
    }
}

#[test]
fn a_later_stage_trims_the_result_of_the_first_one() {
    let (mut part, [first, second]) = surface_and_lines(0.0);
    let stage = json!({ "toolRefs": [second], "regionPins": [pin(0.5, "keep")] });
    let args = json!({ "toolRef": first, "trimMode": "keepOutside", "stages": [stage] });
    part.add("trim", args);
    assert_eq!(part.span_x(), [2.0, 4.0]);
    part.assert_panel_shows_all_inputs();
}

/// The planes and the curves are in two lists, thus the first tool is not the first plane.
#[test]
fn a_curve_and_a_later_plane_keep_their_stages() {
    let (mut part, [line, _]) = surface_and_lines(0.0);
    let stage = json!({ "toolRefs": ["origin/plane/xz"], "regionPins": [pin(0.5, "keep")] });
    let error = part
        .try_add("trim", json!({ "toolRef": line, "stages": [stage] }))
        .unwrap_err();
    assert!(error.contains("trim stage 2"), "{error}");
    let values = [
        ("base_plane", selected(["origin/plane/yz"])),
        ("distance", typed("40 mm")),
    ];
    let plane = identity_in(&part.panel(PartFeatureKind::WorkPlaneOffset, &values));
    let stage = json!({ "toolRefs": [format!("plane/{plane}")], "regionPins": [pin(0.5, "keep")] });
    let args = json!({ "toolRef": line, "trimMode": "keepOutside", "stages": [stage] });
    part.add("trim", args);
    assert_eq!(part.span_x(), [2.0, 4.0]);
    assert_eq!(part.shown("tool"), selected([&line]));
    part.assert_panel_shows_all_inputs();
}

#[test]
fn a_curve_past_the_limit_does_not_trim() {
    let (mut part, [line, _]) = surface_and_lines(1.0);
    let args = |limit: &str| json!({ "toolRef": line, "limitProjection": limit });
    let error = part.try_add("trim", args("9 mm")).unwrap_err();
    assert!(error.contains("10.000 mm"), "{error}");
    part.add("trim", args("11 mm"));
    assert_eq!(part.span_x(), [0.0, 2.0]);
    part.assert_panel_shows_all_inputs();
}

#[test]
fn wrong_region_arguments_are_refused_with_their_name() {
    let (mut part, [line, second]) = surface_and_lines(0.0);
    let base = json!({ "toolRef": line });
    let keep = [pin(0.1, "keep")];
    for (key, value) in [
        ("regionPins", json!([{ "uv": [0.5], "action": "keep" }])),
        ("regionPins", json!([pin(0.1, "cut")])),
        ("stages", json!([{ "toolRefs": [second] }])),
        ("stages", json!([{ "regionPins": keep }])),
        ("limitProjection", json!("-1 mm")),
        ("limitProjection", json!("1001 mm")),
    ] {
        part.assert_refused("trim", &base, key, value);
    }
    let both = json!({ "toolRef": line, "trimMode": "divide", "regionPins": keep });
    assert!(
        part.try_add("trim", both)
            .unwrap_err()
            .contains("regionPins")
    );
    let plane = json!({ "toolRef": "origin/plane/yz", "limitProjection": "1 mm" });
    let error = part.try_add("trim", plane).unwrap_err();
    assert!(error.contains("limitProjection"), "{error}");
}
