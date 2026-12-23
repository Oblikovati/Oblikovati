// SPDX-License-Identifier: GPL-2.0-only
//! `WorkAxis.FromGeometry`: an axis from planes, points, axes, edges, or a revolved face (#4425).
use super::WIRE;
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{part::PartFeatureDefinition, work_axis::WorkAxisConstruction as Axis},
    features::{
        datum_refs::{
            SelectorRefs, edge_key_link, edge_text, edited_refs, line_link, line_selection,
            plane_link, selector_values, surface_link, surface_text, vertex_link, vertex_text,
        },
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        spec::{FieldBlueprint, PartSliceMeta, PartSliceSpec, SectionBlueprint, open_section},
        wire_helpers::{dto::format_plane_ref, wire_err},
    },
};
use oblikovati_api::{
    types::{
        SMALL_ICON_BUTTON, WORK_AXIS_ANALYTIC_EDGE, WORK_AXIS_LINE_AND_POINT,
        WORK_AXIS_PLANE_INTERSECTION, WORK_AXIS_POINT_AND_PLANE, WORK_AXIS_REVOLVED_FACE,
    },
    wire::{EditFeatureArgs, METHOD_WORK_AXES_CREATE},
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DomainError;
use serde_json::json;

const EXPECTED: &str = "two planes, a plane and a point, an axis or an edge and a point, one edge, \
                        or one revolved face";

const FIELDS: &[FieldBlueprint] = &[
    picks("planes", "Planes", SelectorKind::WorkPlane, 0, Some(2)),
    picks("axis", "Parallel Axis", SelectorKind::Axis, 0, Some(1)),
    picks("edge", "Edge", SelectorKind::Edge, 0, Some(1)),
    picks("point", "Point", SelectorKind::Vertex, 0, Some(1)),
    picks("face", "Revolved Face", SelectorKind::Face, 0, Some(1)),
];

const SECTIONS: &[SectionBlueprint] = &[open_section(
    "work_axis_geometry",
    "Work Axis from Geometry",
    FIELDS,
)];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkAxis.FromGeometry",
        label: "Work Axis from Geometry",
        tab: "3D Model",
        category: "Work Features",
        alias: "WAG",
        primary_word: "AXISGEOM",
        aliases: &[],
        syntax: "AXISGEOM (planes, axis, edge, point, or face)",
        prompt: "Select two planes, a plane and a point, a line and a point, an edge, or a round face",
        options: &[],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: |definition, _| selector_values(described(definition).1),
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request,
};

fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut lines = input.axis_links("axis")?;
    lines.extend(input.edge_links("edge")?);
    let (planes, points) = (input.plane_links("planes")?, input.point_links("point")?);
    let faces = input.face_links("face")?;
    let selection = [&planes[..], &lines[..], &points[..], &faces[..]];
    let (kind, refs) = match selection {
        [[first, second], [], [], []] => (WORK_AXIS_PLANE_INTERSECTION, vec![first, second]),
        [[plane], [], [point], []] => (WORK_AXIS_POINT_AND_PLANE, vec![point, plane]),
        [[], [line], [point], []] => (WORK_AXIS_LINE_AND_POINT, vec![line, point]),
        [[], [edge], [], []] => (WORK_AXIS_ANALYTIC_EDGE, vec![edge]),
        [[], [], [], [face]] => (WORK_AXIS_REVOLVED_FACE, vec![face]),
        _ => {
            return Err(wire_err(
                format!("WorkAxis.FromGeometry {selection:?}"),
                EXPECTED,
            ));
        }
    };
    let body = json!({ "kind": kind.0, "refs": refs });
    Ok(PanelRequest::call(METHOD_WORK_AXES_CREATE, body))
}

/// Read the references of `kind`, or nothing when it is not a kind with references of this slice.
pub(super) fn parse(kind: &str, refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let is = |other: &str| kind == other;
    let axis = match refs {
        [first, second] if is(&WORK_AXIS_PLANE_INTERSECTION.0) => {
            Axis::TwoPlanes([plane_link(first)?, plane_link(second)?])
        }
        [point, plane] if is(&WORK_AXIS_POINT_AND_PLANE.0) => Axis::NormalToPlane {
            plane: plane_link(plane)?,
            point: vertex_link(point)?,
        },
        [line, point] if is(&WORK_AXIS_LINE_AND_POINT.0) => Axis::ParallelToLine {
            line: line_link(line)?,
            point: vertex_link(point)?,
        },
        [edge] if is(&WORK_AXIS_ANALYTIC_EDGE.0) => Axis::Edge(edge_key_link(edge)?),
        [face] if is(&WORK_AXIS_REVOLVED_FACE.0) => Axis::RevolvedFace(surface_link(face)?),
        _ => {
            let subject = format!("create axis kind {kind:?} with refs {refs:?}");
            return Err(wire_err(
                subject,
                format!("a supported kind with {EXPECTED}"),
            ));
        }
    };
    Ok(PartFeatureDefinition::WorkAxis(Box::new(axis)))
}

/// The API kind and the references of an axis of this slice; other definitions have no references.
pub(super) fn described(definition: &PartFeatureDefinition) -> (String, SelectorRefs) {
    let PartFeatureDefinition::WorkAxis(axis) = definition else {
        return (String::new(), Vec::new());
    };
    let plane = |plane| ("planes", format_plane_ref(plane));
    let (kind, refs) = match axis.as_ref() {
        Axis::TwoPlanes([first, second]) => (
            WORK_AXIS_PLANE_INTERSECTION,
            vec![plane(first), plane(second)],
        ),
        Axis::NormalToPlane { plane: base, point } => {
            let point = ("point", vertex_text(point));
            (WORK_AXIS_POINT_AND_PLANE, vec![point, plane(base)])
        }
        Axis::ParallelToLine { line, point } => {
            let point = ("point", vertex_text(point));
            (WORK_AXIS_LINE_AND_POINT, vec![line_selection(line), point])
        }
        Axis::Edge(edge) => (WORK_AXIS_ANALYTIC_EDGE, vec![("edge", edge_text(edge))]),
        Axis::RevolvedFace(face) => (WORK_AXIS_REVOLVED_FACE, vec![("face", surface_text(face))]),
    };
    (kind.0.into_owned(), refs)
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    definition: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    parse(&described(definition).0, &edited_refs(request)?)
}
