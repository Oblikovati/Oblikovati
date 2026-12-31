// SPDX-License-Identifier: GPL-2.0-only
//! Pure sketch presentation tessellation (committed display, hover feedback, previews) (#4308).

mod blocks;
mod committed;
mod curvature;
mod display;
mod entity_style;
mod line_pattern;
mod preview;
mod spatial;
mod spatial_pick;
mod spatial_spline_aids;
mod spatial_style;
mod spline_handles;
mod spline_polygon;
mod tension_preview;
mod types;

#[cfg(test)]
mod document_stroke_tests;
#[cfg(test)]
mod presentation_tests;
#[cfg(test)]
mod spatial_stroke_tests;
#[cfg(test)]
mod spline_mark_tests;

pub(crate) use committed::ResolvedFrame;

pub(crate) use preview::{SketchClickStrokes, fill_strokes, with_above, with_fill};
