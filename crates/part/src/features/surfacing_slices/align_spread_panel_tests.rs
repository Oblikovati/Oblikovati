// SPDX-License-Identifier: GPL-2.0-only
//! Blending, Partial, and the tangent scales of Align Surface through its panel (#4405).
use super::{END_SCALES, follow_edit};
use crate::features::{
    PartFeatureKind as Kind,
    extrude::distance_handle::{DistanceHandle, HandleUnit},
    spec::InitialPanelValues,
    test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::featureargs::KIND_ALIGN_SURFACE;
use oblikovati_command_core::PanelValue;
use serde_json::json;

fn part() -> (Fixture, [String; 2]) {
    let mut part = fixture();
    let fixed = part.add_surface(0.0, 0.0);
    let moved = part.add_surface(6.5, 0.5);
    (part, [fixed, moved])
}

#[test]
fn the_panel_keeps_the_spread_and_the_scales() {
    let (mut part, [fixed, moved]) = part();
    let values = [
        ("surfaces", selected([&moved, &fixed])),
        ("continuity", chosen("G1")),
        ("blending", ON),
        ("blendRows", typed("2")),
        ("partial", ON),
        ("partialStart", typed("0.25")),
        ("partialEnd", typed("0.75")),
        ("differentEndScales", ON),
        ("tangentScaleStart", typed("2")),
        ("tangentScaleEnd", typed("0.5")),
        ("explicitControl", ON),
        ("explicitDegree", typed("5")),
    ];
    let made = part.panel(Kind::AlignSurface, &values);
    let achieved = &made["outputs"]["surfaceReport"]["alignment"]["achieved"];
    assert_eq!(*achieved, "g1", "{made}");
    for (field, value) in values.into_iter().skip(1) {
        assert_eq!(part.shown(field), value, "{field}");
    }
}

#[test]
fn a_range_without_the_partial_mode_is_refused() {
    let (mut part, [fixed, moved]) = part();
    let id = |body: &str| -> u64 { body.strip_prefix("body:").unwrap().parse().unwrap() };
    let base = json!({
        "masterFeatureId": id(&fixed), "slaveFeatureId": id(&moved), "continuity": "g1",
    });
    let kind = KIND_ALIGN_SURFACE;
    part.assert_refused(kind, &base, "partialEnd", json!(0.75));
    part.assert_refused(kind, &base, "blendRows", json!(-1));
    let mut partial = base.clone();
    partial["partialMode"] = json!("general");
    part.assert_refused(kind, &partial, "partialStart", json!(1.0));
    part.add(kind, base);
    for field in ["blending", "partial", "differentEndScales"] {
        assert_eq!(part.shown(field), OFF, "{field}");
    }
}

/// A drag gives the scale of one end, and the other end keeps the scale of the complete edge.
#[test]
fn an_edit_of_one_end_keeps_the_scale_of_the_other_end() {
    let mut values = InitialPanelValues::from([("tangentScale".into(), typed("1.5"))]);
    values.insert(END_SCALES[0].into(), typed("2"));
    follow_edit(END_SCALES[0], &mut values);
    assert_eq!(values["differentEndScales"], ON);
    assert_eq!(values[END_SCALES[0]], typed("2"));
    assert_eq!(values[END_SCALES[1]], typed("1.5"));
    values.insert(END_SCALES[1].into(), typed("3"));
    follow_edit(END_SCALES[1], &mut values);
    assert_eq!(values[END_SCALES[0]], typed("2"));
}

fn handles(continuity: &str) -> Vec<DistanceHandle> {
    let (mut part, [fixed, moved]) = part();
    let result = part.eval.evaluate(&mut part.doc).unwrap();
    let values: [(&str, PanelValue); 3] = [
        ("surfaces", selected([&moved, &fixed])),
        ("continuity", chosen(continuity)),
        ("tangentScale", typed("1.5")),
    ];
    let values = values.into_iter().map(|(id, value)| (id.to_owned(), value));
    result.distance_handles(&part.doc, "Surface.Align", &values.collect())
}

/// The surfaces are level and go along X, thus the tangents do too.
#[test]
fn each_end_of_the_edge_has_a_line_for_its_tangent() {
    let lines = handles("G1");
    let fields: Vec<_> = lines.iter().map(|line| line.field).collect();
    assert_eq!(fields, END_SCALES);
    for (line, y) in lines.iter().zip([0.0, 6.0]) {
        for (part, wanted) in line.base.into_iter().zip([6.0, y, 0.0]) {
            assert!((part - wanted).abs() < 1e-9, "{line:?}"); // tol:display
        }
        assert!((line.direction[0] - 1.0).abs() < 1e-9, "{line:?}"); // tol:display
        assert!((line.length * line.ratio - 1.5).abs() < 1e-9, "{line:?}"); // tol:display
        assert_eq!(line.unit, HandleUnit::Number);
    }
    assert!(handles("G0").is_empty());
}
