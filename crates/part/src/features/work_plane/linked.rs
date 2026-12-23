// SPDX-License-Identifier: GPL-2.0-only
//! `WorkPlane.Midplane` and `WorkPlane.Tangent`: planes that follow faces of a body (#4425).
use super::WIRE;
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        work_plane::{WorkPlaneEdgeReference as Line, WorkPlaneExtendedDefinition as Plane},
    },
    features::{
        datum_refs::{
            SelectorRefs, edge_text, edited_refs, line_link, line_selection, plane_link, ref_texts,
            selector_values, surface_link, surface_text, vertex_link, vertex_text,
        },
        field::{one_pick, picks},
        panel_input::{PanelInput, PanelRequest},
        spec::{FieldBlueprint, PartSliceMeta, PartSliceSpec, open_section},
        wire_helpers::{dto::format_plane_ref, wire_err},
    },
};
use oblikovati_api::{
    types::{
        SMALL_ICON_BUTTON, WORK_PLANE_LINE_AND_TANGENT, WORK_PLANE_NORMAL_TO_CURVE,
        WORK_PLANE_PLANE_AND_TANGENT, WORK_PLANE_POINT_AND_TANGENT, WORK_PLANE_TORUS_MID_PLANE,
        WORK_PLANE_TWO_LINES, WORK_PLANE_TWO_PLANES,
    },
    wire::{EditFeatureArgs, METHOD_WORK_PLANES_CREATE},
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DomainError;
use serde_json::json;

const MIDPLANE: &str = "two planes, or one torus face";
const TANGENT: &str = "one round face, and one plane, axis, edge, or point";

const MIDPLANE_FIELDS: &[FieldBlueprint] = &[
    picks(
        "planes",
        "Two Planes or Faces",
        SelectorKind::WorkPlane,
        0,
        Some(2),
    ),
    picks("face", "Torus Face", SelectorKind::Face, 0, Some(1)),
];

const TANGENT_FIELDS: &[FieldBlueprint] = &[
    one_pick("face", "Tangent Face", SelectorKind::Face),
    picks(
        "planes",
        "Parallel Plane",
        SelectorKind::WorkPlane,
        0,
        Some(1),
    ),
    picks("axis", "Through Axis", SelectorKind::Axis, 0, Some(1)),
    picks("edge", "Through Edge", SelectorKind::Edge, 0, Some(1)),
    picks("point", "Through Point", SelectorKind::Vertex, 0, Some(1)),
];

pub(super) const MIDPLANE_META: PartSliceMeta = PartSliceMeta {
    command_id: "WorkPlane.Midplane",
    label: "Midplane",
    tab: "3D Model",
    category: "Work Features",
    alias: "WPM",
    primary_word: "MIDPLANE",
    aliases: &[],
    syntax: "MIDPLANE (plane1) (plane2)",
    prompt: "Select two planes or planar faces, or one torus face",
    options: &[],
    default_chord: None,
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    supports_dim_input: false,
    wire_endpoints: WIRE,
};

pub(crate) const MIDPLANE_SPEC: PartSliceSpec = PartSliceSpec {
    meta: MIDPLANE_META,
    sections: &[open_section(
        "work_plane_midplane",
        "Midplane",
        MIDPLANE_FIELDS,
    )],
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: |definition, _| selector_values(described(definition).1),
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request: midplane_request,
};

pub(crate) const TANGENT_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.Tangent",
        label: "Tangent Plane",
        alias: "WPTG",
        primary_word: "TANPLANE",
        syntax: "TANPLANE (face) (plane, axis, edge, or point)",
        prompt: "Select a round face, and a plane, an axis, an edge, or a point",
        ..MIDPLANE_META
    },
    sections: &[open_section(
        "work_plane_tangent",
        "Tangent to Face",
        TANGENT_FIELDS,
    )],
    panel_request: tangent_request,
    ..MIDPLANE_SPEC
};

pub(super) fn create(kind: &str, refs: &[&String]) -> PanelRequest {
    let body = json!({ "kind": kind, "refs": refs });
    PanelRequest::call(METHOD_WORK_PLANES_CREATE, body)
}

fn midplane_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (planes, faces) = (input.plane_links("planes")?, input.face_links("face")?);
    match (&planes[..], &faces[..]) {
        ([first, second], []) => Ok(create(&WORK_PLANE_TWO_PLANES.0, &[first, second])),
        ([], [torus]) => Ok(create(&WORK_PLANE_TORUS_MID_PLANE.0, &[torus])),
        selection => {
            let subject = format!("WorkPlane.Midplane {selection:?}");
            Err(wire_err(subject, MIDPLANE))
        }
    }
}

