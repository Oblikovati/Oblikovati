// SPDX-License-Identifier: GPL-2.0-only
//! The tangents at the two ends of an alignment as lines in the model, which the user can drag
//! (#4405).
use super::{align_panel, align_spread_panel::END_SCALES};
use crate::{
    features::{
        extrude::distance_handle::{DistanceHandle, HandleUnit},
        panel_input::PanelInput,
        wire_surfacing_align::panel_tangent_lines,
    },
    surfacing::align_rebuild::TangentLine,
    tolerances::DIRECTION_TOL,
    vec3,
};
use oblikovati_foundation::DomainError;

pub(crate) use super::{align_panel::COMMAND, modify::ALIGN_SURFACE_SPEC as SPEC};

/// The line goes from the edge to the second CV row. Its length is thus the tangent of the result.
pub(crate) fn handles(mut input: PanelInput<'_>) -> Result<Vec<DistanceHandle>, DomainError> {
    let request = align_panel::align_request(&mut input)?;
    let args = &request.body["args"];
    let lines = panel_tangent_lines((input.doc, input.part), args)?;
    let ends = END_SCALES.into_iter().zip(lines);
    Ok(ends.filter_map(handle).collect())
}

fn handle((field, line): (&'static str, TangentLine)) -> Option<DistanceHandle> {
    let length = vec3::norm(line.step);
    Some(DistanceHandle {
        field,
        base: line.base,
        direction: vec3::normalize(line.step, DIRECTION_TOL)?,
        length: line.scale * length,
        ratio: 1.0 / length,
        unit: HandleUnit::Number,
        turn: None,
    })
}
