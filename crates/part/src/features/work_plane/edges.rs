// SPDX-License-Identifier: GPL-2.0-only
//! `WorkPlane.TwoEdges` and `WorkPlane.NormalToEdge`: planes from the edges of a body (#4425).
use super::linked::{MIDPLANE_META, MIDPLANE_SPEC, create};
use crate::features::{
    field::{one_pick, picks},
    panel_input::{PanelInput, PanelRequest},
    spec::{FieldBlueprint, PartSliceMeta, PartSliceSpec, open_section},
    wire_helpers::wire_err,
};
use oblikovati_api::types::{WORK_PLANE_NORMAL_TO_CURVE, WORK_PLANE_TWO_LINES};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DomainError;

const TWO_EDGES: &[FieldBlueprint] = &[
    picks("edge", "Edges", SelectorKind::Edge, 0, Some(2)),
    picks("axis", "Axes", SelectorKind::Axis, 0, Some(2)),
];

const NORMAL: &[FieldBlueprint] = &[
    picks("edge", "Edge", SelectorKind::Edge, 0, Some(1)),
    picks("axis", "Axis", SelectorKind::Axis, 0, Some(1)),
    one_pick("point", "Point", SelectorKind::Vertex),
];

pub(crate) const TWO_EDGES_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.TwoEdges",
        label: "Work Plane: Plane through Two Coplanar Edges",
        alias: "WPE",
        primary_word: "PLANEEDGES",
        syntax: "PLANEEDGES (edge1) (edge2)",
        prompt: "Select two straight edges or axes in one plane",
        min_picks: 2,
        ..MIDPLANE_META
    },
    sections: &[open_section(
        "work_plane_two_edges",
        "Two Coplanar Edges",
        TWO_EDGES,
    )],
    panel_request: two_edges_request,
    ..MIDPLANE_SPEC
};

pub(crate) const NORMAL_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.NormalToEdge",
        label: "Work Plane: Plane Normal to Curve at Point",
        alias: "WPNE",
        primary_word: "PLANENORMALEDGE",
        syntax: "PLANENORMALEDGE (edge) (point)",
        prompt: "Select an edge or an axis, and a point",
        min_picks: 2,
        ..MIDPLANE_META
    },
    sections: &[open_section(
        "work_plane_normal_to_edge",
        "Normal to Curve at Point",
        NORMAL,
    )],
    panel_request: normal_request,
    ..MIDPLANE_SPEC
};

fn lines(input: &mut PanelInput<'_>) -> Result<Vec<String>, DomainError> {
    let mut lines = input.edge_links("edge")?;
    lines.extend(input.axis_links("axis")?);
    Ok(lines)
}

fn two_edges_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let lines = lines(input)?;
    let [first, second] = &lines[..] else {
        let subject = format!("WorkPlane.TwoEdges {lines:?}");
        return Err(wire_err(subject, "two straight edges or axes"));
    };
    Ok(create(&WORK_PLANE_TWO_LINES.0, &[first, second]))
}

fn normal_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("point")?;
    let (lines, point) = (lines(input)?, input.point_links("point")?.remove(0));
    let [line] = &lines[..] else {
        let subject = format!("WorkPlane.NormalToEdge {lines:?}");
        return Err(wire_err(subject, "one edge or one axis"));
    };
    Ok(create(&WORK_PLANE_NORMAL_TO_CURVE.0, &[line, &point]))
}
