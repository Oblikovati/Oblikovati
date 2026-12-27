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
        WORK_AXIS_LINE_BY_ENTITY, WORK_AXIS_PLANE_INTERSECTION, WORK_AXIS_POINT_AND_PLANE,
        WORK_AXIS_REVOLVED_FACE,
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
    let sel = [&planes[..], &lines[..], &points[..], &faces[..]];
    let (kind, refs) = match sel {
        [[a, b], [], [], []] => (WORK_AXIS_PLANE_INTERSECTION, vec![a, b]),
        [[p], [], [pt], []] => (WORK_AXIS_POINT_AND_PLANE, vec![pt, p]),
        [[], [l], [pt], []] => (WORK_AXIS_LINE_AND_POINT, vec![l, pt]),
        [[], [e], [], []] => (WORK_AXIS_ANALYTIC_EDGE, vec![e]),
        [[], [], [], [f]] => (WORK_AXIS_REVOLVED_FACE, vec![f]),
        _ => return Err(wire_err(format!("WorkAxis.FromGeometry {sel:?}"), EXPECTED)),
    };
    Ok(PanelRequest::call(
        METHOD_WORK_AXES_CREATE,
        json!({ "kind": kind.0, "refs": refs }),
    ))
}

/// Read the references of `kind`, or nothing when it is not a kind with references of this slice.
pub(super) fn parse(kind: &str, refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let axis = parse_axis_construction(kind, refs)?;
    Ok(PartFeatureDefinition::WorkAxis(Box::new(axis)))
}

fn parse_axis_construction(kind: &str, refs: &[String]) -> Result<Axis, DomainError> {
    match refs {
        [a, b] if kind == WORK_AXIS_PLANE_INTERSECTION.0 => {
            Ok(Axis::TwoPlanes([plane_link(a)?, plane_link(b)?]))
        }
        [pt, p] if kind == WORK_AXIS_POINT_AND_PLANE.0 => Ok(Axis::NormalToPlane {
            plane: plane_link(p)?,
            point: vertex_link(pt)?,
        }),
        [l, pt] if kind == WORK_AXIS_LINE_AND_POINT.0 => Ok(Axis::ParallelToLine {
            line: line_link(l)?,
            point: vertex_link(pt)?,
        }),
        [edge] if kind == WORK_AXIS_ANALYTIC_EDGE.0 => Ok(Axis::Edge(edge_key_link(edge)?)),
        [face] if kind == WORK_AXIS_REVOLVED_FACE.0 => Ok(Axis::RevolvedFace(surface_link(face)?)),
        [entity] if kind == WORK_AXIS_LINE_BY_ENTITY.0 => parse_entity_axis(entity),
        _ => Err(unsupported_axis_err(kind, refs)),
    }
}

fn parse_entity_axis(entity: &str) -> Result<Axis, DomainError> {
    if let Ok(edge) = edge_key_link(entity) {
        return Ok(Axis::Edge(edge));
    }
    Ok(Axis::RevolvedFace(surface_link(entity)?))
}

fn unsupported_axis_err(kind: &str, refs: &[String]) -> DomainError {
    let subj = format!("create axis kind {kind:?} with refs {refs:?}");
    wire_err(subj, format!("a supported kind with {EXPECTED}"))
}

/// The API kind and the references of an axis of this slice; other definitions have no references.
pub(super) fn described(definition: &PartFeatureDefinition) -> (String, SelectorRefs) {
    let PartFeatureDefinition::WorkAxis(axis) = definition else {
        return (String::new(), Vec::new());
    };
    let plane = |p| ("planes", format_plane_ref(p));
    let pt = |p| ("point", vertex_text(p));
    let (kind, refs) = match axis.as_ref() {
        Axis::TwoPlanes([a, b]) => (WORK_AXIS_PLANE_INTERSECTION, vec![plane(a), plane(b)]),
        Axis::NormalToPlane { plane: base, point } => {
            (WORK_AXIS_POINT_AND_PLANE, vec![pt(point), plane(base)])
        }
        Axis::ParallelToLine { line, point } => (
            WORK_AXIS_LINE_AND_POINT,
            vec![line_selection(line), pt(point)],
        ),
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
