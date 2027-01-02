// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_command_core::PanelValue;
use std::collections::BTreeSet;

#[test]
fn a_size_has_one_field_for_its_place_in_the_arguments() {
    let angle = PanelValue::Expression("5 deg".into());
    let shown = InitialPanelValues::from([("draftAngle".to_owned(), angle)]);
    for (place, wanted) in [
        ("section/radius", Some("radius")),
        ("primarySection/centerRadius", Some("primaryCenterRadius")),
        ("secondaryFlange/length", Some("secondaryLength")),
        ("flange/angle", Some("draftAngle")),
        ("wallAngle", Some("wallAngle")),
        ("gapDistance", Some("gapDistance")),
        ("section/radiusStations/1/radius", None),
        ("otherSection/radius", None),
    ] {
        assert_eq!(size_field(place, &shown), wanted, "{place}");
    }
}

/// The fields of the two sides are in one panel, thus no two can have one name or one text.
#[test]
fn the_two_sides_of_a_gap_have_different_fields() {
    let fields = |side: &SideNames| {
        let others = [
            side.mode,
            side.specify,
            side.factor,
            side.create,
            side.end,
            side.length,
        ];
        let sizes = side.sizes.into_iter().chain(side.angles);
        others.into_iter().chain(sizes).collect::<Vec<_>>()
    };
    let all = [fields(&PRIMARY), fields(&SECONDARY)].concat();
    let ids: BTreeSet<_> = all.iter().map(|it| it.id).collect();
    let labels: BTreeSet<_> = all.iter().map(|it| it.label).collect();
    assert_eq!((ids.len(), labels.len()), (22, 22));
}
