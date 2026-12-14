// SPDX-License-Identifier: GPL-2.0-only
//! Scaling and multi-component exactness regressions for issue #4354.
use oblikovati_solve::{
    ad::DualNumber,
    diagnostics::{ConstraintStatus, analyze_structure, coordinate_freedoms, redundant_sources},
    nonlinear::{SolveOptions, SolveTermination, solve_constraints},
    residual::{ResidualBlock, ResidualError, ResidualSource, evaluate_residuals},
};
use std::time::Instant;

struct CoincidentPair;
impl ResidualSource for CoincidentPair {
    fn evaluate(&self, variables: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
        Ok(vec![
            variables[0].minus(&variables[2])?,
            variables[1].minus(&variables[3])?,
        ])
    }
}

#[test]
fn multi_component_diagnostics_preserve_rank_redundancy_and_freedoms() {
    // Component 0: points 0 and 1 coincident TWICE (redundant), Component 1: points 2 and 3 coincident once.
    let values = [1.0, 2.0, 1.0, 2.0, 5.0, 6.0, 5.0, 6.0, 9.0, 10.0];
    let v0 = [0, 1, 2, 3];
    let v1 = [4, 5, 6, 7];
    let blocks = [
        ResidualBlock {
            source: &CoincidentPair,
            variables: &v0,
            equations: 2,
        },
        ResidualBlock {
            source: &CoincidentPair,
            variables: &v0,
            equations: 2,
        },
        ResidualBlock {
            source: &CoincidentPair,
            variables: &v1,
            equations: 2,
        },
    ];
    let eval = evaluate_residuals(&values, &blocks).unwrap();
    let structure = analyze_structure(&eval, 1e-9).unwrap();
    assert_eq!(structure.variables, 10);
    assert_eq!(structure.equations, 6);
    assert_eq!(structure.rank, 4);
    assert_eq!(structure.degrees_of_freedom, 6);
    assert_eq!(structure.redundant_equations, 2);
    assert_eq!(structure.status, ConstraintStatus::OverConstrained);
    assert_eq!(redundant_sources(&eval, 1e-9).unwrap(), vec![0, 1]);
    let movable = coordinate_freedoms(&eval, 1e-9, 1e-6).unwrap();
    assert_eq!(movable, vec![true; 10]);
}

#[test]
fn chained_160_coincident_pairs_solve_in_linear_time() {
    let sides = 160_usize;
    let mut values = Vec::with_capacity(sides * 4);
    let mut var_lists: Vec<[usize; 4]> = Vec::with_capacity(sides);
    for i in 0..sides {
        let x = i as f64;
        values.extend_from_slice(&[x + 1e-3, -x - 1e-3, x, -x]);
        let base = i * 4;
        var_lists.push([base, base + 1, base + 2, base + 3]);
    }
    let blocks: Vec<ResidualBlock<'_>> = var_lists
        .iter()
        .map(|vars| ResidualBlock {
            source: &CoincidentPair,
            variables: vars,
            equations: 2,
        })
        .collect();
    let options = SolveOptions::default();
    let started = Instant::now();
    let result = solve_constraints(&values, &blocks, options, || false).unwrap();
    let elapsed_s = started.elapsed().as_secs_f64();
    assert_eq!(result.termination, SolveTermination::Converged);
    assert!(result.relative_residual <= options.relative_tolerance);
    assert_eq!(result.structure.variables, 640);
    assert_eq!(result.structure.equations, 320);
    assert_eq!(result.structure.rank, 320);
    assert_eq!(result.structure.degrees_of_freedom, 320);
    for i in 0..sides {
        let base = i * 4;
        assert!((result.values[base] - result.values[base + 2]).abs() < 1e-7);
        assert!((result.values[base + 1] - result.values[base + 3]).abs() < 1e-7);
    }
    assert!(
        elapsed_s < 2.0,
        "160 coincident pairs solve took {elapsed_s:.3}s, expected < 2.0s even in debug mode"
    );
}
