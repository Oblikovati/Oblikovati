// SPDX-License-Identifier: GPL-2.0-only
//! Interval Krawczyk inclusion and infinity-norm contraction test.
use super::Enclosure;

pub(super) struct RootRow {
    pub value: [f64; 2],
    pub jacobian: Vec<[f64; 2]>,
}
impl From<&super::super::SketchIntervalEquation> for RootRow {
    fn from(row: &super::super::SketchIntervalEquation) -> Self {
        Self {
            value: row.value,
            jacobian: row.jacobian.clone(),
        }
    }
}

pub(super) struct RootCheck {
    pub enclosure: Vec<[f64; 2]>,
    pub contraction_upper: f64,
}
pub(super) fn evaluate(
    center: &[f64],
    bounds: &[[f64; 2]],
    box_rows: &[RootRow],
    point_rows: &[RootRow],
    matrix: &[Vec<f64>],
) -> Result<RootCheck, String> {
    validate_preconditioner(center.len(), matrix)?;
    let coefficient = coefficients(box_rows, matrix)?;
    let contraction_upper = checked_contraction(&coefficient)?;
    let enclosure = image(center, bounds, point_rows, matrix, &coefficient)?;
    require_strict_interior(&enclosure, bounds)?;
    Ok(RootCheck {
        enclosure,
        contraction_upper,
    })
}

fn checked_contraction(
    coefficient: &[Vec<crate::sketch::interval_equations::enclosure::Enclosure>],
) -> Result<f64, String> {
    let upper = contraction(coefficient)?;
    if upper >= 1.0 {
        return Err(format!(
            "Krawczyk contraction upper {upper:?}: expected less than 1"
        ));
    }
    Ok(upper)
}

fn validate_preconditioner(n: usize, matrix: &[Vec<f64>]) -> Result<(), String> {
    let invalid = matrix.len() != n
        || matrix
            .iter()
            .any(|row| row.len() != n || row.iter().any(|v| !v.is_finite()));
    if invalid {
        return Err(format!(
            "preconditioner {matrix:?}: expected a finite {n} by {n} matrix"
        ));
    }
    Ok(())
}

fn require_strict_interior(enclosure: &[[f64; 2]], bounds: &[[f64; 2]]) -> Result<(), String> {
    for (index, (&value, &outer)) in enclosure.iter().zip(bounds).enumerate() {
        if value[0] <= outer[0] || value[1] >= outer[1] {
            return Err(format!(
                "Krawczyk variable {index} image {value:?}, box {outer:?}: expected strict interior inclusion"
            ));
        }
    }
    Ok(())
}
fn point(value: f64) -> Result<Enclosure, String> {
    Enclosure::new([value, value])
}
fn zero() -> Result<Enclosure, String> {
    point(0.0)
}
fn coefficients(rows: &[RootRow], c: &[Vec<f64>]) -> Result<Vec<Vec<Enclosure>>, String> {
    let n = rows.len();
    (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    let sum = (0..n).try_fold(zero()?, |sum, k| {
                        sum.sum(point(c[i][k])?.product(Enclosure::new(rows[k].jacobian[j])?)?)
                    })?;
                    point(if i == j { 1.0 } else { 0.0 })?.difference(sum)
                })
                .collect()
        })
        .collect()
}
fn contraction(coefficient: &[Vec<Enclosure>]) -> Result<f64, String> {
    let mut upper: f64 = 0.0;
    for row in coefficient {
        let sum = row.iter().try_fold(zero()?, |sum, value| {
            let [lower, upper] = value.bounds();
            sum.sum(point(lower.abs().max(upper.abs()))?)
        })?;
        upper = upper.max(sum.bounds()[1]);
    }
    Ok(upper)
}
fn image(
    center: &[f64],
    bounds: &[[f64; 2]],
    rows: &[RootRow],
    c: &[Vec<f64>],
    coefficient: &[Vec<Enclosure>],
) -> Result<Vec<[f64; 2]>, String> {
    (0..center.len())
        .map(|i| image_component(i, center, bounds, rows, &c[i], &coefficient[i]))
        .collect()
}

fn image_component(
    i: usize,
    center: &[f64],
    bounds: &[[f64; 2]],
    rows: &[RootRow],
    c_row: &[f64],
    coeff_row: &[Enclosure],
) -> Result<[f64; 2], String> {
    let n = center.len();
    let correction = (0..n).try_fold(zero()?, |sum, k| {
        sum.sum(point(c_row[k])?.product(Enclosure::new(rows[k].value)?)?)
    })?;
    let base = point(center[i])?.difference(correction)?;
    let result = (0..n).try_fold(base, |sum, j| {
        let delta = Enclosure::new(bounds[j])?.difference(point(center[j])?)?;
        sum.sum(coeff_row[j].product(delta)?)
    })?;
    Ok(result.bounds())
}
