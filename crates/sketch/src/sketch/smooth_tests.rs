// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    parameter::ParameterCollection,
    sketch::{PlanarConstraint, SketchConstraintId, SketchSpline2D},
    units::UnitsOfMeasure,
};
use oblikovati_api::types::SPLINE_FIT_CHORD;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

fn add_fit_spline(sketch: &mut Sketch2D, id: u64, pts: &[(u64, [f64; 2])]) -> SketchEntityId {
    let mut ids = Vec::new();
    for &(pid, pos) in pts {
        let eid = SketchEntityId(pid);
        sketch.add_point(eid, pos).unwrap();
        ids.push(eid);
    }
    let sid = SketchEntityId(id);
    let spline = SketchSpline2D::new(
        sid,
        ids,
        false,
        SketchSplineKind::Fit {
            method: SPLINE_FIT_CHORD,
        },
    )
    .unwrap();
    sketch.add_spline(spline).unwrap();
    sid
}

#[test]
fn smooth_two_splines_reduces_dof_by_two_and_converges() {
    let mut sketch = Sketch2D::default();
    let a = add_fit_spline(
        &mut sketch,
        5,
        &[(2, [0., 0.]), (3, [0.8, -0.4]), (4, [1.8, 0.])],
    );
    let b = add_fit_spline(
        &mut sketch,
        9,
        &[(6, [1.8, 0.]), (7, [2.0, -1.0]), (8, [3.0, -1.5])],
    );
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Coincident {
                points: [SketchEntityId(4), SketchEntityId(6)],
            },
        )
        .unwrap();
    let params = ParameterCollection::new(UnitsOfMeasure::default());
    let dof_before = sketch.analyze(&params, 1e-9).unwrap().degrees_of_freedom;
    sketch
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::Smooth { curves: [a, b] },
        )
        .unwrap();
    let after = sketch
        .solve_preserving_smooth(&params, &[], [a, b], SolveOptions::default())
        .unwrap()
        .expect("expected preserved smooth solution");
    let dof_after = after.analyze(&params, 1e-9).unwrap().degrees_of_freedom;
    assert_eq!(dof_before - dof_after, 2);
    let p3_after = after.point(SketchEntityId(3)).unwrap().position;
    assert!((p3_after[0] - 0.8).hypot(p3_after[1] + 0.4) > 1e-3);
}

#[test]
fn smooth_adjacent_splines_and_fixed_reapply() {
    let mut sketch = Sketch2D::default();
    let a = add_fit_spline(
        &mut sketch,
        5,
        &[(2, [-4., 0.]), (3, [-2., 2.]), (4, [0., 0.])],
    );
    let b = add_fit_spline(
        &mut sketch,
        9,
        &[(6, [0., 0.]), (7, [2., 0.5]), (8, [4., 2.])],
    );
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Coincident {
                points: [SketchEntityId(4), SketchEntityId(6)],
            },
        )
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::Smooth { curves: [a, b] },
        )
        .unwrap();
    let params = ParameterCollection::new(UnitsOfMeasure::default());
    let cand = sketch
        .solve_preserving_smooth(&params, &[], [a, b], SolveOptions::default())
        .unwrap()
        .expect("expected preserved smooth solution");
    eprintln!(
        "adjacent: A=[{:?}, {:?}, {:?}] B=[{:?}, {:?}, {:?}]",
        cand.point(SketchEntityId(2)).unwrap().position,
        cand.point(SketchEntityId(3)).unwrap().position,
        cand.point(SketchEntityId(4)).unwrap().position,
        cand.point(SketchEntityId(6)).unwrap().position,
        cand.point(SketchEntityId(7)).unwrap().position,
        cand.point(SketchEntityId(8)).unwrap().position,
    );
    let b_mid = cand.point(SketchEntityId(7)).unwrap().position;
    assert!((b_mid[0] - 2.).hypot(b_mid[1] - 0.5) > 1e-2);
    let a_mid = cand.point(SketchEntityId(3)).unwrap().position;
    assert!(
        a_mid[1] > 1.0,
        "expected spline A arch to stay above y=1, got {a_mid:?}"
    );
    let j = cand.point(SketchEntityId(4)).unwrap().position;
    assert!(
        j[0].hypot(j[1]) < 1e-3,
        "expected junction near origin, got {j:?}"
    );

    // Fix all fit points after Smooth is satisfied, then re-solve with Smooth (smooth-11).
    let mut fixed = cand.clone();
    for (i, pid) in [2_u64, 3, 4, 6, 7, 8].into_iter().enumerate() {
        let pos = fixed.point(SketchEntityId(pid)).unwrap().position;
        fixed
            .add_constraint(
                SketchConstraintId(10 + i as u64),
                PlanarConstraint::Fix {
                    point: SketchEntityId(pid),
                    position: pos,
                },
            )
            .unwrap();
    }
    let re = fixed
        .solve(&params, SolveOptions::default(), || false)
        .unwrap();
    assert_eq!(re.numerical().termination, SolveTermination::Converged);
}

