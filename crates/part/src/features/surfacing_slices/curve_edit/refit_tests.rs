// SPDX-License-Identifier: GPL-2.0-only
use super::{super::tests::curve, *};
use crate::features::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, ON, chosen as pick, fixture, typed},
};

type Field = (&'static str, PanelValue);

fn wave(part: &mut Fixture) -> PanelValue {
    curve(part, ["0,0,0", "1,2,0", "3,-2,0", "4,0,0"])
}

fn rebuild(part: &mut Fixture, label: &str, more: &[Field]) {
    let source = wave(part);
    let first = [("curve", source), (TYPE, pick(label))];
    part.panel(Kind::RebuildCurve, &[&first, more].concat());
}

#[test]
fn each_type_makes_a_curve_and_shows_its_settings_again() {
    let mut part = fixture();
    rebuild(&mut part, TYPES[0].0, &[("tolerance", typed("2 mm"))]);
    assert_eq!(part.shown(TYPE), pick(TYPES[0].0));
    rebuild(&mut part, TYPES[2].0, &[("smooth", ON)]);
    assert_eq!(part.shown("smooth"), ON);
    let even = [("changeCvs", ON), ("cvs", typed("9"))];
    rebuild(&mut part, TYPES[3].0, &even);
    assert_eq!(part.shown("cvs"), typed("9"));
    let bends = [
        ("maxSpansType", pick(LIMITS[1])),
        ("maxSpansFactor", typed("3")),
        ("degree", typed("4")),
    ];
    rebuild(&mut part, TYPES[1].0, &bends);
    assert_eq!(part.shown("maxSpansFactor"), typed("3"));
    assert_eq!(part.shown("degree"), typed("4"));
}

#[test]
fn match_knots_follows_its_reference_curve() {
    let mut part = fixture();
    let reference = wave(&mut part);
    rebuild(&mut part, MATCH, &[(REFERENCE, reference)]);
    assert_eq!(part.shown(TYPE), pick(MATCH));
    let PanelValue::Selection(items) = part.shown(REFERENCE) else {
        panic!("expected a selection");
    };
    assert_eq!(items.len(), 1);
    assert_ne!(part.shown("curve"), PanelValue::Selection(items));
}

#[test]
fn a_type_asks_for_its_own_settings_only() {
    let of = |label: &str| InitialPanelValues::from([(TYPE.to_owned(), pick(label))]);
    let shown = |field, label| is_shown(field, &of(label));
    assert!(shown("tolerance", TYPES[0].0) && !shown("maxSpans", TYPES[0].0));
    assert!(shown("maxSpans", TYPES[1].0) && !shown("maxSpansFactor", TYPES[1].0));
    assert!(shown("changeDegree", TYPES[3].0) && !shown("degree", TYPES[3].0));
    assert!(shown(REFERENCE, MATCH) && !shown("tolerance", MATCH));
    assert_eq!(prompt(&of(MATCH)), Some("Select curve to match"));
    assert_eq!(prompt(&of(TYPES[0].0)), None);
}

#[test]
fn a_setting_of_a_different_type_or_out_of_range_is_refused() {
    let mut part = fixture();
    wave(&mut part);
    let source = part.doc.features().features().last().unwrap().id().0;
    for (name, key, value) in [
        ("reduceSpans", "cvs", json!(7)),
        ("uniformKnots", "cvs", json!(1)),
        ("curvature", "maxSpansFactor", json!(20.0)),
    ] {
        let mut args = json!({
            "curve": { "featureId": source }, "operation": "rebuild", TYPE: name
        });
        args[key] = value;
        let error = part.try_add("editCurve", args).unwrap_err();
        assert!(error.contains(key), "{error}");
    }
}

/// The result of a rebuild that the limit of the spans stops is a curve with a message (#4405).
#[test]
fn a_rebuild_over_its_tolerance_tells_the_real_deviation() {
    let mut part = fixture();
    // One straight span cannot have the shape of a wave.
    let limits = |tolerance| {
        [
            ("degree", typed("1")),
            ("maxSpans", typed("1")),
            ("tolerance", typed(tolerance)),
        ]
    };
    rebuild(&mut part, TYPES[1].0, &limits("0.001 mm"));
    let fault = PartFeatureSlice::result_fault(&part.doc, None).expect("a large deviation");
    assert!(
        fault.contains("more than the tolerance 0.001 mm"),
        "{fault}"
    );
    rebuild(&mut part, TYPES[1].0, &limits("50 mm"));
    assert_eq!(PartFeatureSlice::result_fault(&part.doc, None), None);
    rebuild(&mut part, TYPES[3].0, &[]);
    assert_eq!(
        PartFeatureSlice::result_fault(&part.doc, None),
        None,
        "no tolerance"
    );
}
