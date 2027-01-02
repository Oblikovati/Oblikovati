// SPDX-License-Identifier: GPL-2.0-only
//! The Loft panel makes a skin from open curves, and it edits the skins of old files (#4405).
use super::*;
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, fixture, selected},
};

/// The edges of two lines in the direction X.
fn lines(part: &mut Fixture) -> Vec<String> {
    for y in [0.0, 4.0] {
        let points = [[0.0, y, 0.0], [6.0, y, 0.0]];
        part.add("cvCurve", json!({ "points": points, "degree": 1 }));
    }
    let keys = part.edges().into_iter();
    keys.map(|(key, _)| format!("edge:{key}")).collect()
}

#[test]
fn a_skin_of_a_saved_file_has_the_panel_of_loft() {
    let mut part = fixture();
    let edges = lines(&mut part);
    let refs = edges
        .iter()
        .map(|edge| json!({ "referenceKey": edge["edge:".len()..] }));
    let refs: Vec<_> = refs.collect();
    part.add(
        "networkSurface",
        json!({ "uCurveRefs": refs, "vCurveRefs": [] }),
    );
    assert_eq!(Kind::from_definition(part.last()), Some(Kind::Loft));
    let keys = edges.iter().map(|edge| edge["edge:".len()..].to_owned());
    assert_eq!(part.shown(SECTIONS), PanelValue::Selection(keys.collect()));
}

#[test]
fn sections_of_two_types_are_refused() {
    let mut part = fixture();
    let edge = lines(&mut part).remove(0);
    let mixed = [(SECTIONS, selected(["sketch:1/profile/0", edge.as_str()]))];
    part.assert_panel_refused(Kind::Loft, &mixed, "only closed profiles");
}

#[test]
fn the_sections_tell_which_fields_have_an_effect() {
    let of = |item: &str| {
        let items = PanelValue::Selection(vec![item.to_owned()]);
        InitialPanelValues::from([(SECTIONS.to_owned(), items)])
    };
    for (field, closed, open) in [
        (SECTIONS, true, true),
        ("rails", true, false),
        ("output", true, false),
        ("explicitControl", false, true),
    ] {
        let permitted = |item| permits(field, &of(item));
        assert_eq!(permitted("sketch:1/profile/0"), closed, "{field}");
        assert_eq!(permitted("edge:ab"), open, "{field}");
        assert_eq!(permitted("sketch:1/entity/4"), open, "{field}");
    }
}
