// SPDX-License-Identifier: GPL-2.0-only
//! Points that follow a vertex, a round edge, or the intersection of axes and planes (#4425).
use super::WIRE;
use crate::{
    document::PartDocument,
    document_sketch::SketchFrameTopologyOrigin,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        work_plane::{WorkPlaneReference, WorkPlaneTopologyRef},
        work_point::{
            CentroidSource, PointAttachment, WorkPointConstruction as Point, WorkPointDefinition,
        },
    },
    features::{
        datum_refs::{
            SelectorRefs, edge_key_link, edge_text, edited_refs, line_link, line_selection,
            plane_link, selector_values, surface_link, surface_text,
        },
        field::picks,
        panel_input::{PanelInput, PanelRequest, fixed_point_text},
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            open_section, sel_val,
        },
        wire_helpers::{
            dto::{decode_wire_ref, format_plane_ref},
            wire_err,
        },
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::{
    types::{
        SMALL_ICON_BUTTON, WORK_POINT_CENTROID, WORK_POINT_CLOUD, WORK_POINT_CURVE_AND_ENTITY,
        WORK_POINT_FACE_CENTER, WORK_POINT_MIDPOINT_OF_EDGE, WORK_POINT_ON_CURVE,
        WORK_POINT_ON_POINT, WORK_POINT_ON_SURFACE, WORK_POINT_PLANE_AXIS_INTERSECTION,
        WORK_POINT_POSITION, WORK_POINT_THREE_PLANES, WORK_POINT_TWO_LINES, WorkPointKind,
    },
    wire::{EditFeatureArgs, METHOD_WORK_POINTS_CREATE},
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DomainError;
use serde_json::json;

const EXPECTED: &str = "two axes or edges, one plane or face and one axis or edge, or three planes; \
                        a nearest point is only for an edge that is not straight, or for a face";
const NEAR: &str = "near";

const FIELDS: &[FieldBlueprint] = &[
    picks("planes", "Planes", SelectorKind::WorkPlane, 0, Some(3)),
    picks("axis", "Axes", SelectorKind::Axis, 0, Some(2)),
    picks("edge", "Edges", SelectorKind::Edge, 0, Some(2)),
    picks("face", "Face", SelectorKind::Face, 0, Some(1)),
    // A curve can meet a face at more than one point.
    picks(NEAR, "Nearest to Point", SelectorKind::Vertex, 0, Some(1)),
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
        prompt: "Select two axes or edges, a plane or a face and an axis or an edge, or three planes",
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
    hydrate_edit,
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request,
    selects_result: false,
};

fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let near = input.points(NEAR)?.pop();
    meeting_request(input, near)
}

/// The point where the selected planes, axes, edges, and face of a panel meet.
pub(super) fn meeting_request(
    input: &mut PanelInput<'_>,
    near: Option<[f64; 3]>,
) -> Result<PanelRequest, DomainError> {
    let (sel, is_curved) = meeting_items(input)?;
    let kind = meeting_kind(&sel, is_curved, near)?;
    let [planes, faces, lines] = sel;
    let mut refs = [planes, lines, faces];
    if kind == WORK_POINT_CURVE_AND_ENTITY {
        refs.swap(0, 1);
    }
    let mut body = json!({ "kind": kind.0, "refs": refs.concat() });
    if let Some(near) = near {
        body["proximity"] = json!(near);
    }
    Ok(PanelRequest::call(METHOD_WORK_POINTS_CREATE, body))
}

/// The planes, the faces, and the lines, and whether the one line is a curve.
fn meeting_items(input: &mut PanelInput<'_>) -> Result<([Vec<String>; 3], bool), DomainError> {
    let (planes, axes) = (input.plane_links("planes")?, input.axis_links("axis")?);
    let (edges, faces) = (input.edge_links("edge")?, input.face_links("face")?);
    let is_curved =
        matches!(&edges[..], [edge] if !input.is_straight("edge", edge).unwrap_or(false));
    Ok(([planes, faces, [axes, edges].concat()], is_curved))
}

/// The point that the selected planes, faces, and lines make.
fn meeting_kind(
    sel: &[Vec<String>; 3],
    is_curved: bool,
    near: Option<[f64; 3]>,
) -> Result<WorkPointKind, DomainError> {
    let counts = sel.each_ref().map(Vec::len);
    Ok(match (counts, near) {
        ([1, 0, 1], _) if is_curved => WORK_POINT_CURVE_AND_ENTITY,
        ([0, 1, 1], _) => WORK_POINT_CURVE_AND_ENTITY,
        ([0, 0, 2], None) => WORK_POINT_TWO_LINES,
        ([1, 0, 1], None) => WORK_POINT_PLANE_AXIS_INTERSECTION,
        ([3, 0, 0], None) => WORK_POINT_THREE_PLANES,
        _ => {
            let subject = format!("WorkPoint.Intersection {sel:?} {near:?}");
            return Err(wire_err(subject, EXPECTED));
        }
    })
}

