// SPDX-License-Identifier: GPL-2.0-only
//! `WorkPlane.FromGeometry`: the selected items decide the construction of the plane (#4432).
//!
//! The commands with a name for one construction stay for a user who wants exactly that one.
use super::{
    linked::{MIDPLANE_META, MIDPLANE_SPEC, create},
    panel::{directed, ordered},
};
use crate::features::{
    field::picks,
    panel_input::{PanelInput, PanelRequest},
    shown_fields::selected_count,
    spec::{FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, open_section},
    wire_helpers::wire_err,
};
use oblikovati_api::types::{
    WORK_PLANE_LINE_AND_TANGENT, WORK_PLANE_LINE_PLANE_ANGLE, WORK_PLANE_NORMAL_TO_CURVE,
    WORK_PLANE_OFFSET, WORK_PLANE_PLANE_AND_POINT, WORK_PLANE_PLANE_AND_TANGENT,
    WORK_PLANE_POINT_AND_TANGENT, WORK_PLANE_THREE_POINTS, WORK_PLANE_TORUS_MID_PLANE,
    WORK_PLANE_TWO_LINES, WORK_PLANE_TWO_PLANES, WorkPlaneKind,
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{Dimension, DomainError};

pub(crate) const COMMAND: &str = "WorkPlane.FromGeometry";
const EXPECTED: &str = "one or two planes, three points, two lines, a line and a point, a plane \
                        with a line or a point, a torus, or a round face with a plane, a line, or \
                        a point";

const FIELDS: &[FieldBlueprint] = &[
    picks("planes", "Planes", SelectorKind::WorkPlane, 0, Some(2)),
    picks("axis", "Axes", SelectorKind::Axis, 0, Some(2)),
    picks("edge", "Edges", SelectorKind::Edge, 0, Some(2)),
    picks("points", "Points", SelectorKind::Vertex, 0, Some(3)),
    picks("face", "Round Face", SelectorKind::Face, 0, Some(1)),
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Offset Distance",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Quantity {
        id: "angle",
        label: "Angle",
        dimension: Dimension::Angle,
        default_expr: "90 deg",
    },
    FieldBlueprint::Choice {
        id: "direction",
        label: "Direction",
        options: &["Positive", "Flip"],
        default_selected: "Positive",
        radio: true,
    },
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: COMMAND,
        label: "Work Plane from Geometry",
        alias: "WPG",
        primary_word: "PLANEGEOM",
        syntax: "PLANEGEOM (planes, axes, edges, points, or face)",
        prompt: "Define the work plane: select planes, axes, edges, points, or a round face",
        ..MIDPLANE_META
    },
    sections: &[open_section(
        "work_plane_geometry",
        // Each name in a panel must be unique, and the title of the panel has the other name.
        "Geometry of the Plane",
        FIELDS,
    )],
    panel_request: general_request,
    ..MIDPLANE_SPEC
};

/// The number of planes, lines, points, and round faces in the panel.
fn counts(values: &InitialPanelValues) -> [usize; 4] {
    let count = |id: &str| selected_count(id, values);
    [
        count("planes"),
        count("axis") + count("edge"),
        count("points"),
        count("face"),
    ]
}

/// A size is in the panel only when the selected items use it.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let counts = counts(values);
    let (is_offset, is_angle) = (counts == [1, 0, 0, 0], counts == [1, 1, 0, 0]);
    match field {
        "distance" => is_offset,
        "angle" => is_angle,
        "direction" => is_offset || is_angle || matches!(counts, [0, 0, 3, 0] | [0, 2, 0, 0]),
        _ => true,
    }
}

fn general_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&["distance", "angle", "direction"]);
    let selected = selected_items(input)?;
    let (kind, refs) = construction(selected.each_ref().map(Vec::as_slice))?;
    let mut request = create(&kind.0, &refs);
    if kind == WORK_PLANE_OFFSET {
        request.body["offset"] = directed(input, "distance", "Flip")?.into();
    } else if kind == WORK_PLANE_LINE_PLANE_ANGLE {
        request.body["angle"] = directed(input, "angle", "Flip")?.into();
    } else if kind == WORK_PLANE_THREE_POINTS || kind == WORK_PLANE_TWO_LINES {
        let refs = refs.into_iter().cloned().collect();
        request.body["refs"] = ordered(input, "direction", refs)?;
    }
    Ok(request)
}

/// The planes, the lines, the points, and the round face of the panel.
fn selected_items(input: &mut PanelInput<'_>) -> Result<[Vec<String>; 4], DomainError> {
    let mut lines = input.axis_links("axis")?;
    lines.extend(input.edge_links("edge")?);
    Ok([
        input.plane_links("planes")?,
        lines,
        input.point_links("points")?,
        input.face_links("face")?,
    ])
}

/// The plane that the selected planes, lines, points, and round faces make.
fn construction(sel: [&[String]; 4]) -> Result<(WorkPlaneKind, Vec<&String>), DomainError> {
    Ok(match sel {
        [[p], [], [], []] => (WORK_PLANE_OFFSET, vec![p]),
        [[a, b], [], [], []] => (WORK_PLANE_TWO_PLANES, vec![a, b]),
        [[p], [l], [], []] => (WORK_PLANE_LINE_PLANE_ANGLE, vec![l, p]),
        [[p], [], [pt], []] => (WORK_PLANE_PLANE_AND_POINT, vec![p, pt]),
        [[], [a, b], [], []] => (WORK_PLANE_TWO_LINES, vec![a, b]),
        [[], [l], [pt], []] => (WORK_PLANE_NORMAL_TO_CURVE, vec![l, pt]),
        [[], [], [a, b, c], []] => (WORK_PLANE_THREE_POINTS, vec![a, b, c]),
        [planes, lines, points, [face]] => round_construction([planes, lines, points], face)
            .ok_or_else(|| not_a_construction(&sel))?,
        _ => return Err(not_a_construction(&sel)),
    })
}

/// A plane that touches a round face, or the middle plane of a torus.
fn round_construction<'a>(
    other: [&'a [String]; 3],
    face: &'a String,
) -> Option<(WorkPlaneKind, Vec<&'a String>)> {
    Some(match other {
        [[], [], []] => (WORK_PLANE_TORUS_MID_PLANE, vec![face]),
        [[plane], [], []] => (WORK_PLANE_PLANE_AND_TANGENT, vec![plane, face]),
        [[], [line], []] => (WORK_PLANE_LINE_AND_TANGENT, vec![line, face]),
        [[], [], [point]] => (WORK_PLANE_POINT_AND_TANGENT, vec![point, face]),
        _ => return None,
    })
}

fn not_a_construction(selected: &[&[String]; 4]) -> DomainError {
    wire_err(format!("{COMMAND} {selected:?}"), EXPECTED)
}

#[cfg(test)]
#[path = "general_tests.rs"]
mod tests;
