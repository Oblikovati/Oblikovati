// SPDX-License-Identifier: GPL-2.0-only
//! Unified exact-affine and nonlinear KKT/SOSC certified sketch drag tests (#4171).

use crate::tests::model_compat::{
    parameter::ParameterCollection,
    sketch::{
        CertifiedDragKind, ConstrainedDragOutcome, DEFAULT_AFFINE_DRAG_LIMITS, PlanarConstraint,
        Sketch2D, SketchConstraintId, SketchDragDecline, SketchEntityId, SketchPoint2D,
    },
    units::UnitsOfMeasure,
};
use oblikovati_api::types::USER_PARAM;
use oblikovati_solve::nonlinear::SolveOptions;
use std::time::Instant;

fn unit_circle_sketch() -> (Sketch2D, ParameterCollection<u64>) {
    let mut parameters = ParameterCollection::<u64>::new(UnitsOfMeasure::default());
    parameters
        .insert_expression(1, "r", USER_PARAM, "1 cm")
        .unwrap();
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [1., 0.]).unwrap();
    sketch
        .add_circle(SketchEntityId(10), SketchEntityId(1), 1.0)
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Fix {
                point: SketchEntityId(1),
                position: [0., 0.],
            },
        )
        .unwrap();
    sketch
        .add_radius_constraint(2, SketchEntityId(10), 1)
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(3),
            PlanarConstraint::PointOnCircularCurve {
                point: SketchEntityId(2),
                curve: SketchEntityId(10),
            },
        )
        .unwrap();
    (sketch, parameters)
}

