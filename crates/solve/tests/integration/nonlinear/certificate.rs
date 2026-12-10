// SPDX-License-Identifier: GPL-2.0-only
//! Certification tests for rank-aware nonlinear KKT + SOSC preference optimization (#4171).

use oblikovati_solve::{
    ad::DualNumber,
    nonlinear::{
        CertificateOptions, NonlinearPreferenceDecline, NonlinearPreferenceOutcome,
        PreferenceOptimumKind, certify_nonlinear_preference,
    },
    residual::{ResidualBlock, ResidualError, ResidualSource},
};

struct UnitCircle;
impl ResidualSource for UnitCircle {
    fn evaluate(&self, v: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
        let x2 = v[0].product(&v[0])?;
        let y2 = v[1].product(&v[1])?;
        Ok(vec![x2.plus(&y2)?.shifted(-1.0)?])
    }
}

struct SingularCircleSquared;
impl ResidualSource for SingularCircleSquared {
    fn evaluate(&self, v: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
        let r = v[0]
            .product(&v[0])?
            .plus(&v[1].product(&v[1])?)?
            .shifted(-1.0)?;
        Ok(vec![r.product(&r)?])
    }
}

struct HorizontalYZero;
impl ResidualSource for HorizontalYZero {
    fn evaluate(&self, v: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
        Ok(vec![v[1].clone()])
    }
}

struct CubicInflection;
impl ResidualSource for CubicInflection {
    fn evaluate(&self, v: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
        let x3 = v[0].product(&v[0])?.product(&v[0])?;
        Ok(vec![v[1].minus(&x3)?])
    }
}

struct HyperbolicSaddle;
impl ResidualSource for HyperbolicSaddle {
    fn evaluate(&self, v: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
        Ok(vec![v[2].minus(&v[0].product(&v[1])?)?])
    }
}

fn blk<'a>(source: &'a dyn ResidualSource, variables: &'a [usize]) -> ResidualBlock<'a> {
    ResidualBlock {
        source,
        variables,
        equations: 1,
    }
}

#[test]
fn unit_circle_counterexample_escapes_maximum_and_reaches_exact_target() {
    let src = UnitCircle;
    let blocks = [blk(&src, &[0, 1])];
    let bounds = [[-10.0, 10.0], [-10.0, 10.0]];
    let outcome = certify_nonlinear_preference(
        &[1.0, 0.0],
        &blocks,
        &[],
        &[(0, -1.0)],
        &bounds,
        CertificateOptions::default(),
        || false,
    )
    .expect("certify unit circle counterexample");
    let NonlinearPreferenceOutcome::Certified(cert) = outcome else {
        panic!("expected ExactFeasibleTarget at (-1, 0), got {outcome:?}");
    };
    assert_eq!(cert.kind, PreferenceOptimumKind::ExactFeasibleTarget);
    assert!((cert.values[0] - (-1.0)).abs() < 1e-9);
    // At a quadratic tangency x^2 + y^2 = 1 with x = -1, |y^2| <= 1e-10 implies |y| <= 1e-5.
    assert!(cert.values[1].abs() < 1e-4);
    assert!(cert.residual_upper < 1e-9);
}

#[test]
fn unit_circle_unreachable_target_certifies_strict_local_minimum_with_positive_sosc() {
    let src = UnitCircle;
    let blocks = [blk(&src, &[0, 1])];
    let bounds = [[-10.0, 10.0], [-10.0, 10.0]];
    let outcome = certify_nonlinear_preference(
        &[1.0, 0.0],
        &blocks,
        &[],
        &[(0, -2.0), (1, 0.0)],
        &bounds,
        CertificateOptions::default(),
        || false,
    )
    .expect("certify unreachable circle target");
    let NonlinearPreferenceOutcome::Certified(cert) = outcome else {
        panic!("expected LocalStrictMinimum at (-1, 0), got {outcome:?}");
    };
    assert_eq!(cert.kind, PreferenceOptimumKind::LocalStrictMinimum);
    assert!((cert.values[0] - (-1.0)).abs() < 1e-8);
    assert!(cert.values[1].abs() < 1e-8);
    assert!(cert.kkt_residual < 1e-7);
    let mu_min = cert
        .min_reduced_hessian_eigenvalue
        .expect("SOSC eigenvalue");
    assert!(
        (mu_min - 2.0).abs() < 1e-4,
        "expected H_Z = 2.0 at (-1,0) for target (-2,0), got {mu_min}"
    );
}

#[test]
fn unit_circle_maximum_without_escape_declines_non_minimal_stationary() {
    let src = UnitCircle;
    let blocks = [blk(&src, &[0, 1])];
    let bounds = [[-10.0, 10.0], [-10.0, 10.0]];
    let opts = CertificateOptions {
        max_escape_restarts: 0,
        ..CertificateOptions::default()
    };
    let outcome = certify_nonlinear_preference(
        &[1.0, 0.0],
        &blocks,
        &[],
        &[(0, -1.0)],
        &bounds,
        opts,
        || false,
    )
    .expect("evaluate maximum");
    match outcome {
        NonlinearPreferenceOutcome::Declined(
            NonlinearPreferenceDecline::NonMinimalStationary { min_eigenvalue },
        ) => {
            assert!(
                (min_eigenvalue - (-2.0)).abs() < 1e-4,
                "expected H_Z = -2.0 at maximum (1,0), got {min_eigenvalue}"
            );
        }
        other => panic!("expected NonMinimalStationary decline, got {other:?}"),
    }
}

