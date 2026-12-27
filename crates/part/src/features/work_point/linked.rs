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
    let pt = match refs {
        [a, b] if kind == WORK_POINT_TWO_LINES.0 => Point::TwoLines {
            first: axis_ref(a)?,
            second: axis_ref(b)?,
        },
        [p, l] if kind == WORK_POINT_PLANE_AXIS_INTERSECTION.0 => Point::PlaneAndLine {
            plane: plane_link(p)?,
            line: axis_ref(l)?,
        },
        [a, b, c] if kind == WORK_POINT_THREE_PLANES.0 => {
            Point::ThreePlanes([plane_link(a)?, plane_link(b)?, plane_link(c)?])
        }
        _ => return Err(unsupported_point_err(kind, refs)),
    };
    point(pt)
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

fn describe_entity_point(prefix: &str, key: &[u8]) -> (&'static str, SelectorRefs) {
    (
        WORK_POINT_ON_POINT.0.as_ref(),
        vec![("reference", format!("{prefix}:{}", hex_key(key)))],
    )
}

fn describe_point_construction(construction: &Point) -> Option<(&'static str, SelectorRefs)> {
    match construction {
        Point::OnVertex(v) => Some(describe_entity_point("vertex", v.key())),
        Point::LoopCenter(e) => Some(describe_entity_point("edge", e.key())),
        Point::TwoLines { first, second } => Some((
            WORK_POINT_TWO_LINES.0.as_ref(),
            two_axis_refs(*first, *second),
        )),
        Point::PlaneAndLine { plane, line } => Some((
            WORK_POINT_PLANE_AXIS_INTERSECTION.0.as_ref(),
            plane_line_refs(plane, *line),
        )),
        Point::ThreePlanes(ps) => Some((
            WORK_POINT_THREE_PLANES.0.as_ref(),
            ps.iter().map(|p| ("planes", format_plane_ref(p))).collect(),
        )),
        Point::Grounded(_) => None,
    }
}

fn two_axis_refs(
    first: crate::feature::work_axis::WorkAxisReference,
    second: crate::feature::work_axis::WorkAxisReference,
) -> SelectorRefs {
    vec![
        ("axis", format_axis_ref(first)),
        ("axis", format_axis_ref(second)),
    ]
}

fn plane_line_refs(
    plane: &crate::feature::work_plane::WorkPlaneReference,
    line: crate::feature::work_axis::WorkAxisReference,
) -> SelectorRefs {
    vec![
        ("planes", format_plane_ref(plane)),
        ("axis", format_axis_ref(line)),
    ]
}

/// The API kind and the references of a point; other definitions have no references.
pub(super) fn described(definition: &PartFeatureDefinition) -> (String, SelectorRefs) {
    let PartFeatureDefinition::WorkPoint(point) = definition else {
        return (String::new(), Vec::new());
    };
    describe_point_construction(point.construction())
        .map(|(k, r)| (k.to_owned(), r))
        .unwrap_or_default()
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    definition: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    parse(&described(definition).0, &edited_refs(request)?)
}