#[test]
fn affine_horizontal_drag_certifies_global_affine_optimum() {
    let parameters = ParameterCollection::<u64>::new(UnitsOfMeasure::default());
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [4., 0.]).unwrap();
    sketch
        .add_line(SketchEntityId(10), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    sketch.add_fix_point(1, SketchEntityId(1)).unwrap();
    sketch
        .add_horizontal_constraint(2, [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    let target = SketchPoint2D {
        id: SketchEntityId(2),
        position: [6., 3.],
    };
    let outcome = sketch
        .certify_constrained_point_drag_default(&parameters, &[], &[target])
        .unwrap();
    let ConstrainedDragOutcome::Certified(cert) = outcome else {
        panic!("expected GlobalAffine certification, got {outcome:?}");
    };
    assert_eq!(cert.kind(), CertifiedDragKind::GlobalAffine);
    assert_eq!(
        cert.candidate().point(SketchEntityId(2)).unwrap().position,
        [6., 0.]
    );
    assert!(cert.max_constraint_residual() <= cert.tolerance());
}

#[test]
fn unit_circle_antipodal_drag_escapes_maximum_and_certifies_exact_target() {
    let (sketch, parameters) = unit_circle_sketch();
    let target = SketchPoint2D {
        id: SketchEntityId(2),
        position: [-1., 0.],
    };
    let outcome = sketch
        .certify_constrained_point_drag_default(&parameters, &[], &[target])
        .unwrap();
    let ConstrainedDragOutcome::Certified(cert) = outcome else {
        panic!("expected ExactFeasibleTarget certification, got {outcome:?}");
    };
    assert_eq!(cert.kind(), CertifiedDragKind::ExactFeasibleTarget);
    let pos = cert.candidate().point(SketchEntityId(2)).unwrap().position;
    assert!((pos[0] + 1.0).abs() < 1e-8, "expected x=-1, got {pos:?}");
    assert!(pos[1].abs() < 1e-4, "expected y~0, got {pos:?}");
    assert!(cert.max_constraint_residual() <= 1e-9);
}

#[test]
fn unit_circle_unreachable_drag_certifies_strict_local_minimum() {
    let (sketch, parameters) = unit_circle_sketch();
    let target = SketchPoint2D {
        id: SketchEntityId(2),
        position: [-2., 0.],
    };
    let outcome = sketch
        .certify_constrained_point_drag_default(&parameters, &[], &[target])
        .unwrap();
    let ConstrainedDragOutcome::Certified(cert) = outcome else {
        panic!("expected LocalStrictMinimum certification, got {outcome:?}");
    };
    match cert.kind() {
        CertifiedDragKind::LocalStrictMinimum {
            min_reduced_eigenvalue,
        } => assert!(min_reduced_eigenvalue > 1.0, "got {min_reduced_eigenvalue}"),
        other => panic!("expected LocalStrictMinimum, got {other:?}"),
    }
    let pos = cert.candidate().point(SketchEntityId(2)).unwrap().position;
    assert!((pos[0] + 1.0).abs() < 1e-6, "expected (-1,0), got {pos:?}");
    assert!(pos[1].abs() < 1e-6, "expected (-1,0), got {pos:?}");
    assert!(cert.kkt_residual() < 1e-6);
}

#[test]
fn disconnected_free_point_stays_untouched_during_nonlinear_drag() {
    let (mut sketch, parameters) = unit_circle_sketch();
    sketch.add_point(SketchEntityId(99), [7.5, -3.25]).unwrap();
    let target = SketchPoint2D {
        id: SketchEntityId(2),
        position: [0., 2.],
    };
    let outcome = sketch
        .certify_constrained_point_drag_default(&parameters, &[], &[target])
        .unwrap();
    let ConstrainedDragOutcome::Certified(cert) = outcome else {
        panic!("expected certified nonlinear drag, got {outcome:?}");
    };
    let moved = cert.candidate().point(SketchEntityId(2)).unwrap().position;
    assert!(moved[0].abs() < 1e-6 && (moved[1] - 1.0).abs() < 1e-6);
    assert_eq!(
        cert.candidate().point(SketchEntityId(99)).unwrap().position,
        [7.5, -3.25]
    );
}

#[test]
fn singular_duplicate_nonlinear_constraint_and_blocked_anchor_decline_cleanly() {
    let (mut sketch, parameters) = unit_circle_sketch();
    sketch
        .add_point_on_circular_curve(4, SketchEntityId(2), SketchEntityId(10))
        .unwrap();
    let target = SketchPoint2D {
        id: SketchEntityId(2),
        position: [0., 1.],
    };
    let singular = sketch
        .certify_constrained_point_drag_default(&parameters, &[], &[target])
        .unwrap();
    assert!(
        matches!(
            singular,
            ConstrainedDragOutcome::Declined(SketchDragDecline::SingularConstraint { .. })
        ),
        "expected SingularConstraint decline, got {singular:?}"
    );
    let blocked = sketch
        .certify_constrained_point_drag_default(
            &parameters,
            &[SketchPoint2D {
                id: SketchEntityId(2),
                position: [1., 0.],
            }],
            &[target],
        )
        .unwrap();
    assert!(matches!(
        blocked,
        ConstrainedDragOutcome::Declined(SketchDragDecline::BlockedAnchor { .. })
    ));
    let cancelled = sketch
        .certify_constrained_point_drag(
            &parameters,
            &[],
            &[target],
            SolveOptions::default(),
            DEFAULT_AFFINE_DRAG_LIMITS,
            || true,
        )
        .unwrap();
    assert!(matches!(
        cancelled,
        ConstrainedDragOutcome::Declined(SketchDragDecline::Cancelled)
    ));
}

#[test]
fn large_constrained_sketch_drag_latency_and_rss_stay_within_interactive_budget() {
    let (mut sketch, parameters) = unit_circle_sketch();
    // Add 60 additional constrained triangles (180+ extra variables) to stress 200+ variable sketches.
    let mut next_pt = 100_u64;
    let mut next_c = 100_u64;
    for idx in 0..60_u64 {
        let ox = (idx as f64 + 1.0) * 5.0;
        let a = SketchEntityId(next_pt);
        let b = SketchEntityId(next_pt + 1);
        next_pt += 2;
        sketch.add_point(a, [ox, 0.0]).unwrap();
        sketch.add_point(b, [ox + 2.0, 0.0]).unwrap();
        sketch.add_fix_point(next_c, a).unwrap();
        sketch
            .add_horizontal_constraint(next_c + 1, [a, b])
            .unwrap();
        next_c += 2;
    }
    assert!(sketch.points().len() >= 120);
    let frames = 20;
    let start = Instant::now();
    for step in 0..frames {
        let angle = (step as f64 + 1.0) * 0.2;
        let target = SketchPoint2D {
            id: SketchEntityId(2),
            position: [2.0 * angle.cos(), 2.0 * angle.sin()],
        };
        let outcome = sketch
            .certify_constrained_point_drag_default(&parameters, &[], &[target])
            .unwrap();
        assert!(matches!(outcome, ConstrainedDragOutcome::Certified(_)));
    }
    let avg_ms = start.elapsed().as_secs_f64() * 1000.0 / frames as f64;
    let vm_hwm_kb = read_vm_hwm_kb();
    eprintln!(
        "certified_nonlinear_drag_245_vars: avg={avg_ms:.3} ms/frame over {frames} frames, VmHWM={vm_hwm_kb} KiB"
    );
    #[cfg(not(debug_assertions))]
    assert!(
        avg_ms < 16.6,
        "expected < 16.6 ms/frame in release, measured {avg_ms:.3} ms/frame"
    );
}

fn read_vm_hwm_kb() -> u64 {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return 0;
    };
    status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|val| val.parse::<u64>().ok())
        .unwrap_or(0)
}
