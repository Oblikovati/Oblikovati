// SPDX-License-Identifier: GPL-2.0-only
//! The alignment type from the panel to the feature and back (#4405).
use super::*;
use crate::features::{
    PartFeatureKind as Kind,
    surfacing_slices::align_panel::{align_refusal, align_shows},
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};

/// A level surface that ends at x = 6 cm, and a surface that starts there and moves.
fn aligned(values: &[(&'static str, PanelValue)]) -> Fixture {
    let mut part = fixture();
    let fixed = part.add_surface(0.0, 0.0);
    let moved = part.add_surface(6.0, 0.0);
    let mut all = vec![
        ("surfaces", selected([&moved, &fixed])),
        ("continuity", chosen("G1")),
    ];
    all.extend(values.iter().cloned());
    part.panel(Kind::AlignSurface, &all);
    part
}

#[test]
fn each_alignment_type_comes_back_in_the_panel() {
    let directional = (TYPE, chosen(DIRECTIONAL));
    let cases = [
        vec![(TYPE, chosen(DEFAULT))],
        vec![(TYPE, chosen(COLINEAR))],
        vec![directional.clone(), (VECTOR, chosen("X"))],
        vec![directional.clone(), (VECTOR, chosen("Z"))],
        vec![
            directional,
            (VECTOR, chosen(TYPED)),
            ("vectorX", typed("2")),
            ("vectorY", typed("0")),
            ("vectorZ", typed("1")),
        ],
    ];
    for values in cases {
        let part = aligned(&values);
        for (field, value) in values {
            assert_eq!(part.shown(field), value, "{field}");
        }
    }
}

fn values(continuity: &str, modify: &str) -> InitialPanelValues {
    InitialPanelValues::from([
        ("continuity".into(), chosen(continuity)),
        ("modify".into(), chosen(modify)),
        (TYPE.into(), chosen(DIRECTIONAL)),
        (VECTOR.into(), chosen("X")),
    ])
}

#[test]
fn the_type_shows_only_when_one_surface_has_a_row_to_turn() {
    for (continuity, modify, shows) in [
        ("G1", "First", true),
        ("G0", "First", false),
        ("G1", "Both", false),
    ] {
        let values = values(continuity, modify);
        let shown = [TYPE, VECTOR, "vectorX"].map(|field| align_shows(field, &values));
        assert_eq!(shown, [shows, shows, false], "{continuity} {modify}");
    }
}

#[test]
fn directional_with_a_curvature_is_refused() {
    let refused = |continuity| align_refusal(TYPE, &values(continuity, "First"));
    assert_eq!(refused("G1"), None);
    assert!(refused("G2").is_some_and(|text| text.contains("G1")));
}
