// SPDX-License-Identifier: GPL-2.0-only
//! `WorkPlane.Midplane` and `WorkPlane.Tangent`: planes that follow faces of a body (#4425).
use super::WIRE;
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        work_geometry::DatumAngle,
        work_plane::{
            PlaneSource, WorkPlaneEdgeReference as Line, WorkPlaneExtendedDefinition as Plane,
            WorkPlaneReference,
        },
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
        SMALL_ICON_BUTTON, WORK_PLANE_LINE_AND_POINT, WORK_PLANE_LINE_AND_TANGENT,
        WORK_PLANE_LINE_PLANE_ANGLE, WORK_PLANE_NORMAL_TO_CURVE, WORK_PLANE_PLANE_AND_POINT,
        WORK_PLANE_PLANE_AND_TANGENT, WORK_PLANE_POINT_AND_TANGENT, WORK_PLANE_SLICE,
        WORK_PLANE_THREE_POINTS, WORK_PLANE_TORUS_MID_PLANE, WORK_PLANE_TWO_LINES,
        WORK_PLANE_TWO_PLANES, WORK_PLANE_VIEW,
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
    label: "Work Plane: Midplane",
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
    selects_result: false,
};

pub(crate) const TANGENT_SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "WorkPlane.Tangent",
        label: "Work Plane: Tangent Plane",
        alias: "WPTG",
        primary_word: "TANPLANE",
        syntax: "TANPLANE (face) (plane, axis, edge, or point)",
        prompt: "Select a surface or round face, and a plane, axis, edge, or point",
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
    let plane = match refs {
        [torus] if kind == WORK_PLANE_TORUS_MID_PLANE.0 => Some(Plane::MidplaneOfTorus {
            surface: surface_link(torus)?,
        }),
        [first, second] => two_link_plane(kind, first, second)?,
        [a, b, c] if kind == WORK_PLANE_THREE_POINTS.0 => Some(Plane::ThreePoints {
            points: [vertex_link(a)?, vertex_link(b)?, vertex_link(c)?],
        }),
        _ => None,
    };
    let plane = plane.ok_or_else(|| {
        let subject = format!("create plane kind {kind:?} with refs {refs:?}");
        let expected = format!(
            "a supported kind with {MIDPLANE}, {TANGENT}, two lines, or a line and a point"
        );
        wire_err(subject, expected)
    })?;
    Ok(PartFeatureDefinition::WorkPlaneExtended(Box::new(plane)))
}

fn two_link_plane(kind: &str, first: &str, second: &str) -> Result<Option<Plane>, DomainError> {
    if kind == WORK_PLANE_TWO_PLANES.0 {
        let (first, second) = (plane_link(first)?, plane_link(second)?);
        return Ok(Some(Plane::MidplaneTwoPlanes { first, second }));
    }
    if kind == WORK_PLANE_TWO_LINES.0 {
        let (first, second) = (line_link(first)?, line_link(second)?);
        return Ok(Some(Plane::TwoCoplanarEdges { first, second }));
    }
    if kind == WORK_PLANE_NORMAL_TO_CURVE.0 {
        return normal_plane(first, second).map(Some);
    }
    match point_plane(kind, first, second)? {
        Some(plane) => Ok(Some(plane)),
        None => tangent_plane(kind, first, second),
    }
}

/// A plane through a point and parallel to a plane, or through a line.
fn point_plane(kind: &str, first: &str, point: &str) -> Result<Option<Plane>, DomainError> {
    let is_parallel = kind == WORK_PLANE_PLANE_AND_POINT.0;
    if !is_parallel && kind != WORK_PLANE_LINE_AND_POINT.0 {
        return Ok(None);
    }
    let point = vertex_link(point)?;
    Ok(Some(match is_parallel {
        true => Plane::ParallelThroughPoint {
            base: plane_link(first)?,
            point,
        },
        false => Plane::LineAndPoint {
            line: line_link(first)?,
            point,
        },
    }))
}

/// A plane that touches `face` and that a plane, a line, or a point gives the direction.
fn tangent_plane(kind: &str, other: &str, face: &str) -> Result<Option<Plane>, DomainError> {
    let surface = || surface_link(face);
    let plane = match kind {
        k if k == WORK_PLANE_PLANE_AND_TANGENT.0 => Plane::TangentParallelToPlane {
            plane: plane_link(other)?,
            surface: surface()?,
        },
        k if k == WORK_PLANE_LINE_AND_TANGENT.0 => Plane::TangentThroughEdge {
            edge: line_link(other)?,
            surface: surface()?,
        },
        k if k == WORK_PLANE_POINT_AND_TANGENT.0 => Plane::TangentThroughPoint {
            point: vertex_link(other)?,
            surface: surface()?,
        },
        _ => return Ok(None),
    };
    Ok(Some(plane))
}

fn normal_plane(line: &str, point: &str) -> Result<Plane, DomainError> {
    let point = vertex_link(point)?;
    Ok(match line_link(line)? {
        Line::TopologyEdge(edge) => Plane::NormalToEdgeAtPoint { edge, point },
        axis => Plane::NormalToAxisThroughPoint { axis, point },
    })
}

/// A plane at an angle to another plane around an edge of a body.
pub(super) fn angle_around_edge(
    edge: &str,
    base: WorkPlaneReference,
    angle: DatumAngle,
) -> Result<PartFeatureDefinition, DomainError> {
    let edge = line_link(edge)?;
    let plane = Plane::AngleToPlaneAroundEdge { base, edge, angle };
    Ok(PartFeatureDefinition::WorkPlaneExtended(Box::new(plane)))
}

