// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for procedural thin-profile ID derivation, certified roots, and hole rejection.
use super::*;
use crate::feature::thin_feature::ThinFeatureDirection;
use martensite_tkbo::profile_extrusion::{DisplayTolerance, ProfilePlane, ToleranceCap};

fn test_resolution() -> Resolution {
    Resolution::new(
        1e-6,
        1e-6,
        1e-9,
        DisplayTolerance {
            chordal: 1e-2,
            angular: 1e-1,
        },
        ToleranceCap::Refuse(1e-4),
    )
}

#[test]
fn thin_profile_ids_derive_procedurally_from_parent() {
    let a = derived_curve_id(ProfileCurveId(42), ThinCurveRole::OuterOffset, 0);
    let b = derived_curve_id(ProfileCurveId(42), ThinCurveRole::InnerOffset, 0);
    let c = derived_curve_id(ProfileCurveId(99), ThinCurveRole::OuterOffset, 0);
    assert_ne!(a, ProfileCurveId(1));
    assert_ne!(b, ProfileCurveId(2));
    assert_ne!(a, b);
    assert_ne!(a, c);
    assert_eq!(
        a,
        derived_curve_id(ProfileCurveId(42), ThinCurveRole::OuterOffset, 0)
    );
}

#[test]
fn thin_profile_zero_length_line_reports_length_and_threshold() {
    let res = test_resolution();
    let segs = vec![TaggedSeg {
        seg: Seg2D::Line {
            start: [0.0, 0.0],
            end: [1e-9, 0.0],
        },
        parent: ProfileCurveId(7),
        role: ThinCurveRole::PositiveOffset,
        sub_index: 0,
    }];
    let err = offset_chain(
        &segs,
        0.2,
        false,
        ThinCurveRole::PositiveOffset,
        ThinCurveRole::PositiveCornerArc,
        res,
    )
    .unwrap_err();
    assert!(
        err.contains("length") && err.contains("expected >"),
        "{err}"
    );
}

#[test]
fn thin_profile_line_arc_miter_selects_orientation_certified_root() {
    let res = test_resolution();
    let segs = vec![
        TaggedSeg {
            seg: Seg2D::Line {
                start: [0.0, 0.0],
                end: [10.0, 0.0],
            },
            parent: ProfileCurveId(10),
            role: ThinCurveRole::PositiveOffset,
            sub_index: 0,
        },
        TaggedSeg {
            seg: Seg2D::Arc {
                start: [10.0, 0.0],
                end: [15.0, -5.0],
                center: [15.0, 0.0],
                ccw: true,
                radius: 5.0,
            },
            parent: ProfileCurveId(11),
            role: ThinCurveRole::PositiveOffset,
            sub_index: 0,
        },
    ];
    let shifted = offset_chain(
        &segs,
        1.0,
        false,
        ThinCurveRole::PositiveOffset,
        ThinCurveRole::PositiveCornerArc,
        res,
    )
    .unwrap();
    assert_eq!(shifted.len(), 2);
    let corner = shifted[0].seg.end();
    let expected_x = 15.0 - 15.0_f64.sqrt();
    assert!((corner[0] - expected_x).abs() < 1e-9, "got {corner:?}");
    assert!((corner[1] - 1.0).abs() < 1e-9, "got {corner:?}");
}

#[test]
fn thin_profile_circle_rejects_holes() {
    let profile = SketchProfile {
        plane: ProfilePlane {
            origin: [0.0; 3],
            x_direction: [1.0, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        vertices: Vec::new(),
        curves: vec![ProfileCurve::Circle {
            id: ProfileCurveId(11),
            center: [0.0, 0.0],
            radius: 2.0,
        }],
    };
    let sel = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(11),
            reversed: false,
        }],
        holes: vec![vec![SketchDirectedCurve {
            curve: SketchEntityId(12),
            reversed: true,
        }]],
    };
    let thin = ResolvedThinFeature {
        thickness: 0.2,
        direction: ThinFeatureDirection::OneSide,
        thickness2: None,
    };
    let err = build_thin_profile(&profile, &sel, thin, test_resolution()).unwrap_err();
    assert_eq!(err.kind(), Kind::Unsupported);
}
