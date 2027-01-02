// SPDX-License-Identifier: GPL-2.0-only

use super::{ResidualEvidence, SolveError, checked};
use crate::residual::{ResidualBlock, ResidualEvaluation, ResidualTolerance, ResidualValueUnit};

use crate::row_scaling::RowScale;
pub(super) struct ScaledEvaluation {
    pub residuals: Vec<f64>,
    pub jacobian: Vec<Vec<(usize, f64)>>,
    pub weights: Vec<RowScale>,
    pub model_scale: f64,
    pub domains: Vec<ResidualTolerance>,
}

pub(super) fn model_scale(values: &[f64]) -> f64 {
    let scale = values
        .iter()
        .fold(0.0_f64, |scale, value| scale.max(value.abs()));
    if scale == 0.0 { 1.0 } else { scale }
}

pub(super) fn scale_evaluation(
    evaluation: &ResidualEvaluation,
    model_scale: f64,
    blocks: &[ResidualBlock<'_>],
) -> Result<ScaledEvaluation, SolveError> {
    let weights = row_weights(evaluation);
    let domains = equation_domains(evaluation, blocks);
    let residuals = scaled_residuals(evaluation, &weights, model_scale, &domains)?;
    let jacobian = working_jacobian(evaluation, &weights, model_scale, &domains)?;
    Ok(ScaledEvaluation {
        residuals,
        jacobian,
        weights,
        model_scale,
        domains,
    })
}

fn row_weights(evaluation: &ResidualEvaluation) -> Vec<RowScale> {
    evaluation
        .sparse_jacobian()
        .iter()
        .map(|row| RowScale::new_sparse(row))
        .collect()
}

pub(super) fn scaled_residuals(
    evaluation: &ResidualEvaluation,
    weights: &[RowScale],
    model_scale: f64,
    domains: &[ResidualTolerance],
) -> Result<Vec<f64>, SolveError> {
    evaluation
        .values()
        .iter()
        .zip(weights)
        .zip(domains)
        .map(|((&value, weight), &domain)| scale_residual(value, weight, model_scale, domain))
        .collect()
}

fn scale_residual(
    value: f64,
    weight: &RowScale,
    model_scale: f64,
    domain: ResidualTolerance,
) -> Result<f64, SolveError> {
    let raw = match domain {
        ResidualTolerance::ModelRelative => weight.displacement(value, model_scale),
        ResidualTolerance::ModelLength => value / model_scale,
        ResidualTolerance::Unitless => value,
    };
    checked(raw, "normalized residual")
}

pub(super) fn norm(values: &[f64]) -> Result<f64, SolveError> {
    checked(
        values.iter().fold(0.0_f64, |norm, &value| {
            if value == 0.0 {
                norm
            } else {
                norm.hypot(value)
            }
        }),
        "residual norm",
    )
}

pub(super) fn infinity_norm(values: &[f64]) -> f64 {
    values
        .iter()
        .fold(0.0_f64, |largest, value| largest.max(value.abs()))
}

pub(super) fn residual_evidence(
    evaluation: &ResidualEvaluation,
    domains: &[ResidualTolerance],
) -> ResidualEvidence {
    let mut evidence = ResidualEvidence::default();
    for (&value, domain) in evaluation.values().iter().zip(domains) {
        match domain {
            ResidualTolerance::ModelLength => record_maximum(&mut evidence.model_length, value),
            ResidualTolerance::Unitless => record_maximum(&mut evidence.unitless, value),
            ResidualTolerance::ModelRelative => evidence.model_relative_rows += 1,
        }
    }
    evidence
}
fn record_maximum(maximum: &mut Option<f64>, value: f64) {
    *maximum = Some(maximum.map_or(value.abs(), |current| current.max(value.abs())));
}

pub(super) fn conflicts(
    evaluation: &ResidualEvaluation,
    residuals: &[f64],
    tolerance: f64,
) -> Vec<usize> {
    let mut sources: Vec<(usize, f64)> = evaluation
        .source_rows()
        .iter()
        .enumerate()
        .map(|(source, rows)| (source, infinity_norm(&residuals[rows.clone()])))
        .filter(|(_, severity)| *severity > tolerance)
        .collect();
    sources.sort_by(|left, right| right.1.total_cmp(&left.1).then(left.0.cmp(&right.0)));
    sources.into_iter().map(|(source, _)| source).collect()
}

fn equation_domains(
    evaluation: &ResidualEvaluation,
    blocks: &[ResidualBlock<'_>],
) -> Vec<ResidualTolerance> {
    blocks
        .iter()
        .zip(evaluation.source_rows())
        .flat_map(|(block, rows)| (0..rows.len()).map(|row| block.source.equation_tolerance(row)))
        .collect()
}

pub(super) fn equation_units(
    evaluation: &ResidualEvaluation,
    blocks: &[ResidualBlock<'_>],
) -> Vec<ResidualValueUnit> {
    blocks
        .iter()
        .zip(evaluation.source_rows())
        .flat_map(|(block, rows)| (0..rows.len()).map(|row| block.source.equation_unit(row)))
        .collect()
}
fn working_jacobian(
    evaluation: &ResidualEvaluation,
    weights: &[RowScale],
    model_scale: f64,
    domains: &[ResidualTolerance],
) -> Result<Vec<Vec<(usize, f64)>>, SolveError> {
    evaluation
        .sparse_jacobian()
        .iter()
        .zip(weights)
        .zip(domains)
        .map(|((row, weight), &domain)| working_jacobian_row(row, weight, model_scale, domain))
        .collect()
}

fn working_jacobian_row(
    row: &[(usize, f64)],
    weight: &RowScale,
    model_scale: f64,
    domain: ResidualTolerance,
) -> Result<Vec<(usize, f64)>, SolveError> {
    match domain {
        ResidualTolerance::ModelRelative => Ok(weight.sparse_row(row)),
        ResidualTolerance::ModelLength => Ok(row.to_vec()),
        ResidualTolerance::Unitless => row
            .iter()
            .map(|&(col, value)| {
                let scaled = checked(value * model_scale, "unitless working derivative")?;
                Ok((col, scaled))
            })
            .collect(),
    }
}
