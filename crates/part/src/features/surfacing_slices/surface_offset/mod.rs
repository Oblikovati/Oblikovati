// SPDX-License-Identifier: GPL-2.0-only
//! The panel and the arguments of the surface offset (#4308, #4405).

mod deviation;
mod panel;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod trim_tests;
mod wire_add;

pub(super) use deviation::achieved_deviation;
pub(crate) use panel::is_shown;
pub(super) use panel::{SECTIONS, hydrate, request};
pub(crate) use wire_add::add_surface_offset;
pub(super) use wire_add::edit_surface_offset;

pub(crate) const COMMAND: &str = "Surface.Offset";

/// The arguments and the panel fields of the options.
const MODE: &str = "offsetMode";
const TOLERANCE: &str = "deviationTolerance";
const MIN_SPAN: &str = "minSpanLength";
const FLIPS: &str = "flips";
const SHRINK: &str = "shrinkToTrim";
const EDGE_ACCURACY: &str = "edgeAccuracy";
const STRUCTURE: &str = "structure";
const EXPLICIT: &str = "explicitControl";
/// The fields of the structure, for U and then for V.
const DEGREES: [&str; 2] = ["degreeU", "degreeV"];
const SPANS: [&str; 2] = ["spansU", "spansV"];

/// Panel text and API name of each mode.
const MODES: &[(&str, &str)] = &[
    ("Automatic", "automatic"),
    ("CV Offset", "cvOffset"),
    ("Explicit", "explicit"),
    ("Original", "original"),
];
/// The explicit structure of a request that does not give one.
const FIRST_DEGREE: usize = 3;
const FIRST_SPANS: usize = 1;
