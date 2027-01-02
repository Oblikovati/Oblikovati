// SPDX-License-Identifier: GPL-2.0-only
//! Each edit reads its own sources.
use super::{CurveReshape, IsoLine};
use crate::surfacing::{
    NurbsCurve3D,
    curve_tools::reshape::{ChainFit, RailTransform},
    primary_surfaces::NurbsSurfacePatch,
};

fn line(from: [f64; 3], to: [f64; 3]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(1, vec![from, to], None).expect("line")
}

fn square() -> NurbsSurfacePatch {
    let grid = vec![
        vec![[0.0; 3], [0.0, 4.0, 0.0]],
        vec![[2.0, 0.0, 0.0], [2.0, 4.0, 0.0]],
    ];
    let knots = || vec![0.0, 0.0, 1.0, 1.0];
    NurbsSurfacePatch::new(1, 1, knots(), knots(), grid, None).expect("square")
}

#[test]
fn a_copy_of_an_isoparametric_curve_is_on_the_surface() {
    let copy = |constant_v| {
        let iso = Some(IsoLine {
            constant_v,
            at: 0.25,
        });
        CurveReshape::Duplicate { iso }
            .made_from(&[], Some(&square()))
            .expect("copy")
    };
    assert_eq!(
        copy(false).control_points,
        [[0.5, 0.0, 0.0], [0.5, 4.0, 0.0]]
    );
    assert_eq!(
        copy(true).control_points,
        [[0.0, 1.0, 0.0], [2.0, 1.0, 0.0]]
    );
}

#[test]
fn a_copy_of_a_curve_is_the_same_curve() {
    let source = line([0.0; 3], [1.0, 0.0, 0.0]);
    let sources = [source.clone()];
    let copy = CurveReshape::Duplicate { iso: None }.made_from(&sources, None);
    assert_eq!(copy.expect("copy"), source);
}

#[test]
fn a_missing_source_is_refused() {
    let rails = CurveReshape::ToRails {
        transform: RailTransform::Translate,
        params: [None; 2],
    };
    let fit = ChainFit {
        degree: 3,
        spans: 1,
        tolerance: None,
    };
    let one = [line([0.0; 3], [1.0, 0.0, 0.0])];
    let iso = Some(IsoLine {
        constant_v: true,
        at: 0.5,
    });
    for refused in [
        rails.made_from(&one, None),
        CurveReshape::Fit { fit }.made_from(&[], None),
        CurveReshape::Duplicate { iso }.made_from(&one, None),
    ] {
        assert!(refused.expect_err("refused").contains("expected"));
    }
}
