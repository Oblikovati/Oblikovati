// SPDX-License-Identifier: GPL-2.0-only
//! The panel and the arguments of the surface offset (#4308, #4405).

mod corners;
#[cfg(test)]
mod corners_tests;
mod deviation;
mod edit;
mod panel;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod trim_tests;
mod wire_add;

pub(super) use corners::corner_field;
pub(crate) use corners::{VARIABLE_OFFSET_SPEC, refused_pick};
pub(super) use deviation::achieved_deviation;
pub(super) use edit::{offset_edit, offset_scalars};
pub(crate) use panel::is_shown;
pub(super) use panel::{SECTIONS, hydrate, request};
pub(crate) use wire_add::add_surface_offset;

pub(crate) const COMMAND: &str = "Surface.Offset";

/// The arguments and the panel fields of the options.
const MODE: &str = "offsetMode";
const TOLERANCE: &str = "deviationTolerance";
const MIN_SPAN: &str = "minSpanLength";
const FLIPS: &str = "flips";
const SHRINK: &str = "shrinkToTrim";
const EDGE_ACCURACY: &str = "edgeAccuracy";
/// Four lengths, and the panel field of each one.
const CORNERS: &str = "cornerDistances";
const CORNER_FIELDS: [&str; 4] = ["corner1", "corner2", "corner3", "corner4"];
const CORNER_LABELS: [&str; 4] = ["Corner 1", "Corner 2", "Corner 3", "Corner 4"];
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
