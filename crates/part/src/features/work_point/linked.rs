// SPDX-License-Identifier: GPL-2.0-only
//! Points that follow a vertex, a round edge, or the intersection of axes and planes (#4425).
use super::WIRE;
use crate::{
    document::PartDocument,
    document_sketch::SketchFrameTopologyOrigin,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        work_plane::WorkPlaneTopologyRef,
        work_point::{WorkPointConstruction as Point, WorkPointDefinition},
    },
    features::{
        datum_refs::{
            SelectorRefs, edge_key_link, edge_text, edited_refs, line_link, line_selection,
            plane_link, selector_values, surface_link, surface_text,
        },
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        spec::{FieldBlueprint, PartSliceMeta, PartSliceSpec, SectionBlueprint, open_section},
        wire_helpers::{
            dto::{decode_wire_ref, format_plane_ref},
            wire_err,
        },
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::{
    types::{
        SMALL_ICON_BUTTON, WORK_POINT_FACE_CENTER, WORK_POINT_MIDPOINT_OF_EDGE,
        WORK_POINT_ON_POINT, WORK_POINT_PLANE_AXIS_INTERSECTION, WORK_POINT_POSITION,
        WORK_POINT_THREE_PLANES, WORK_POINT_TWO_LINES, WorkPointKind,
    },
    wire::{EditFeatureArgs, METHOD_WORK_POINTS_CREATE},
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DomainError;
use serde_json::json;

const EXPECTED: &str = "two axes or edges, one plane and one axis or edge, or three planes";

const FIELDS: &[FieldBlueprint] = &[
    picks("planes", "Planes", SelectorKind::WorkPlane, 0, Some(3)),
    picks("axis", "Axes", SelectorKind::Axis, 0, Some(2)),
    picks("edge", "Straight Edges", SelectorKind::Edge, 0, Some(2)),
];

const SECTIONS: &[SectionBlueprint] = &[open_section(
    "work_point_intersection",
    "Work Point at Intersection",
    FIELDS,
)];

pub(crate) const INTERSECTION_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPoint.Intersection",
        label: "Work Point at Intersection",
        tab: "3D Model",
        category: "Work Features",
        alias: "WPI",
        primary_word: "POINTINT",
        aliases: &[],
        syntax: "POINTINT (planes and axes)",
        prompt: "Select two axes or edges, a plane and an axis or an edge, or three planes",
        options: &[],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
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
    let (planes, mut axes) = (input.plane_links("planes")?, input.axis_links("axis")?);
    axes.extend(input.edge_links("edge")?);
    let kind = match (planes.len(), axes.len()) {
        (0, 2) => WORK_POINT_TWO_LINES,
        (1, 1) => WORK_POINT_PLANE_AXIS_INTERSECTION,
        (3, 0) => WORK_POINT_THREE_PLANES,
        _ => {
            let subject = format!("WorkPoint.Intersection {planes:?} {axes:?}");
            return Err(wire_err(subject, EXPECTED));
        }
    };
    let refs = [planes, axes].concat();
    let body = json!({ "kind": kind.0, "refs": refs });
    Ok(PanelRequest::call(METHOD_WORK_POINTS_CREATE, body))
}

fn point(construction: Point) -> Result<PartFeatureDefinition, DomainError> {
    let point = WorkPointDefinition::new(construction);
    let point = point.map_err(|cause| wire_err("work point", cause))?;
    Ok(PartFeatureDefinition::WorkPoint(Box::new(point)))
}

/// Read the references of a point at an intersection.
pub(super) fn parse(kind: &str, refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let construction = match refs {
        [edge] if kind == WORK_POINT_MIDPOINT_OF_EDGE.0 => {
            Point::MidpointOfEdge(edge_key_link(edge)?)
        }
        [face] if kind == WORK_POINT_FACE_CENTER.0 => Point::FaceCenter(surface_link(face)?),
        _ => intersection(kind, refs)?,
    };
    point(construction)
}

fn intersection(kind: &str, refs: &[String]) -> Result<Point, DomainError> {
    Ok(match refs {
        [a, b] if kind == WORK_POINT_TWO_LINES.0 => Point::TwoLines {
            first: line_link(a)?,
            second: line_link(b)?,
        },
        [p, l] if kind == WORK_POINT_PLANE_AXIS_INTERSECTION.0 => Point::PlaneAndLine {
            plane: plane_link(p)?,
            line: line_link(l)?,
        },
        [a, b, c] if kind == WORK_POINT_THREE_PLANES.0 => {
            Point::ThreePlanes([plane_link(a)?, plane_link(b)?, plane_link(c)?])
        }
        _ => return Err(unsupported_point_err(kind, refs)),
    })
}

fn unsupported_point_err(kind: &str, refs: &[String]) -> DomainError {
    let subject = format!("create point kind {kind:?} with refs {refs:?}");
    wire_err(subject, format!("a supported kind with {EXPECTED}"))
}

/// A point on a vertex, or at the center of a round edge.
pub(super) fn on_entity(raw: &str) -> Result<PartFeatureDefinition, DomainError> {
    let subject = format!("work point reference {raw:?}");
    let expected = "origin/point/center, point/<id>, a vertex, or a round edge";
    let key = raw
        .strip_prefix("vertex:")
        .or_else(|| raw.strip_prefix("edge:"));
    let key =
        decode_wire_ref(key.unwrap_or(raw), &subject).map_err(|_| wire_err(&subject, expected))?;
    let is_vertex = WorkPlaneTopologyRef::vertex(key.clone()).is_ok();
    let entity = SketchFrameTopologyOrigin::new(key);
    let entity = entity.map_err(|cause| wire_err(&subject, format!("{expected}: {cause}")))?;
    point(match is_vertex {
        true => Point::OnVertex(entity),
        false => Point::LoopCenter(entity),
    })
}

fn described_point(point: &Point) -> (WorkPointKind, SelectorRefs) {
    match point {
        Point::OnVertex(vertex) => {
            let vertex = format!("vertex:{}", hex_key(vertex.key()));
            (WORK_POINT_ON_POINT, vec![("reference", vertex)])
        }
        Point::LoopCenter(edge) => {
            let edge = format!("edge:{}", hex_key(edge.key()));
            (WORK_POINT_ON_POINT, vec![("edge", edge)])
        }
        Point::MidpointOfEdge(edge) => {
            (WORK_POINT_MIDPOINT_OF_EDGE, vec![("edge", edge_text(edge))])
        }
        Point::FaceCenter(face) => (WORK_POINT_FACE_CENTER, vec![("face", surface_text(face))]),
        other => described_intersection(other),
    }
}

fn described_intersection(point: &Point) -> (WorkPointKind, SelectorRefs) {
    let plane = |plane| ("planes", format_plane_ref(plane));
    match point {
        Point::TwoLines { first, second } => {
            let lines = vec![line_selection(first), line_selection(second)];
            (WORK_POINT_TWO_LINES, lines)
        }
        Point::PlaneAndLine { plane: base, line } => {
            let refs = vec![plane(base), line_selection(line)];
            (WORK_POINT_PLANE_AXIS_INTERSECTION, refs)
        }
        Point::ThreePlanes(planes) => (WORK_POINT_THREE_PLANES, planes.iter().map(plane).collect()),
        // A grounded point has a position and no references.
        _ => (WORK_POINT_POSITION, Vec::new()),
    }
}

/// The API kind and the references of a point; other definitions have no references.
pub(super) fn described(definition: &PartFeatureDefinition) -> (String, SelectorRefs) {
    let PartFeatureDefinition::WorkPoint(point) = definition else {
        return (String::new(), Vec::new());
    };
    if let Point::Grounded(_) = point.construction() {
        return (String::new(), Vec::new());
    }
    let (kind, refs) = described_point(point.construction());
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
