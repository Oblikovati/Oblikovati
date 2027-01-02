// SPDX-License-Identifier: GPL-2.0-only
//! Scaling regression for issue #4354: chained polygon lines with coincident constraints.
use crate::{
    parameter::ParameterCollection,
    sketch::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId},
    units::UnitsOfMeasure,
};
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use std::f64::consts::TAU;
use std::time::Instant;

/// The fastest of the ten steps up to `side`. One step takes less than 10 ms, thus one
/// interruption by the system made a single sample too slow in CI (#4430).
fn fastest_of_ten(step_times: &[f64], side: usize) -> f64 {
    let steps = &step_times[side - 10..side];
    steps.iter().copied().fold(f64::INFINITY, f64::min)
}

#[test]
fn chained_160_gon_with_coincident_constraints_scales_without_cubic_blowup() {
    let params = ParameterCollection::<u64>::new(UnitsOfMeasure::default());
    let options = SolveOptions::default();
    let mut sketch = Sketch2D::default();
    let mut next_entity = 1_u64;
    let mut next_constraint = 1_u64;
    let radius = 6.0_f64;
    let total_sides = 160_usize;
    let mut prev_end: Option<SketchEntityId> = None;
    let mut first_start: Option<SketchEntityId> = None;
    let mut pairs: Vec<(SketchEntityId, SketchEntityId)> = Vec::with_capacity(total_sides);
    let mut step_times = Vec::with_capacity(total_sides);
    let started_all = Instant::now();

    for i in 0..total_sides {
        let a0 = TAU * (i as f64) / (total_sides as f64);
        let a1 = TAU * ((i + 1) as f64) / (total_sides as f64);
        let p0 = [radius * a0.cos() + 1e-4, radius * a0.sin() - 1e-4];
        let p1 = [radius * a1.cos(), radius * a1.sin()];

        let step_start = Instant::now();
        let s_id = SketchEntityId(next_entity);
        next_entity += 1;
        let e_id = SketchEntityId(next_entity);
        next_entity += 1;
        let l_id = SketchEntityId(next_entity);
        next_entity += 1;
        sketch.add_defining_point(s_id, p0).unwrap();
        sketch.add_defining_point(e_id, p1).unwrap();
        sketch.add_line(l_id, [s_id, e_id]).unwrap();
        let solved_after_line = sketch.solve(&params, options, || false).unwrap();
        assert_eq!(
            solved_after_line.numerical().termination,
            SolveTermination::Converged
        );
        sketch = solved_after_line.into_candidate();

        if let Some(prev) = prev_end {
            let c_id = SketchConstraintId(next_constraint);
            next_constraint += 1;
            sketch
                .add_constraint(
                    c_id,
                    PlanarConstraint::Coincident {
                        points: [prev, s_id],
                    },
                )
                .unwrap();
            pairs.push((prev, s_id));
            let solved_after_c = sketch.solve(&params, options, || false).unwrap();
            assert_eq!(
                solved_after_c.numerical().termination,
                SolveTermination::Converged
            );
            sketch = solved_after_c.into_candidate();
        } else {
            first_start = Some(s_id);
        }
        prev_end = Some(e_id);

        step_times.push(step_start.elapsed().as_secs_f64());
    }
    let closing = (prev_end.unwrap(), first_start.unwrap());
    sketch
        .add_constraint(
            SketchConstraintId(next_constraint),
            PlanarConstraint::Coincident {
                points: [closing.0, closing.1],
            },
        )
        .unwrap();
    pairs.push(closing);
    let final_solve = sketch.solve(&params, options, || false).unwrap();
    assert_eq!(
        final_solve.numerical().termination,
        SolveTermination::Converged
    );
    // 160 lines = 320 points = 640 variables; 160 coincident constraints = 320 independent equations -> 320 DOF.
    assert_eq!(final_solve.numerical().structure.variables, 640);
    assert_eq!(final_solve.numerical().structure.equations, 320);
    assert_eq!(final_solve.numerical().structure.rank, 320);
    assert_eq!(final_solve.numerical().structure.degrees_of_freedom, 320);
    let solved_sketch = final_solve.into_candidate();
    for (a, b) in pairs {
        let pa = solved_sketch.point(a).unwrap().position;
        let pb = solved_sketch.point(b).unwrap().position;
        let gap = (pa[0] - pb[0]).hypot(pa[1] - pb[1]);
        assert!(gap < 1e-9, "coincident gap {gap} between {a:?} and {b:?}");
    }
    let total_s = started_all.elapsed().as_secs_f64();
    let step_40 = fastest_of_ten(&step_times, 40);
    let step_160 = fastest_of_ten(&step_times, 160);
    // Cubic scaling from 40 -> 160 sides would be 64x; linear scaling is ~4x.
    assert!(
        step_160 < step_40.max(1e-4) * 16.0,
        "non-linear scaling blowup: step_40={step_40:.4}s, step_160={step_160:.4}s"
    );
    // Previously 100 sides took 127.5s in debug mode (~500s+ for 160 sides).
    assert!(
        total_s < 5.0,
        "160-gon build took {total_s:.2}s, expected < 5s even in debug mode"
    );
}
