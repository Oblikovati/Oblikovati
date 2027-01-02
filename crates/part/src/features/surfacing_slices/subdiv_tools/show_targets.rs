// SPDX-License-Identifier: GPL-2.0-only
//! The panel values of the subdivision tools that follow other geometry or a direction (#4405).
use super::{
    super::{
        freeform_edits::parts::{CagePart, source_ids},
        panel_parts::{number, shown_reference},
    },
    panel::{DISTRIBUTIONS, PROFILES, fields as f},
    show::{Shown, shown_bodies},
};
use crate::{
    feature::surfacing_feature::{
        BridgeForm, BridgeProfile, CageCutPoint, CagePick, CageTool, SurfacingFeatureDefinition,
        SurfacingGeometryRef,
    },
    features::spec::prelude::*,
    surfacing::subd::{
        AlignedPart, CurveAlignment, CurveDistribution, CurveProjection, SurfaceContact,
        SurfaceProjection,
    },
};

pub(super) fn curve_values(cage: &SurfacingFeatureDefinition, tool: &CageTool) -> Shown {
    let CageTool::AlignToCurve {
        vertices,
        alignment,
    } = tool
    else {
        return Vec::new();
    };
    let picked = vec![
        (f::VERTICES, CagePart::Vertex.shown_of(cage, vertices)),
        (f::CURVE, shown_curve(cage)),
        (f::ALIGN, shown_part(alignment.part)),
    ];
    [picked, curve_settings(*alignment)].concat()
}

fn curve_settings(alignment: CurveAlignment) -> Shown {
    let by_length = alignment.distribution == CurveDistribution::ArcLength;
    let distribution = DISTRIBUTIONS[usize::from(by_length)].0;
    let (projection, view) = match alignment.projection {
        CurveProjection::Closest => ("Closest", None),
        CurveProjection::Normal => ("Normal", None),
        CurveProjection::Along(view) => ("View", Some(view)),
    };
    let mut shown = vec![
        (f::CURVE_PROJECTION, choice_value(projection)),
        (f::DISTRIBUTION, choice_value(distribution)),
        (f::MODIFY_RANGE, PanelValue::Toggle(true)),
        (f::RANGE_START, number(alignment.range[0])),
        (f::RANGE_END, number(alignment.range[1])),
    ];
    let text = |view: [f64; 3]| PanelValue::Text(view.map(|part| part.to_string()).join(","));
    shown.extend(view.map(|view| (f::VIEW, text(view))));
    shown
}

pub(super) fn surface_values(cage: &SurfacingFeatureDefinition, tool: &CageTool) -> Shown {
    let CageTool::AlignToSurface {
        vertices,
        alignment,
    } = tool
    else {
        return Vec::new();
    };
    let degree = match alignment.contact {
        SurfaceContact::Tangent => "Degree 2",
        SurfaceContact::Curvature => "Degree 3",
    };
    vec![
        (f::VERTICES, CagePart::Vertex.shown_of(cage, vertices)),
        (f::SURFACE, shown_target_surface(cage)),
        (f::ALIGN, shown_part(alignment.part)),
        (f::APPROXIMATION, choice_value(degree)),
        (f::SURFACE_PROJECTION, shown_axis(alignment.projection)),
    ]
}

fn shown_axis(projection: SurfaceProjection) -> PanelValue {
    choice_value(match projection {
        SurfaceProjection::Closest => "Closest",
        SurfaceProjection::X => "X",
        SurfaceProjection::Y => "Y",
        SurfaceProjection::Z => "Z",
    })
}

pub(super) fn symmetry_values(cage: &SurfacingFeatureDefinition, tolerance_cm: f64) -> Shown {
    let planes = cage.input_refs().face_refs.iter();
    vec![
        shown_bodies(cage),
        (f::SEAM_TOLERANCE, expr_val(tolerance_cm, "cm")),
        (
            f::SYMMETRY_PLANE,
            sel_val(planes.filter_map(shown_reference).collect()),
        ),
    ]
}

