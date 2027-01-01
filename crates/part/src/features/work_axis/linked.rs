// SPDX-License-Identifier: GPL-2.0-only
//! `WorkAxis.FromGeometry`: an axis from planes, points, axes, edges, or a revolved face (#4425).
use super::WIRE;
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        work_axis::WorkAxisConstruction as Axis,
        work_plane::{WorkPlaneReference, WorkPlaneSurfaceReference},
    },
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
        SMALL_ICON_BUTTON, WORK_AXIS_ANALYTIC_EDGE, WORK_AXIS_LINE, WORK_AXIS_LINE_AND_PLANE,
        WORK_AXIS_LINE_AND_POINT, WORK_AXIS_LINE_BY_ENTITY, WORK_AXIS_PLANE_INTERSECTION,
        WORK_AXIS_POINT_AND_PLANE, WORK_AXIS_REVOLVED_FACE, WORK_AXIS_TWO_POINTS, WorkAxisKind,
    },
    wire::{EditFeatureArgs, METHOD_WORK_AXES_CREATE},
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DomainError;
use serde_json::json;

const EXPECTED: &str = "two planes, two points, a plane and a point, an axis or an edge with a point or a plane, \
                        one edge, one revolved face, or a face and a point";

const FIELDS: &[FieldBlueprint] = &[
    picks("planes", "Planes", SelectorKind::WorkPlane, 0, Some(2)),
    picks("axis", "Axis", SelectorKind::Axis, 0, Some(1)),
    picks("edge", "Edge", SelectorKind::Edge, 0, Some(1)),
    picks("point", "Points", SelectorKind::Vertex, 0, Some(2)),
    picks("face", "Face", SelectorKind::Face, 0, Some(1)),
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
        prompt: "Define the work axis: select two planes, two points, a plane and a point, a line and a point or a plane, an edge, a round face, or a face and a point",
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
    selects_result: false,
};

fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut lines = input.axis_links("axis")?;
    lines.extend(input.edge_links("edge")?);
    let (planes, points) = (input.plane_links("planes")?, input.point_links("point")?);
    let faces = input.face_links("face")?;
    let (kind, refs) = selected_axis([&planes, &lines, &points, &faces])?;
    Ok(PanelRequest::call(
        METHOD_WORK_AXES_CREATE,
        json!({ "kind": kind.0, "refs": refs }),
    ))
}

/// The axis that the selected planes, lines, points, and faces make.
fn selected_axis(sel: [&[String]; 4]) -> Result<(WorkAxisKind, Vec<&String>), DomainError> {
    Ok(match sel {
        [[a, b], [], [], []] => (WORK_AXIS_PLANE_INTERSECTION, vec![a, b]),
        [[p], [l], [], []] => (WORK_AXIS_LINE_AND_PLANE, vec![l, p]),
        [[p], [], [pt], []] => (WORK_AXIS_POINT_AND_PLANE, vec![pt, p]),
        [[], [l], [pt], []] => (WORK_AXIS_LINE_AND_POINT, vec![l, pt]),
        [[], [], [a, b], []] => (WORK_AXIS_TWO_POINTS, vec![a, b]),
        [[], [e], [], []] => (WORK_AXIS_ANALYTIC_EDGE, vec![e]),
        [[], [], [], [f]] => (WORK_AXIS_REVOLVED_FACE, vec![f]),
        [[], [], [pt], [f]] => (WORK_AXIS_POINT_AND_PLANE, vec![pt, f]),
        _ => return Err(wire_err(format!("WorkAxis.FromGeometry {sel:?}"), EXPECTED)),
    })
}

/// Read the references of `kind`, or nothing when it is not a kind with references of this slice.
pub(super) fn parse(kind: &str, refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let axis = parse_axis_construction(kind, refs)?;
    Ok(PartFeatureDefinition::WorkAxis(Box::new(axis)))
}

fn parse_axis_construction(kind: &str, refs: &[String]) -> Result<Axis, DomainError> {
    match refs {
        [first, second] => parse_pair(kind, first, second)?,
        [edge] if kind == WORK_AXIS_ANALYTIC_EDGE.0 => Some(Axis::Edge(edge_key_link(edge)?)),
        [face] if kind == WORK_AXIS_REVOLVED_FACE.0 => {
            Some(Axis::RevolvedFace(surface_link(face)?))
        }
        [entity] if kind == WORK_AXIS_LINE_BY_ENTITY.0 => Some(parse_entity_axis(entity)?),
        _ => None,
    }
    .ok_or_else(|| unsupported_axis_err(kind, refs))
}

