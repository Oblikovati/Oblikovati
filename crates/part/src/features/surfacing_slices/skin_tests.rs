// SPDX-License-Identifier: GPL-2.0-only
//! The options of the skin section go to the surface and come back into the panel (#4405).
use super::*;
use crate::{
    features::{
        PartFeatureKind as Kind,
        surfacing_slices::panel_parts::operation,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    surfacing::primary_surfaces::NurbsSurfacePatch,
    vec3,
};

/// Lines in the direction X, 2 cm apart in Y; the middle ones are 1 cm higher.
fn sections(part: &mut Fixture, count: usize) -> PanelValue {
    for row in 0..count {
        let height = if row % 2 == 1 { 1.0 } else { 0.0 };
        let y = 2.0 * row as f64;
        let points = [[0.0, y, height], [4.0, y, height]];
        part.add("cvCurve", json!({ "points": points, "degree": 1 }));
    }
    let keys = part.edges().into_iter();
    PanelValue::Selection(keys.map(|(key, _)| format!("edge:{key}")).collect())
}

fn skin(part: &Fixture) -> (SkinOptions, NurbsSurfacePatch) {
    let Some(SurfacingOperation::Skin {
        options: Some(options),
        ..
    }) = operation(part.last())
    else {
        panic!("{:?}", part.last());
    };
    let patch = operation(part.last()).unwrap().build_patch().unwrap();
    (*options, patch)
}

#[test]
fn a_crown_lifts_the_middle_and_the_panel_shows_it_again() {
    let mut part = fixture();
    let along = sections(&mut part, 2);
    let values = [
        ("uCurves", along),
        ("crownMode", chosen("Proportional")),
        ("crownFactor", typed("0.5")),
        ("crownShape", typed("2")),
        ("crownFlip", PanelValue::Toggle(true)),
    ];
    part.panel(Kind::NetworkSurface, &values);
    let (options, patch) = skin(&part);
    assert_eq!(options.crown, SkinCrownMode::Proportional(0.5));
    let middle = patch.eval(0.5, 0.5);
    let chord = 5.0_f64.sqrt();
    let from_line = vec3::dist(middle, [2.0, 1.0, 0.5]);
    assert!((from_line - 0.5 * chord).abs() < 1e-9, "{middle:?}");
    for (field, value) in &values[1..] {
        assert_eq!(part.shown(field), *value, "{field}");
    }
}

#[test]
fn a_closed_skin_comes_back_to_its_first_section() {
    let mut part = fixture();
    let along = sections(&mut part, 3);
    let values = [("uCurves", along), ("topology", chosen("Closed"))];
    part.panel(Kind::NetworkSurface, &values);
    let (_, patch) = skin(&part);
    let (_, (start, end)) = (patch.u_domain(), patch.v_domain());
    assert!(vec3::dist(patch.eval(0.3, start), patch.eval(0.3, end)) < 1e-9);
    assert_eq!(part.shown("topology"), chosen("Closed"));
}

#[test]
fn explicit_control_gives_the_degree_and_bezier_spans() {
    let mut part = fixture();
    let along = sections(&mut part, 2);
    let values = [
        ("uCurves", along),
        ("explicitControl", PanelValue::Toggle(true)),
        ("degreeU", typed("5")),
        ("rebuildSpans", typed("2")),
        ("bezier", PanelValue::Toggle(true)),
    ];
    part.panel(Kind::NetworkSurface, &values);
    let (_, patch) = skin(&part);
    assert_eq!((patch.u_degree, patch.poles_u()), (5, 11));
    let inner = patch.u_knots.iter().filter(|&&knot| knot == 0.5);
    assert_eq!(inner.count(), 5, "{:?}", patch.u_knots);
    for (field, value) in &values[1..] {
        assert_eq!(part.shown(field), *value, "{field}");
    }
}

#[test]
fn a_field_without_an_effect_is_not_shown() {
    let of = |count: usize, mode: &str| {
        let curves = vec!["edge:a".to_owned(); count];
        panel_map([
            ("uCurves", PanelValue::Selection(curves)),
            ("crownMode", chosen(mode)),
        ])
    };
    assert!(is_shown("crownFactor", &of(2, "Proportional")));
    assert!(!is_shown("crownHeight", &of(2, "Proportional")));
    assert!(!is_shown("crownShape", &of(2, "Off")));
    assert!(!is_shown("crownMode", &of(3, "Off")));
    assert!(is_shown("topology", &of(3, "Off")));
    assert!(!is_shown("degreeU", &of(3, "Off")));
    let mut network = of(3, "Off");
    network.insert("vCurves".into(), selected(["edge:b"]));
    assert!(!is_shown("explicitControl", &network));
}