/// The settings of a bridge. A bridge along a path has no profile.
pub(super) fn form_values(cage: &SurfacingFeatureDefinition, form: BridgeForm) -> Shown {
    let profile = match form.profile {
        BridgeProfile::Blend => PROFILES[1].0,
        BridgeProfile::Linear | BridgeProfile::Path => PROFILES[0].0,
    };
    vec![
        (f::ROTATION, expr_val(form.rotation_deg, "deg")),
        (f::FLIP_1, PanelValue::Toggle(form.flips[0])),
        (f::FLIP_2, PanelValue::Toggle(form.flips[1])),
        (f::PROFILE, choice_value(profile)),
        (f::PATH, shown_curve(cage)),
    ]
}

pub(super) fn cut_points(
    cage: &SurfacingFeatureDefinition,
    path: &[CageCutPoint],
) -> (&'static str, PanelValue) {
    let bodies = source_ids(cage);
    let item = |point: &CageCutPoint| {
        let [body, edge] = point.edge;
        let id = bodies.get(body).copied().unwrap_or_default();
        format!("freeform/{id}/edge/{edge}@{}", point.at)
    };
    (f::CUT_POINTS, sel_val(path.iter().map(item).collect()))
}

pub(super) fn extrusion_values(cage: &SurfacingFeatureDefinition, tool: &CageTool) -> Shown {
    let CageTool::Extrude {
        faces,
        edges,
        extrusion,
        is_new_body,
    } = tool
    else {
        return Vec::new();
    };
    let picked = vec![
        (f::EXTRUDE_TYPE, extruded_parts([faces, edges])),
        (f::FACES, CagePart::Face.shown_of(cage, faces)),
        (f::EDGES, CagePart::Edge.shown_of(cage, edges)),
        (f::EXTRUDE_DISTANCE, expr_val(extrusion.distance_cm, "cm")),
        (f::WELD_TOGETHER, PanelValue::Toggle(extrusion.together)),
        (f::AS_NEW_BODIES, PanelValue::Toggle(*is_new_body)),
    ];
    [picked, shown_direction(extrusion.direction)].concat()
}

fn extruded_parts([faces, edges]: [&[CagePick]; 2]) -> PanelValue {
    choice_value(match (faces.is_empty(), edges.is_empty()) {
        (_, true) => "Subdiv Faces",
        (true, false) => "Subdiv Edges",
        (false, false) => "All",
    })
}

/// A direction of an axis that the user selected is a text, because the feature does not follow
/// the axis.
fn shown_direction(direction: Option<[f64; 3]>) -> Shown {
    let axis = match direction {
        None => return vec![(f::DIRECTION_TYPE, choice_value("Normal"))],
        Some([1.0, 0.0, 0.0]) => "X",
        Some([0.0, 1.0, 0.0]) => "Y",
        Some([0.0, 0.0, 1.0]) => "Z",
        Some(other) => {
            let text = other.map(|part| part.to_string()).join(",");
            return vec![
                (f::DIRECTION_TYPE, choice_value("Vector")),
                (f::DIRECTION_KEPT, PanelValue::Text(text)),
            ];
        }
    };
    vec![
        (f::DIRECTION_TYPE, choice_value("Global")),
        (f::DIRECTION_AXIS, choice_value(axis)),
    ]
}

fn shown_part(part: AlignedPart) -> PanelValue {
    choice_value(match part {
        AlignedPart::ControlCage => "Control Cage",
        AlignedPart::LimitSurface => "Limit Surface",
    })
}

fn shown_curve(cage: &SurfacingFeatureDefinition) -> PanelValue {
    let curves = cage.input_refs().sketch_curve_refs.iter();
    sel_val(curves.filter_map(shown_reference).collect())
}

fn shown_target_surface(cage: &SurfacingFeatureDefinition) -> PanelValue {
    let key = |target: &SurfacingGeometryRef| match target {
        SurfacingGeometryRef::SurfaceBody { reference_key, .. } => reference_key.clone(),
        _ => None,
    };
    let targets = cage.input_refs().face_refs.iter();
    sel_val(targets.filter_map(key).collect())
}
