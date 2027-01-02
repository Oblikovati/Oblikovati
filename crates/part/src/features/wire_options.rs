// SPDX-License-Identifier: GPL-2.0-only
//! The options of the analysis requests that have no effect yet, each refused by its name (#4405).

use super::wire_helpers::wire_err;
use oblikovati_api::wire::{ContinuityTolerances, DeviationMapArgs};
use oblikovati_foundation::DomainError;

/// The reply of `inspect.deviationMap` has only numbers. A locator shows the colors.
pub(super) fn refuse_map_colors(args: &DeviationMapArgs) -> Result<(), DomainError> {
    let (ramp, acceptable) = (&args.ramp, &args.acceptable);
    let options = [
        (!ramp.is_empty(), format!("ramp {ramp:?}")),
        (!acceptable.is_empty(), format!("acceptable {acceptable:?}")),
        (args.absolute, "absolute true".into()),
        (args.bands, "bands true".into()),
    ];
    let given = options.into_iter().find(|(is_given, _)| *is_given);
    given.map_or(Ok(()), |(_, option)| {
        let expected = "no color option; a locator for the surface deviation has the colors";
        Err(wire_err(option, expected))
    })
}

/// The limit for G3 is the one of the model and not one of the request.
pub(super) fn refuse_rate_ratio(limits: Option<&ContinuityTolerances>) -> Result<(), DomainError> {
    let ratio = limits.map_or(0.0, |it| it.curvature_rate_rel);
    if ratio == 0.0 {
        return Ok(());
    }
    let option = format!("tolerances.curvatureRateRel {ratio}");
    Err(wire_err(option, "no own limit for the curvature rate"))
}

#[cfg(test)]
#[path = "wire_options_tests.rs"]
mod tests;
