// SPDX-License-Identifier: GPL-2.0-only
use super::{LineContactSide, circle_residual::positive_radius};
use oblikovati_solve::{ad::DualNumber, residual::ResidualError};
#[derive(Clone, Copy)]
pub(super) enum LengthVariableDomain {
    Positive,
    Signed(LineContactSide),
}
pub(super) fn scalar_length_target(
    value: &DualNumber,
    target: f64,
    domain: LengthVariableDomain,
) -> Result<Vec<DualNumber>, ResidualError> {
    let magnitude = match domain {
        LengthVariableDomain::Positive => {
            positive_radius(value)?;
            value.clone()
        }
        LengthVariableDomain::Signed(side) => value.scaled(if side == LineContactSide::Left {
            1.0
        } else {
            -1.0
        })?,
    };
    Ok(vec![magnitude.shifted(-target)?])
}
#[cfg(test)]
#[path = "scalar_length_tests.rs"]
mod tests;