/// An axis from two references, in the order of the API.
fn parse_pair(kind: &str, first: &str, second: &str) -> Result<Option<Axis>, DomainError> {
    Ok(Some(match kind {
        k if k == WORK_AXIS_PLANE_INTERSECTION.0 => {
            Axis::TwoPlanes([plane_link(first)?, plane_link(second)?])
        }
        k if k == WORK_AXIS_POINT_AND_PLANE.0 => normal_axis(first, second)?,
        k if k == WORK_AXIS_TWO_POINTS.0 => {
            Axis::TwoPoints([vertex_link(first)?, vertex_link(second)?])
        }
        _ => return parse_from_line(kind, first, second),
    }))
}

/// The normal of a plane or a face. A round face has another normal at each point.
fn normal_axis(point: &str, plane: &str) -> Result<Axis, DomainError> {
    let point = vertex_link(point)?;
    Ok(match plane_link(plane)? {
        WorkPlaneReference::Face(face) => Axis::NormalToSurface {
            surface: WorkPlaneSurfaceReference { face },
            point,
        },
        plane => Axis::NormalToPlane { plane, point },
    })
}

/// An axis that a line gives the direction.
fn parse_from_line(kind: &str, line: &str, other: &str) -> Result<Option<Axis>, DomainError> {
    Ok(Some(match kind {
        k if k == WORK_AXIS_LINE_AND_POINT.0 => Axis::ParallelToLine {
            line: line_link(line)?,
            point: vertex_link(other)?,
        },
        k if k == WORK_AXIS_LINE_AND_PLANE.0 => Axis::LineOnPlane {
            line: line_link(line)?,
            plane: plane_link(other)?,
        },
        _ => return Ok(None),
    }))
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
    let (kind, refs) = match axis.as_ref() {
        Axis::Edge(edge) => (WORK_AXIS_ANALYTIC_EDGE, vec![("edge", edge_text(edge))]),
        Axis::RevolvedFace(face) => (WORK_AXIS_REVOLVED_FACE, vec![("face", surface_text(face))]),
        Axis::Located { .. } | Axis::OfUcs { .. } => (WORK_AXIS_LINE, Vec::new()),
        other => described_pair(other),
    };
    (kind.0.into_owned(), refs)
}

/// An axis from two references, in the order of the API.
fn described_pair(axis: &Axis) -> (WorkAxisKind, SelectorRefs) {
    let plane = |plane| ("planes", format_plane_ref(plane));
    let (kind, refs) = match axis {
        Axis::TwoPlanes([a, b]) => (WORK_AXIS_PLANE_INTERSECTION, [plane(a), plane(b)]),
        Axis::LineOnPlane { line, plane: base } => {
            let refs = [line_selection(line), plane(base)];
            (WORK_AXIS_LINE_AND_PLANE, refs)
        }
        Axis::TwoPoints(points) => {
            let points = points.each_ref();
            let refs = points.map(|point| ("points", vertex_text(point)));
            (WORK_AXIS_TWO_POINTS, refs)
        }
        other => return described_through_point(other),
    };
    (kind, refs.into())
}

fn described_through_point(axis: &Axis) -> (WorkAxisKind, SelectorRefs) {
    let through = |point, other| vec![("point", vertex_text(point)), other];
    match axis {
        Axis::NormalToPlane { plane, point } => {
            let plane = ("planes", format_plane_ref(plane));
            (WORK_AXIS_POINT_AND_PLANE, through(point, plane))
        }
        Axis::NormalToSurface { surface, point } => {
            let face = ("face", surface_text(surface));
            (WORK_AXIS_POINT_AND_PLANE, through(point, face))
        }
        Axis::ParallelToLine { line, point } => (
            WORK_AXIS_LINE_AND_POINT,
            vec![line_selection(line), ("point", vertex_text(point))],
        ),
        _ => (WORK_AXIS_LINE_BY_ENTITY, Vec::new()),
    }
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    definition: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    parse(&described(definition).0, &edited_refs(request)?)
}
