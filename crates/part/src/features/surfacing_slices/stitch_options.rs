// SPDX-License-Identifier: GPL-2.0-only
//! The options of a stitch in a request (#4405).
use super::keep_source::KEEP_ORIGINALS;
use crate::{feature::stitch::StitchOptions, features::wire_helpers::wire_err};
use oblikovati_foundation::DomainError;
use serde_json::Value;

pub(super) const DOCUMENT_TOLERANCE: &str = "useDocumentTolerance";
pub(super) const DETACH_PERIODIC: &str = "detachPeriodic";
pub(super) const DETACH_EDGES: &str = "detachSingleCurveEdges";

type Switch = (&'static str, fn(&mut StitchOptions) -> &mut bool);

const SWITCHES: [Switch; 4] = [
    (DOCUMENT_TOLERANCE, |it| &mut it.use_document_tolerance),
    (DETACH_PERIODIC, |it| &mut it.detach_periodic),
    (DETACH_EDGES, |it| &mut it.detach_single_curve_edges),
    (KEEP_ORIGINALS, |it| &mut it.keep_originals),
];

pub(super) fn is_option(key: &str) -> bool {
    SWITCHES.iter().any(|(name, _)| *name == key)
}

/// The `options` with the changes of a request.
///
/// Example: `let options = with_options(&args, StitchOptions::default())?;`
pub(crate) fn with_options(
    args: &Value,
    mut options: StitchOptions,
) -> Result<StitchOptions, DomainError> {
    for (key, field) in SWITCHES {
        match args.get(key) {
            None | Some(Value::Null) => {}
            Some(Value::Bool(on)) => *field(&mut options) = *on,
            Some(other) => {
                return Err(wire_err(format!("stitch {key} {other}"), "true or false"));
            }
        }
    }
    Ok(options)
}

/// Refuse a tolerance beside the one of the document.
///
/// Example: `require_one_tolerance(options, "0.1 mm")?;`
pub(crate) fn require_one_tolerance(
    options: StitchOptions,
    tolerance: &str,
) -> Result<(), DomainError> {
    match options.use_document_tolerance && !tolerance.trim().is_empty() {
        true => Err(wire_err(
            format!("stitch tolerance {tolerance:?}"),
            format!("no tolerance with {DOCUMENT_TOLERANCE} true"),
        )),
        false => Ok(()),
    }
}

#[cfg(test)]
#[path = "stitch_options_tests.rs"]
mod tests;
