// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::{ClassAContinuityTolerances, ContinuityOrder};

/// A cubic that ends 0.1 cm from the plane y = 0 and is not square to it.
fn curve() -> NurbsCurve3D {
    let cvs = vec![
        [0.0, 6.0, 1.0],
        [1.0, 4.0, 0.5],
        [1.5, 2.0, 0.4],
        [2.5, 0.1, 0.0],
    ];
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsCurve3D::from_explicit(3, cvs, None, knots).unwrap()
}

fn align(continuity: ContinuityOrder) -> SymmetryAlign {
    SymmetryAlign {
        plane: SymmetryPlane::new([0.0; 3], [0.0, 1.0, 0.0]).unwrap(),
        edge: None,
        continuity,
        project_position: true,
        tangent_scale: 1.0,
    }
}

#[test]
fn the_nearest_end_gets_each_continuity_with_the_image() {
    use ContinuityOrder::{G0Position, G1Tangent, G2Curvature, G3CurvatureRate};
    let limits = ClassAContinuityTolerances::default();
    for order in [G0Position, G1Tangent, G2Curvature, G3CurvatureRate] {
        let align = align(order);
        let end = nearest_end(&curve(), &align.plane);
        assert_eq!(end, CurveEnd::End);
        let before = measure_mirrored_end(&curve(), end, &align.plane);
        assert!(!before.meets(G0Position, limits), "{before:?}");
        let aligned = align_curve_to_mirror(&curve(), end, &align).unwrap();
        let joint = measure_mirrored_end(&aligned, end, &align.plane);
        assert!(joint.meets(order, limits), "{order:?}: {joint:?}");
    }
}

#[test]
fn only_the_cvs_at_the_selected_end_move() {
    let tangent = align(ContinuityOrder::G1Tangent);
    let aligned = align_curve_to_mirror(&curve(), CurveEnd::Start, &tangent).unwrap();
    assert_eq!(aligned.control_points[2..], curve().control_points[2..]);
    let [first, second, ..] = aligned.control_points[..] else {
        panic!("{aligned:?}")
    };
    assert_eq!(first, [0.0, 0.0, 1.0]);
    assert_eq!([second[0], second[2]], [0.0, 1.0]);
}

#[test]
fn a_curve_that_the_alignment_cannot_change_is_refused() {
    let line = NurbsCurve3D::line([0.0, 1.0, 0.0], [0.0, 3.0, 0.0]);
    let curvature = align(ContinuityOrder::G2Curvature);
    let cause = align_curve_to_mirror(&line, CurveEnd::Start, &curvature).unwrap_err();
    assert!(cause.contains("insufficient free CVs"), "{cause}");

    let mut weighted = curve();
    weighted.weights = Some(vec![1.0, 1.0, 2.0, 1.0]);
    let cause = align_curve_to_mirror(&weighted, CurveEnd::End, &curvature).unwrap_err();
    assert!(cause.contains("weight 2"), "{cause}");
    assert!(
        align_curve_to_mirror(
            &weighted,
            CurveEnd::End,
            &align(ContinuityOrder::G0Position)
        )
        .is_ok()
    );

    let mut closed = curve();
    closed.periodic = true;
    let cause = align_curve_to_mirror(&closed, CurveEnd::Start, &curvature).unwrap_err();
    assert!(cause.contains("closed curve"), "{cause}");
}
