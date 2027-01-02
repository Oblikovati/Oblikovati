// SPDX-License-Identifier: GPL-2.0-only
use super::{
    super::side_names::{FILLET, PRIMARY},
    *,
};
use crate::features::test_args_fixture::chosen as text;

fn shows(side: &SideNames, field: &str, values: &[(&str, &str)]) -> Option<bool> {
    let values = values.iter();
    let values = values.map(|(id, choice)| ((*id).to_owned(), text(choice)));
    is_shown(side, field, &values.collect())
}

#[test]
fn a_circular_section_has_only_its_radius() {
    for (field, wanted) in [
        ("radius", Some(true)),
        ("centerRadius", Some(false)),
        ("specify", Some(false)),
        ("formFactor", Some(false)),
        ("length", None),
    ] {
        assert_eq!(shows(&FILLET, field, &[]), wanted, "{field}");
    }
    let free = [
        ("sectionMode", "G2 Curvature"),
        ("specify", "Tangent offset"),
    ];
    assert_eq!(shows(&FILLET, "formFactor", &free), Some(true));
    assert_eq!(shows(&FILLET, "tangentOffset", &free), Some(true));
    assert_eq!(shows(&FILLET, "radius", &free), Some(false));
}

#[test]
fn the_first_section_of_a_gap_gives_its_center_radius() {
    assert_eq!(shows(&PRIMARY, "primaryCenterRadius", &[]), Some(true));
    assert_eq!(shows(&PRIMARY, "primaryFormFactor", &[]), Some(true));
    assert_eq!(shows(&PRIMARY, "primaryRadius", &[]), Some(false));
}

#[test]
fn each_end_has_its_own_angle() {
    let of = |end| ["angle", "draftAngle"].map(|id| shows(&FILLET, id, &[("flangeType", end)]));
    assert_eq!(of("Sweep angle"), [Some(true), Some(false)]);
    assert_eq!(of("Tangent"), [Some(false), Some(false)]);
    assert_eq!(of("Draft angle"), [Some(false), Some(true)]);
}