pub(super) fn point(construction: Point) -> Result<PartFeatureDefinition, DomainError> {
    let point = WorkPointDefinition::new(construction);
    let point = point.map_err(|cause| wire_err("work point", cause))?;
    Ok(PartFeatureDefinition::WorkPoint(Box::new(point)))
}

/// Read the references of a point that follows geometry. `near` selects one of the points where a
/// curve meets a plane or a face.
pub(super) fn parse(
    kind: &str,
    refs: &[String],
    near: Option<[f64; 3]>,
) -> Result<PartFeatureDefinition, DomainError> {
    if near.is_some() && kind != WORK_POINT_CURVE_AND_ENTITY.0 {
        let subject = format!("create point kind {kind:?} with proximity {near:?}");
        return Err(wire_err(subject, "a proximity only for curve-and-entity"));
    }
    parse_construction(kind, refs, near).and_then(point)
}

fn parse_construction(
    kind: &str,
    refs: &[String],
    near: Option<[f64; 3]>,
) -> Result<Point, DomainError> {
    Ok(match refs {
        [curve, entity] if kind == WORK_POINT_CURVE_AND_ENTITY.0 => Point::CurveAndEntity {
            curve: line_link(curve)?,
            entity: plane_link(entity)?,
            near,
        },
        [_, ..] if kind == WORK_POINT_CENTROID.0 => Point::Centroid(centroid_source(refs)?),
        [edge] if kind == WORK_POINT_MIDPOINT_OF_EDGE.0 => {
            Point::MidpointOfEdge(edge_key_link(edge)?)
        }
        [face] if kind == WORK_POINT_FACE_CENTER.0 => Point::FaceCenter(surface_link(face)?),
        _ => intersection(kind, refs)?,
    })
}

/// The area of one face, or the length of one edge or more.
fn centroid_source(refs: &[String]) -> Result<CentroidSource, DomainError> {
    if let [face] = refs
        && let Ok(face) = surface_link(face)
    {
        return Ok(CentroidSource::Face(face));
    }
    let edges = refs.iter().map(|edge| edge_key_link(edge));
    edges.collect::<Result<_, _>>().map(CentroidSource::Edges)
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
        Point::Centroid(source) => (WORK_POINT_CENTROID, centroid_refs(source)),
        Point::OnCloud(anchor) => (WORK_POINT_CLOUD, vec![("reference", anchor.item())]),
        other => described_intersection(other),
    }
}

fn centroid_refs(source: &CentroidSource) -> SelectorRefs {
    match source {
        CentroidSource::Face(face) => vec![("face", surface_text(face))],
        CentroidSource::Edges(edges) => {
            let edges = edges.iter().map(|edge| ("edge", edge_text(edge)));
            edges.collect()
        }
    }
}

fn described_intersection(point: &Point) -> (WorkPointKind, SelectorRefs) {
    let plane = |plane| ("planes", format_plane_ref(plane));
    match point {
        Point::TwoLines { first, second } => (
            WORK_POINT_TWO_LINES,
            [first, second].map(line_selection).into(),
        ),
        Point::PlaneAndLine { plane: base, line } => (
            WORK_POINT_PLANE_AXIS_INTERSECTION,
            vec![plane(base), line_selection(line)],
        ),
        Point::CurveAndEntity { curve, entity, .. } => {
            let refs = vec![line_selection(curve), entity_selection(entity)];
            (WORK_POINT_CURVE_AND_ENTITY, refs)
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
    let (kind, refs) = match point.attachment() {
        // The attachment of the API tells the parent.
        Some(PointAttachment::Surface { .. }) => (WORK_POINT_ON_SURFACE, Vec::new()),
        Some(_) => (WORK_POINT_ON_CURVE, Vec::new()),
        None => described_point(point.construction()),
    };
    (kind.0.into_owned(), refs)
}

/// The place that selects one of the points where a curve meets a plane or a face.
fn nearest_to(definition: &PartFeatureDefinition) -> Option<[f64; 3]> {
    let PartFeatureDefinition::WorkPoint(point) = definition else {
        return None;
    };
    match point.construction() {
        Point::CurveAndEntity { near, .. } => *near,
        _ => None,
    }
}

fn hydrate_edit(definition: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let mut shown = selector_values(described(definition).1);
    if let Some(near) = nearest_to(definition) {
        shown.insert(NEAR.into(), sel_val(vec![fixed_point_text(near)]));
    }
    shown
}

fn entity_selection(entity: &WorkPlaneReference) -> (&'static str, String) {
    match entity {
        WorkPlaneReference::Face(face) => ("face", format!("face:{}", hex_key(face.key()))),
        plane => ("planes", format_plane_ref(plane)),
    }
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    definition: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let near = nearest_to(definition);
    parse(&described(definition).0, &edited_refs(request)?, near)
}
