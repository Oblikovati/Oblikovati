// SPDX-License-Identifier: GPL-2.0-only
//! Edit seed hydration, axis resolution, and request conversion for Circular Pattern (#3918).
use crate::runtime::gui_dto_bridge::{FromGui, ToGui};
use oblikovati_automation::CircularPatternInputs;
use oblikovati_gui::{
    GuiCircularPatternAxisRef, GuiCircularPatternEditSeed, GuiCircularPatternPointRef,
    GuiCircularPatternRequest,
};
use oblikovati_model::{
    feature::{
        FeatureId,
        circular_pattern::{CircularPatternExtents, ResolvedCircularAxis},
        part::PartFeatureDefinition,
        work_geometry::WorkGeometryEvaluation,
    },
    history::DocumentSnapshot,
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiCircularPatternEditSeed> {
    let mut seeds = BTreeMap::new();
    for feature in snapshot.work_geometry.features() {
        let PartFeatureDefinition::CircularPattern(def) = feature.definition() else {
            continue;
        };
        let recipe = def.recipe();
        let angle_degrees = recipe
            .angle
            .resolve(&snapshot.parameters)
            .map(f64::to_degrees)
            .unwrap_or(360.0);
        let axis_label = axis_label(snapshot, recipe.axis_ref.to_gui(), recipe.direction);
        let base_point_label = point_label(snapshot, recipe.base_point.to_gui());
        let extents = recipe.extents.as_ref();
        let boundary_face = extents.and_then(|e| e.boundary_face.clone());
        let boundary_label = if boundary_face.is_some() {
            "1 Boundary".to_string()
        } else {
            String::new()
        };
        let offset_mm = extents.map_or(0.0, |e| e.offset_cm * 10.0);
        let inclusion = extents.map_or(Default::default(), |e| e.inclusion);
        let occurrence_base = extents.and_then(|e| e.occurrence_base);
        let occurrence_base_label = point_label(snapshot, occurrence_base.to_gui());
        seeds.insert(
            feature.id(),
            GuiCircularPatternEditSeed {
                sources: recipe.sources.clone(),
                count: recipe.count,
                angle_degrees,
                spacing: recipe.spacing.to_gui(),
                axis_ref: recipe.axis_ref.to_gui(),
                axis_origin: recipe.origin,
                axis_direction: recipe.direction,
                axis_label,
                mid_plane: recipe.mid_plane,
                orientation: recipe.orientation.to_gui(),
                base_point: recipe.base_point.to_gui(),
                base_point_label,
                irregular_members: recipe.irregular_members.clone().to_gui(),
                compute_method: recipe.compute_method.to_gui(),
                boundary_face,
                boundary_label,
                offset_mm,
                inclusion: inclusion.to_gui(),
                occurrence_base: occurrence_base.to_gui(),
                occurrence_base_label,
            },
        );
    }
    seeds
}

pub(super) fn request_to_inputs(
    datums: &WorkGeometryEvaluation,
    request: &GuiCircularPatternRequest,
) -> Option<CircularPatternInputs> {
    if request.sources.is_empty() || request.count == 0 {
        return None;
    }
    let axis = resolve_axis(datums, request)?;
    let extents = request
        .boundary_face
        .as_ref()
        .map(|face_key| CircularPatternExtents {
            boundary_face: Some(face_key.clone()),
            offset_cm: request.offset_mm / 10.0,
            inclusion: request.inclusion.from_gui(),
            occurrence_base: request.occurrence_base.from_gui(),
        });
    Some(CircularPatternInputs {
        sources: request.sources.clone(),
        count: request.count,
        angle_radians: request.angle_degrees.to_radians(),
        origin: axis.origin,
        direction: axis.direction,
        axis_ref: request.axis_ref.from_gui(),
        mid_plane: request.mid_plane,
        spacing: request.spacing.from_gui(),
        suppressed: BTreeSet::new(),
        orientation: request.orientation.from_gui(),
        base_point: request.base_point.from_gui(),
        irregular_members: request.irregular_members.clone().from_gui(),
        compute_method: request.compute_method.from_gui(),
        extents,
    })
}

pub(super) fn resolve_axis(
    datums: &WorkGeometryEvaluation,
    request: &GuiCircularPatternRequest,
) -> Option<ResolvedCircularAxis> {
    match request.axis_ref {
        Some(GuiCircularPatternAxisRef::Origin(origin)) => Some(ResolvedCircularAxis {
            origin: [0.0; 3],
            direction: origin.direction(),
        }),
        Some(GuiCircularPatternAxisRef::WorkAxis(id)) => {
            let axis = datums.axis(id).ok()?;
            Some(ResolvedCircularAxis {
                origin: axis.origin(),
                direction: axis.direction(),
            })
        }
        Some(GuiCircularPatternAxisRef::Custom { origin, direction }) => {
            Some(ResolvedCircularAxis { origin, direction })
        }
        None => Some(ResolvedCircularAxis {
            origin: request.axis_origin.unwrap_or([0.0; 3]),
            direction: request.axis_direction?,
        }),
    }
}

fn axis_label(
    snapshot: &DocumentSnapshot,
    axis_ref: Option<GuiCircularPatternAxisRef>,
    direction: [f64; 3],
) -> String {
    match axis_ref {
        Some(GuiCircularPatternAxisRef::Origin(origin)) => origin.label().to_string(),
        Some(GuiCircularPatternAxisRef::WorkAxis(id)) => snapshot
            .work_geometry
            .get(id)
            .map(|f| f.name().to_string())
            .unwrap_or_else(|_| format!("Work Axis{}", id.0)),
        Some(GuiCircularPatternAxisRef::Custom { .. }) | None => {
            if direction[0].abs() > 0.99 {
                "X Axis".to_string()
            } else if direction[1].abs() > 0.99 {
                "Y Axis".to_string()
            } else if direction[2].abs() > 0.99 {
                "Z Axis".to_string()
            } else {
                "Axis".to_string()
            }
        }
    }
}

fn point_label(
    snapshot: &DocumentSnapshot,
    point_ref: Option<GuiCircularPatternPointRef>,
) -> String {
    match point_ref {
        None => String::new(),
        Some(GuiCircularPatternPointRef::OriginCenter) => "Center Point".to_string(),
        Some(GuiCircularPatternPointRef::WorkPoint(id)) => snapshot
            .work_geometry
            .get(id)
            .map(|f| f.name().to_string())
            .unwrap_or_else(|_| format!("Work Point{}", id.0)),
        Some(GuiCircularPatternPointRef::Custom(_)) => "1 Point".to_string(),
    }
}

/// Rotate a 3D point around an axis line by `radians` using Rodrigues' rotation formula.
pub(super) fn rotate_point(
    point: [f64; 3],
    origin: [f64; 3],
    direction: [f64; 3],
    radians: f64,
) -> [f64; 3] {
    let len = (direction[0].powi(2) + direction[1].powi(2) + direction[2].powi(2)).sqrt();
    if len <= 1e-12 {
        return point;
    }
    let k = [direction[0] / len, direction[1] / len, direction[2] / len];
    let v = [
        point[0] - origin[0],
        point[1] - origin[1],
        point[2] - origin[2],
    ];
    let (s, c) = radians.sin_cos();
    let k_dot_v = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
    let k_cross_v = [
        k[1] * v[2] - k[2] * v[1],
        k[2] * v[0] - k[0] * v[2],
        k[0] * v[1] - k[1] * v[0],
    ];
    [
        origin[0] + v[0] * c + k_cross_v[0] * s + k[0] * k_dot_v * (1.0 - c),
        origin[1] + v[1] * c + k_cross_v[1] * s + k[1] * k_dot_v * (1.0 - c),
        origin[2] + v[2] * c + k_cross_v[2] * s + k[2] * k_dot_v * (1.0 - c),
    ]
}
