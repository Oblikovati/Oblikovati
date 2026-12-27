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
        datum_refs::{SelectorRefs, edited_refs, plane_link, selector_values},
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        spec::{FieldBlueprint, PartSliceMeta, PartSliceSpec, SectionBlueprint, open_section},
        wire_helpers::{
            axis_ref,
            dto::{decode_wire_ref, format_axis_ref, format_plane_ref},
            wire_err,
        },
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::{
    types::{
        SMALL_ICON_BUTTON, WORK_POINT_ON_POINT, WORK_POINT_PLANE_AXIS_INTERSECTION,
        WORK_POINT_THREE_PLANES, WORK_POINT_TWO_LINES,
    },
    wire::{EditFeatureArgs, METHOD_WORK_POINTS_CREATE},
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DomainError;
use serde_json::json;

const EXPECTED: &str = "two axes, one plane and one axis, or three planes";

const FIELDS: &[FieldBlueprint] = &[
    picks("planes", "Planes", SelectorKind::WorkPlane, 0, Some(3)),
    picks("axis", "Axes", SelectorKind::Axis, 0, Some(2)),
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
        prompt: "Select two axes, a plane and an axis, or three planes",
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
    let (planes, axes) = (input.plane_links("planes")?, input.axis_links("axis")?);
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
    let is = |other: &str| kind == other;
    point(match refs {
        [first, second] if is(&WORK_POINT_TWO_LINES.0) => Point::TwoLines {
            first: axis_ref(first)?,
            second: axis_ref(second)?,
        },
        [plane, line] if is(&WORK_POINT_PLANE_AXIS_INTERSECTION.0) => Point::PlaneAndLine {
            plane: plane_link(plane)?,
            line: axis_ref(line)?,
        },
        [a, b, c] if is(&WORK_POINT_THREE_PLANES.0) => {
            Point::ThreePlanes([plane_link(a)?, plane_link(b)?, plane_link(c)?])
        }
        _ => {
            let subject = format!("create point kind {kind:?} with refs {refs:?}");
            return Err(wire_err(
                subject,
                format!("a supported kind with {EXPECTED}"),
            ));
        }
    })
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

/// The API kind and the references of a point; other definitions have no references.
pub(super) fn described(definition: &PartFeatureDefinition) -> (String, SelectorRefs) {
    let PartFeatureDefinition::WorkPoint(point) = definition else {
        return (String::new(), Vec::new());
    };
    let plane = |plane| ("planes", format_plane_ref(plane));
    let axis = |axis| ("axis", format_axis_ref(axis));
    let (kind, refs) = match point.construction() {
        Point::OnVertex(vertex) => {
            let text = format!("vertex:{}", hex_key(vertex.key()));
            (WORK_POINT_ON_POINT, vec![("reference", text)])
        }
        Point::LoopCenter(edge) => {
            let text = format!("edge:{}", hex_key(edge.key()));
            (WORK_POINT_ON_POINT, vec![("reference", text)])
        }
        Point::TwoLines { first, second } => {
            (WORK_POINT_TWO_LINES, vec![axis(*first), axis(*second)])
        }
        Point::PlaneAndLine { plane: base, line } => (
            WORK_POINT_PLANE_AXIS_INTERSECTION,
            vec![plane(base), axis(*line)],
        ),
        Point::ThreePlanes(planes) => (WORK_POINT_THREE_PLANES, planes.iter().map(plane).collect()),
        Point::Grounded(_) => return (String::new(), Vec::new()),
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