#[test]
fn singular_cusp_declines_as_singular_constraint() {
    let src = SingularCircleSquared;
    let blocks = [blk(&src, &[0, 1])];
    let bounds = [[-10.0, 10.0], [-10.0, 10.0]];
    let outcome = certify_nonlinear_preference(
        &[1.0, 0.0],
        &blocks,
        &[],
        &[(0, 2.0)],
        &bounds,
        CertificateOptions::default(),
        || false,
    )
    .expect("evaluate singular cusp");
    assert!(matches!(
        outcome,
        NonlinearPreferenceOutcome::Declined(NonlinearPreferenceDecline::SingularConstraint {
            rows: 1,
            rank: 0
        })
    ));
}

#[test]
fn horizontal_line_dragged_diagonally_certifies_local_strict_minimum() {
    let src = HorizontalYZero;
    let blocks = [blk(&src, &[0, 1])];
    let bounds = [[-100.0, 100.0], [-100.0, 100.0]];
    let outcome = certify_nonlinear_preference(
        &[10.0, 0.0],
        &blocks,
        &[],
        &[(0, 15.0), (1, 7.0)],
        &bounds,
        CertificateOptions::default(),
        || false,
    )
    .expect("certify diagonal drag on horizontal line");
    let NonlinearPreferenceOutcome::Certified(cert) = outcome else {
        panic!("expected LocalStrictMinimum at (15, 0), got {outcome:?}");
    };
    assert_eq!(cert.kind, PreferenceOptimumKind::LocalStrictMinimum);
    assert!((cert.values[0] - 15.0).abs() < 1e-9);
    assert!(cert.values[1].abs() < 1e-9);
    assert!((cert.min_reduced_hessian_eigenvalue.unwrap() - 1.0).abs() < 1e-6);
}

#[test]
fn hyperbolic_saddle_declines_non_minimal_stationary_when_escape_disabled() {
    let src = HyperbolicSaddle;
    let blocks = [blk(&src, &[0, 1, 2])];
    let bounds = [[-10.0, 10.0], [-10.0, 10.0], [-10.0, 10.0]];
    let opts = CertificateOptions {
        max_escape_restarts: 0,
        ..CertificateOptions::default()
    };
    let outcome = certify_nonlinear_preference(
        &[0.0, 0.0, 0.0],
        &blocks,
        &[],
        &[(2, 2.0)],
        &bounds,
        opts,
        || false,
    )
    .expect("evaluate hyperbolic saddle");
    assert!(matches!(
        outcome,
        NonlinearPreferenceOutcome::Declined(NonlinearPreferenceDecline::NonMinimalStationary {
            min_eigenvalue
        }) if min_eigenvalue < -1.5
    ));
}

#[test]
fn cubic_inflection_zero_curvature_declines_indeterminate_curvature() {
    let src = CubicInflection;
    let blocks = [blk(&src, &[0, 1])];
    let bounds = [[-10.0, 10.0], [-10.0, 10.0]];
    let outcome = certify_nonlinear_preference(
        &[0.0, 0.0],
        &blocks,
        &[],
        &[(1, 1.0)],
        &bounds,
        CertificateOptions::default(),
        || false,
    )
    .expect("evaluate cubic inflection");
    assert!(matches!(
        outcome,
        NonlinearPreferenceOutcome::Declined(
            NonlinearPreferenceDecline::IndeterminateCurvature { .. }
        )
    ));
}

#[test]
fn locked_coordinates_decline_unavailable_and_outside_domain_declines() {
    let src = HorizontalYZero;
    let blocks = [blk(&src, &[0, 1])];
    let bounds = [[-10.0, 10.0], [-10.0, 10.0]];
    let locked = certify_nonlinear_preference(
        &[1.0, 0.0],
        &blocks,
        &[(0, 1.0)],
        &[(0, 5.0)],
        &bounds,
        CertificateOptions::default(),
        || false,
    )
    .expect("locked coordinate");
    assert!(matches!(
        locked,
        NonlinearPreferenceOutcome::Declined(NonlinearPreferenceDecline::UnavailableCoordinate {
            free_directions: 0
        })
    ));
    let out_of_box = certify_nonlinear_preference(
        &[1.0, 0.0],
        &blocks,
        &[],
        &[(0, 25.0), (1, 1.0)],
        &bounds,
        CertificateOptions::default(),
        || false,
    )
    .expect("outside domain");
    assert!(matches!(
        out_of_box,
        NonlinearPreferenceOutcome::Declined(NonlinearPreferenceDecline::OutsideDomain {
            index: 0,
            ..
        })
    ));
}
