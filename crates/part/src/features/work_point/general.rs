// SPDX-License-Identifier: GPL-2.0-only
//! `WorkPoint.FromGeometry`: the selected items decide the construction of the point (#4432).
//!
//! One item gives a point on it, and more items give the point where they meet.
use super::{
    linked::{INTERSECTION_SPEC, meeting_request},
    panel::at_reference,
};
use crate::features::{
    field::picks,
    panel_input::{PanelInput, PanelRequest},
    spec::{FieldBlueprint, PartSliceMeta, PartSliceSpec, open_section},
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DomainError;

pub(crate) const COMMAND: &str = "WorkPoint.FromGeometry";

const FIELDS: &[FieldBlueprint] = &[
    picks(
        "reference",
        "Point or Vertex",
        SelectorKind::Vertex,
        0,
        Some(1),
    ),
    picks("planes", "Planes", SelectorKind::WorkPlane, 0, Some(3)),
    picks("axis", "Axes", SelectorKind::Axis, 0, Some(2)),
    // Two straight edges meet, and other edges give the center of their length.
    picks("edge", "Edges", SelectorKind::Edge, 0, None),
    picks("face", "Round Face", SelectorKind::Face, 0, Some(1)),
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: COMMAND,
        label: "Work Point from Geometry",
        alias: "WPTF",
        primary_word: "POINTGEOM",
        syntax: "POINTGEOM (point, planes, axes, edges, or face)",
        prompt: "Define the work point: select a point, planes, axes, edges, or a round face",
        min_picks: 1,
        ..INTERSECTION_SPEC.meta
    },
    sections: &[open_section(
        "work_point_geometry",
        "Geometry of the Point",
        FIELDS,
    )],
    panel_request: general_request,
    ..INTERSECTION_SPEC
};

fn general_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    if items_meet(input)? {
        // A point beside the items cannot select one of their meeting points here.
        refuse_items(input, "reference")?;
        return meeting_request(input, None);
    }
    refuse_items(input, "planes")?;
    refuse_items(input, "axis")?;
    at_reference(input)
}

fn refuse_items(input: &mut PanelInput<'_>, field: &'static str) -> Result<(), DomainError> {
    match input.picks(field)?.is_empty() {
        true => Ok(()),
        false => Err(input.refuse(field, "one point, or items that meet at a point")),
    }
}

/// Planes, axes, and exactly two straight edges give the point where they meet.
fn items_meet(input: &mut PanelInput<'_>) -> Result<bool, DomainError> {
    let others = [input.picks("planes")?, input.picks("axis")?];
    if others.iter().any(|items| !items.is_empty()) {
        return Ok(true);
    }
    let (edges, faces) = (input.edge_links("edge")?, input.picks("face")?);
    Ok(match (&edges[..], &faces[..]) {
        ([_], [_]) => true,
        ([a, b], []) => input.is_straight("edge", a)? && input.is_straight("edge", b)?,
        _ => false,
    })
}

#[cfg(test)]
#[path = "general_tests.rs"]
mod tests;
