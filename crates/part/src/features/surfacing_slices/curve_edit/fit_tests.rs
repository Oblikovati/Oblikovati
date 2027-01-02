// SPDX-License-Identifier: GPL-2.0-only
use super::{super::tests::curve, *};
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, OFF, ON, chosen, fixture, typed},
};

type Field = (&'static str, PanelValue);

fn fit(part: &mut Fixture, more: &[Field]) {
    let wave = curve(part, ["0,0,0", "1,2,0", "3,-2,0", "4,0,0"]);
    let name = PanelValue::Text(FIRST_NAME.into());
    let first = [
        (PURPOSE, chosen(FIT)),
        ("curve", wave),
        ("spans", typed("1")),
        (NAME, name),
    ];
    part.panel(Kind::RebuildCurve, &[&first, more].concat());
}

fn newest_name(part: &Fixture) -> &str {
    part.doc.features().features().last().unwrap().name()
}

fn locators(part: &Fixture) -> usize {
    part.doc.locator_names().len()
}

#[test]
fn a_fit_has_its_name_and_shows_its_deviation() {
    let mut part = fixture();
    fit(&mut part, &[]);
    assert_eq!((newest_name(&part), locators(&part)), ("fit curve", 1));
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    assert_eq!(evaluated.shown_locators(&part.doc)[0].problem, None);
    fit(&mut part, &[(CURVATURE, ON), (DEVIATION, OFF)]);
    assert_eq!((newest_name(&part), locators(&part)), ("fit curve#2", 2));
}

#[test]
fn modify_target_replaces_the_source_and_measures_nothing() {
    let mut part = fixture();
    fit(&mut part, &[(MODIFY, ON)]);
    assert_eq!((part.body_count(), locators(&part)), (1, 0));
}

#[test]
fn the_purpose_selects_the_options_and_the_first_values() {
    let mut values = InitialPanelValues::new();
    assert!(is_shown(KEEP_ORIGINALS, &values) && !is_shown(NAME, &values));
    values.insert(PURPOSE.into(), chosen(FIT));
    follow_edit(PURPOSE, &mut values);
    assert!(is_shown(NAME, &values) && !is_shown(KEEP_ORIGINALS, &values));
    assert_eq!(values["spans"], typed("1"));
    assert_eq!(prompt(&values), Some("Select the curve to fit."));
    assert_eq!(super::super::rebuild_title(&values), Some("Fit Curve"));
    values.insert(MODIFY.into(), ON);
    assert!(!is_shown(DEVIATION, &values));
}