/// The angle of a plane that has one.
pub(super) fn angle(definition: &PartFeatureDefinition) -> Option<DatumAngle> {
    match definition {
        PartFeatureDefinition::AtAngleAboutAxis(plane) => Some(plane.angle),
        PartFeatureDefinition::WorkPlaneExtended(plane) => match plane.as_ref() {
            Plane::AngleToPlaneAroundEdge { angle, .. } => Some(*angle),
            _ => None,
        },
        _ => None,
    }
}

/// The API kind and the references of a plane of this slice; other definitions have no references.
pub(super) fn described(definition: &PartFeatureDefinition) -> (String, SelectorRefs) {
    let PartFeatureDefinition::WorkPlaneExtended(plane) = definition else {
        return (String::new(), Vec::new());
    };
    if let Plane::Placed(placed) = plane.as_ref() {
        let kind = match placed.source() {
            PlaneSource::View => WORK_PLANE_VIEW,
            PlaneSource::Slice => WORK_PLANE_SLICE,
        };
        return (kind.0.into_owned(), Vec::new());
    }
    let flat = described_flat(plane).or_else(|| described_at_point(plane));
    flat.unwrap_or_else(|| described_round(plane))
}

fn described_flat(plane: &Plane) -> Option<(String, SelectorRefs)> {
    let (kind, refs) = match plane {
        Plane::MidplaneTwoPlanes { first, second } => {
            (WORK_PLANE_TWO_PLANES, two_plane_refs(first, second))
        }
        Plane::TwoCoplanarEdges { first, second } => {
            (WORK_PLANE_TWO_LINES, two_line_refs(first, second))
        }
        Plane::NormalToEdgeAtPoint { edge, point } => (
            WORK_PLANE_NORMAL_TO_CURVE,
            normal_curve_refs(("edge", edge_text(edge)), point),
        ),
        Plane::NormalToAxisThroughPoint { axis, point } => (
            WORK_PLANE_NORMAL_TO_CURVE,
            normal_curve_refs(line_selection(axis), point),
        ),
        _ => return None,
    };
    Some((kind.0.into_owned(), refs))
}

/// The planes that go through points of the part or vertices, or turn around a line.
fn described_at_point(plane: &Plane) -> Option<(String, SelectorRefs)> {
    let base_plane = |base| ("base_plane", format_plane_ref(base));
    let (kind, refs) = match plane {
        Plane::ThreePoints { points } => {
            let points = points.iter().map(|point| ("points", vertex_text(point)));
            (WORK_PLANE_THREE_POINTS, points.collect())
        }
        Plane::ParallelThroughPoint { base, point } => {
            let refs = normal_curve_refs(base_plane(base), point);
            (WORK_PLANE_PLANE_AND_POINT, refs)
        }
        Plane::LineAndPoint { line, point } => {
            let refs = normal_curve_refs(line_selection(line), point);
            (WORK_PLANE_LINE_AND_POINT, refs)
        }
        _ => return described_angle(plane),
    };
    Some((kind.0.into_owned(), refs))
}

fn described_angle(plane: &Plane) -> Option<(String, SelectorRefs)> {
    let Plane::AngleToPlaneAroundEdge { base, edge, .. } = plane else {
        return None;
    };
    let refs = vec![line_selection(edge), ("base_plane", format_plane_ref(base))];
    Some((WORK_PLANE_LINE_PLANE_ANGLE.0.into_owned(), refs))
}

fn two_line_refs(first: &Line, second: &Line) -> SelectorRefs {
    vec![line_selection(first), line_selection(second)]
}

fn two_plane_refs(
    first: &crate::feature::work_plane::WorkPlaneReference,
    second: &crate::feature::work_plane::WorkPlaneReference,
) -> SelectorRefs {
    vec![
        ("planes", format_plane_ref(first)),
        ("planes", format_plane_ref(second)),
    ]
}

fn normal_curve_refs(
    curve: (&'static str, String),
    point: &crate::feature::work_plane::WorkPlaneVertexReference,
) -> SelectorRefs {
    vec![curve, ("point", vertex_text(point))]
}

type RoundParts<'a> = (
    &'static str,
    Option<(&'static str, String)>,
    &'a crate::feature::work_plane::WorkPlaneSurfaceReference,
);

/// The kind and the references of a plane that follows a round face.
fn described_round(plane: &Plane) -> (String, SelectorRefs) {
    let Some((kind, other, surface)) = round_plane_parts(plane) else {
        return (String::new(), Vec::new());
    };
    let refs = other
        .into_iter()
        .chain([("face", surface_text(surface))])
        .collect();
    (kind.to_owned(), refs)
}

fn round_plane_parts(plane: &Plane) -> Option<RoundParts<'_>> {
    match plane {
        Plane::MidplaneOfTorus { surface } => Some((&WORK_PLANE_TORUS_MID_PLANE.0, None, surface)),
        _ => tangent_plane_parts(plane),
    }
}

fn tangent_plane_parts(plane: &Plane) -> Option<RoundParts<'_>> {
    let (k, other, surface) = match plane {
        Plane::TangentParallelToPlane { surface, plane } => (
            &WORK_PLANE_PLANE_AND_TANGENT,
            ("planes", format_plane_ref(plane)),
            surface,
        ),
        Plane::TangentThroughEdge { surface, edge } => {
            (&WORK_PLANE_LINE_AND_TANGENT, line_selection(edge), surface)
        }
        Plane::TangentThroughPoint { surface, point } => (
            &WORK_PLANE_POINT_AND_TANGENT,
            ("point", vertex_text(point)),
            surface,
        ),
        _ => return None,
    };
    Some((&k.0, Some(other), surface))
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