#[test]
fn smooth_line_and_arc_with_spline_keep_first_curve_and_reshape_spline() {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [-3., 0.]).unwrap();
    sketch.add_point(SketchEntityId(2), [0., 0.]).unwrap();
    sketch
        .add_line(SketchEntityId(3), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    let s = add_fit_spline(
        &mut sketch,
        7,
        &[(4, [0., 0.]), (5, [2., 1.]), (6, [4., 0.])],
    );
    sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Coincident {
                points: [SketchEntityId(2), SketchEntityId(4)],
            },
        )
        .unwrap();
    sketch
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::Smooth {
                curves: [SketchEntityId(3), s],
            },
        )
        .unwrap();
    let params = ParameterCollection::new(UnitsOfMeasure::default());
    let out = sketch
        .solve_preserving_smooth(
            &params,
            &[],
            [SketchEntityId(3), s],
            SolveOptions::default(),
        )
        .unwrap()
        .expect("expected preserved smooth line-spline solution");
    let p1 = out.point(SketchEntityId(1)).unwrap().position;
    let p2 = out.point(SketchEntityId(2)).unwrap().position;
    assert!((p1[0] + 3.).hypot(p1[1]) < 1e-6);
    assert!(p2[0].hypot(p2[1]) < 1e-6);
    let mid = out.point(SketchEntityId(5)).unwrap().position;
    assert!((mid[1] - 1.).abs() > 1e-2);

    let mut arc_sketch = Sketch2D::default();
    arc_sketch
        .add_point(SketchEntityId(1), [-2., -1.5])
        .unwrap();
    arc_sketch.add_point(SketchEntityId(2), [-4., 0.]).unwrap();
    arc_sketch.add_point(SketchEntityId(3), [0., 0.]).unwrap();
    arc_sketch
        .add_arc(
            SketchEntityId(4),
            SketchEntityId(1),
            [SketchEntityId(2), SketchEntityId(3)],
            false,
        )
        .unwrap();
    let s2 = add_fit_spline(
        &mut arc_sketch,
        8,
        &[(5, [0., 0.]), (6, [2., 1.]), (7, [4., 0.])],
    );
    arc_sketch
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Coincident {
                points: [SketchEntityId(3), SketchEntityId(5)],
            },
        )
        .unwrap();
    arc_sketch
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::Smooth {
                curves: [SketchEntityId(4), s2],
            },
        )
        .unwrap();
    let arc_out = arc_sketch
        .solve_preserving_smooth(
            &params,
            &[],
            [SketchEntityId(4), s2],
            SolveOptions::default(),
        )
        .unwrap()
        .expect("expected preserved smooth arc-spline solution");
    let c = arc_out.point(SketchEntityId(1)).unwrap().position;
    eprintln!(
        "arc-spline: c={:?} s={:?} e={:?} sp=[{:?}, {:?}, {:?}]",
        c,
        arc_out.point(SketchEntityId(2)).unwrap().position,
        arc_out.point(SketchEntityId(3)).unwrap().position,
        arc_out.point(SketchEntityId(5)).unwrap().position,
        arc_out.point(SketchEntityId(6)).unwrap().position,
        arc_out.point(SketchEntityId(7)).unwrap().position,
    );
    assert!((c[0] + 2.).hypot(c[1] + 1.5) < 1e-6);
}

#[test]
fn smooth_junction_accepts_transitive_and_geometric_coincidence_and_rejects_disjoint() {
    let mut sketch = Sketch2D::default();
    let a = add_fit_spline(
        &mut sketch,
        5,
        &[(2, [0.0, 0.0]), (3, [1.0, 0.5]), (4, [2.0, 0.0])],
    );
    let b = add_fit_spline(
        &mut sketch,
        9,
        &[(6, [2.0, 0.0]), (7, [3.0, -0.5]), (8, [4.0, 0.0])],
    );
    // Geometrically coincident endpoints at (2.0, 0.0) without explicit Coincident constraint.
    let j_geo = sketch
        .smooth_junction([a, b])
        .expect("geometrically coincident endpoints must resolve");
    assert_eq!(j_geo.endpoints, [SketchEntityId(4), SketchEntityId(6)]);

    // Transitive coincidence through a third point when endpoints are slightly separated.
    let mut trans = Sketch2D::default();
    let sa = add_fit_spline(
        &mut trans,
        5,
        &[(2, [0.0, 0.0]), (3, [1.0, 0.5]), (4, [2.0, 0.0])],
    );
    let sb = add_fit_spline(
        &mut trans,
        9,
        &[(6, [2.1, 0.0]), (7, [3.0, -0.5]), (8, [4.0, 0.0])],
    );
    trans.add_point(SketchEntityId(10), [2.0, 0.0]).unwrap();
    trans
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Coincident {
                points: [SketchEntityId(4), SketchEntityId(10)],
            },
        )
        .unwrap();
    trans
        .add_constraint(
            SketchConstraintId(2),
            PlanarConstraint::Coincident {
                points: [SketchEntityId(10), SketchEntityId(6)],
            },
        )
        .unwrap();
    let j_trans = trans
        .smooth_junction([sa, sb])
        .expect("transitively coincident endpoints must resolve");
    assert_eq!(j_trans.endpoints, [SketchEntityId(4), SketchEntityId(6)]);

    // Truly disjoint line must still be rejected.
    trans.add_point(SketchEntityId(20), [10.0, 10.0]).unwrap();
    trans.add_point(SketchEntityId(21), [12.0, 10.0]).unwrap();
    trans
        .add_line(SketchEntityId(22), [SketchEntityId(20), SketchEntityId(21)])
        .unwrap();
    assert!(trans.smooth_junction([sb, SketchEntityId(22)]).is_none());
}
