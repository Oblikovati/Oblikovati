// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the body that the first evaluation takes from the check (#4405).
use super::CheckedBody;
use crate::feature::surfacing_feature::{SurfacingEvalOptions, SurfacingOperation};

fn plane(width: f64) -> SurfacingOperation {
    SurfacingOperation::PrimitivePlane {
        origin: [0.0; 3],
        u_axis: [1.0, 0.0, 0.0],
        v_axis: [0.0, 1.0, 0.0],
        width,
        height: 3.0,
        degree: None,
        spans: None,
    }
}

fn is_kept(checked: &CheckedBody) -> bool {
    checked.0.lock().unwrap().is_some()
}

#[test]
fn the_first_evaluation_takes_the_body_and_the_next_one_builds_it() {
    let options = SurfacingEvalOptions::default();
    let checked = CheckedBody::build(&plane(4.0), &options).unwrap();
    let copy = checked.clone();
    let first = checked.take_or_build(&plane(4.0), &options).unwrap();
    assert!(!is_kept(&copy), "the body stays in memory");
    assert_eq!(copy.take_or_build(&plane(4.0), &options).unwrap(), first);
}

#[test]
fn a_different_input_does_not_get_the_body_of_the_check() {
    let options = SurfacingEvalOptions::default();
    let checked = CheckedBody::build(&plane(4.0), &options).unwrap();
    let wide = plane(9.0);
    let expected = wide.build_body_model_with_options(&options).unwrap();
    assert_eq!(checked.take_or_build(&wide, &options).unwrap(), expected);
}

#[test]
fn an_operation_without_a_body_is_refused() {
    let cause = CheckedBody::build(&plane(-1.0), &SurfacingEvalOptions::default());
    assert!(cause.unwrap_err().contains("validation"));
}
