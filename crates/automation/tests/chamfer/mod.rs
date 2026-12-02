// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::wire::featureargs::GeomEdgeSel;

#[test]
fn unsupported_chamfer_options_are_refused() {
    let cases = [
        (
            Chamfer {
                chamfer_type: "unknown-mode".into(),
                ..Default::default()
            },
            false,
        ),
        (
            Chamfer {
                concave_strategy: "inward".into(),
                ..Default::default()
            },
            false,
        ),
        (
            Chamfer {
                distance2: "1 mm".into(),
                ..Default::default()
            },
            false,
        ),
        (
            Chamfer {
                angle: "45 deg".into(),
                ..Default::default()
            },
            false,
        ),
        (
            Chamfer {
                reference_face: "face".into(),
                ..Default::default()
            },
            false,
        ),
        (
            Chamfer {
                chamfer_type: "two-distance".into(),
                ..Default::default()
            },
            false,
        ),
        (
            Chamfer {
                chamfer_type: "two-distance".into(),
                distance2: "2 mm".into(),
                angle: "45 deg".into(),
                ..Default::default()
            },
            false,
        ),
        (
            Chamfer {
                chamfer_type: "distance-angle".into(),
                ..Default::default()
            },
            false,
        ),
        (
            Chamfer {
                chamfer_type: "distance-angle".into(),
                angle: "45 deg".into(),
                distance2: "2 mm".into(),
                ..Default::default()
            },
            false,
        ),
        (
            Chamfer {
                chamfer_type: "two-distance".into(),
                distance2: "2 mm".into(),
                reference_face: "0102".into(),
                ..Default::default()
            },
            true,
        ),
        (
            Chamfer {
                partial_start: "1 mm".into(),
                ..Default::default()
            },
            false,
        ),
        (
            Chamfer {
                partial_length: "1 mm".into(),
                ..Default::default()
            },
            false,
        ),
    ];
    for (input, has_geom) in cases {
        assert!(
            validate_options(&input, has_geom).is_err(),
            "{input:?} (has_geom={has_geom})"
        );
    }
    assert_eq!(
        validate_options(
            &Chamfer {
                chamfer_type: "distance".into(),
                concave_strategy: "outward".into(),
                edges_geom: Some(vec![GeomEdgeSel::default()]),
                ..Default::default()
            },
            false,
        )
        .unwrap(),
        ChamferMode::EqualDistance
    );
    for alias in ["equal", "equal-distance", "equalDistance", "distance", ""] {
        assert_eq!(
            parse_chamfer_mode(alias).unwrap(),
            ChamferMode::EqualDistance,
            "equal alias {alias:?}"
        );
    }
    for alias in [
        "two-distance",
        "two-distances",
        "distance-distance",
        "twoDistance",
        "twoDistances",
        "distanceDistance",
    ] {
        assert_eq!(
            validate_options(
                &Chamfer {
                    chamfer_type: alias.into(),
                    distance2: "2.5 mm".into(),
                    ..Default::default()
                },
                true,
            )
            .unwrap(),
            ChamferMode::TwoDistances,
            "two-distance alias {alias:?}"
        );
    }
    for alias in [
        "distance-angle",
        "distance-and-angle",
        "distanceAngle",
        "distanceAndAngle",
    ] {
        assert_eq!(
            validate_options(
                &Chamfer {
                    chamfer_type: alias.into(),
                    angle: "45 deg".into(),
                    ..Default::default()
                },
                true,
            )
            .unwrap(),
            ChamferMode::DistanceAndAngle,
            "distance-angle alias {alias:?}"
        );
    }
}

#[test]
fn edge_selection_requires_valid_hex_keys() {
    assert!(parse_edge_refs(&Chamfer::default()).unwrap().is_empty());
    assert!(
        parse_edge_refs(&Chamfer {
            edge_refs: Some(vec!["xx".into()]),
            ..Default::default()
        })
        .is_err()
    );
    assert_eq!(
        parse_edge_refs(&Chamfer {
            edge_refs: Some(vec!["0102".into()]),
            ..Default::default()
        })
        .unwrap(),
        vec![vec![1, 2]]
    );
}