fn tangent_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("face")?;
    let face = input.face_links("face")?.remove(0);
    let mut lines = input.axis_links("axis")?;
    lines.extend(input.edge_links("edge")?);
    let (planes, points) = (input.plane_links("planes")?, input.point_links("point")?);
    let (kind, other) = match (&planes[..], &lines[..], &points[..]) {
        ([plane], [], []) => (WORK_PLANE_PLANE_AND_TANGENT, plane),
        ([], [line], []) => (WORK_PLANE_LINE_AND_TANGENT, line),
        ([], [], [point]) => (WORK_PLANE_POINT_AND_TANGENT, point),
        selection => {
            let subject = format!("WorkPlane.Tangent {selection:?}");
            return Err(wire_err(subject, TANGENT));
        }
    };
    Ok(create(&kind.0, &[other, &face]))
}

/// Read the references of a midplane or of a tangent plane.
pub(super) fn parse(kind: &str, refs: &[String]) -> Result<PartFeatureDefinition, DomainError> {
    let is = |other: &str| kind == other;
    let plane = match refs {
        [first, second] if is(&WORK_PLANE_TWO_PLANES.0) => Plane::MidplaneTwoPlanes {
            first: plane_link(first)?,
            second: plane_link(second)?,
        },
        [torus] if is(&WORK_PLANE_TORUS_MID_PLANE.0) => Plane::MidplaneOfTorus {
            surface: surface_link(torus)?,
        },
        [plane, face] if is(&WORK_PLANE_PLANE_AND_TANGENT.0) => Plane::TangentParallelToPlane {
            plane: plane_link(plane)?,
            surface: surface_link(face)?,
        },
        [line, face] if is(&WORK_PLANE_LINE_AND_TANGENT.0) => Plane::TangentThroughEdge {
            edge: line_link(line)?,
            surface: surface_link(face)?,
        },
        [point, face] if is(&WORK_PLANE_POINT_AND_TANGENT.0) => Plane::TangentThroughPoint {
            point: vertex_link(point)?,
            surface: surface_link(face)?,
        },
        [first, second] if is(&WORK_PLANE_TWO_LINES.0) => Plane::TwoCoplanarEdges {
            first: line_link(first)?,
            second: line_link(second)?,
        },
        [line, point] if is(&WORK_PLANE_NORMAL_TO_CURVE.0) => normal_plane(line, point)?,
        _ => {
            let subject = format!("create plane kind {kind:?} with refs {refs:?}");
            return Err(wire_err(
                subject,
                format!(
                    "a supported kind with {MIDPLANE}, {TANGENT}, two lines, or a line and a point"
                ),
            ));
        }
    };
    Ok(PartFeatureDefinition::WorkPlaneExtended(Box::new(plane)))
}

fn normal_plane(line: &str, point: &str) -> Result<Plane, DomainError> {
    let point = vertex_link(point)?;
    Ok(match line_link(line)? {
        Line::TopologyEdge(edge) => Plane::NormalToEdgeAtPoint { edge, point },
        axis => Plane::NormalToAxisThroughPoint { axis, point },
    })
}

/// The API kind and the references of a plane of this slice; other definitions have no references.
pub(super) fn described(definition: &PartFeatureDefinition) -> (String, SelectorRefs) {
    let PartFeatureDefinition::WorkPlaneExtended(plane) = definition else {
        return (String::new(), Vec::new());
    };
    let base = |plane| ("planes", format_plane_ref(plane));
    let face = |surface| ("face", surface_text(surface));
    let (kind, refs) = match plane.as_ref() {
        Plane::MidplaneTwoPlanes { first, second } => {
            (WORK_PLANE_TWO_PLANES, vec![base(first), base(second)])
        }
        Plane::MidplaneOfTorus { surface } => (WORK_PLANE_TORUS_MID_PLANE, vec![face(surface)]),
        Plane::TangentParallelToPlane { surface, plane } => (
            WORK_PLANE_PLANE_AND_TANGENT,
            vec![base(plane), face(surface)],
        ),
        Plane::TangentThroughEdge { surface, edge } => (
            WORK_PLANE_LINE_AND_TANGENT,
            vec![line_selection(edge), face(surface)],
        ),
        Plane::TangentThroughPoint { surface, point } => {
            let point = ("point", vertex_text(point));
            (WORK_PLANE_POINT_AND_TANGENT, vec![point, face(surface)])
        }
        Plane::TwoCoplanarEdges { first, second } => (
            WORK_PLANE_TWO_LINES,
            vec![line_selection(first), line_selection(second)],
        ),
        Plane::NormalToEdgeAtPoint { edge, point } => (
            WORK_PLANE_NORMAL_TO_CURVE,
            vec![("edge", edge_text(edge)), ("point", vertex_text(point))],
        ),
        Plane::NormalToAxisThroughPoint { axis, point } => (
            WORK_PLANE_NORMAL_TO_CURVE,
            vec![line_selection(axis), ("point", vertex_text(point))],
        ),
        _ => return (String::new(), Vec::new()),
    };
    (kind.0.into_owned(), refs)
}

pub(super) fn slots(definition: &PartFeatureDefinition) -> Vec<String> {
    ref_texts(described(definition).1)
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    definition: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    parse(&described(definition).0, &edited_refs(request)?)
}
