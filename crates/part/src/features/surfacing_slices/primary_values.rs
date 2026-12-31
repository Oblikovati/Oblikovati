// SPDX-License-Identifier: GPL-2.0-only
//! The values that the boundary, ruled, and network panels show for a feature (#4308).
use super::panel_parts::{number, shown_choice, shown_continuity, shown_reference};
use crate::{
    feature::{
        part::PartFeatureDefinition,
        ruled_surface::{RuledSurfaceDefinition, RuledSurfaceType},
        surfacing_feature::{
            SquareBoundaryOptions, SurfacingFeatureDefinition, SurfacingGeometryRef,
            SurfacingOperation,
        },
    },
    features::{
        panel_values::axis_values, spec::prelude::*,
        wire_helpers::dto::resolve_open_or_closed_profile,
    },
    kernel::body_queries::hex_key,
    surfacing::{
        fillets_blends::{FlangeDirection, FlangeSpec},
        iso_curve::IsoCurve,
        tool_contract::ContinuityOrder,
    },
    vec3,
};
use oblikovati_sketch::DocumentSketchId;
use std::collections::BTreeSet;

pub(super) const RULINGS: &[(&str, &str)] = &[
    ("Normal", "normal"),
    ("Tangent", "tangent"),
    ("Sweep", "sweep"),
];

/// The profile of the sketch that has exactly these curves.
pub(super) fn profile_with(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    curves: &BTreeSet<u64>,
    open: bool,
) -> Option<usize> {
    let profile = |index| resolve_open_or_closed_profile(doc, sketch, index, None, open).ok();
    let mut profiles = (0..).map_while(profile);
    profiles.position(|profile| {
        let own = profile.outer.iter().chain(profile.holes.iter().flatten());
        own.map(|curve| curve.curve.0).collect::<BTreeSet<_>>() == *curves
    })
}

fn profile_text(sketch: DocumentSketchId, index: usize) -> String {
    format!("sketch:{}/profile/{index}", sketch.0)
}

fn shown_list(references: &[SurfacingGeometryRef]) -> PanelValue {
    sel_val(references.iter().filter_map(shown_reference).collect())
}

pub(super) fn hydrate_boundary(
    def: &PartFeatureDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    match def {
        PartFeatureDefinition::BoundaryPatch(patch) => hydrate_sketch_boundary(patch, doc),
        PartFeatureDefinition::Surfacing(surface) => boundary_of_edges(surface),
        _ => InitialPanelValues::new(),
    }
}

fn sketch_boundary_profile(
    patch: &crate::feature::boundary_patch::BoundaryPatchDefinition,
    doc: &PartDocument,
) -> Option<String> {
    let edges: Vec<_> = patch
        .edge_sets()
        .iter()
        .flat_map(|s| &s.edges)
        .copied()
        .collect();
    let curves = edges.iter().map(|edge| edge.entity().0).collect();
    let sketch = edges.first()?.sketch();
    profile_with(doc, sketch, &curves, true).map(|index| profile_text(sketch, index))
}

fn hydrate_sketch_boundary(
    patch: &crate::feature::boundary_patch::BoundaryPatchDefinition,
    doc: &PartDocument,
) -> InitialPanelValues {
    let first = patch.edge_sets().first();
    let cond = first.map_or("G0", |set| set.condition.short_label());
    let weight = first.map_or(1.0, |set| set.weight);
    let chain = PanelValue::Toggle(patch.recipe().automatic_edge_chain);
    let profile = sketch_boundary_profile(patch, doc);
    panel_map([
        ("edges", sel_val(profile.into_iter().collect())),
        ("automaticEdgeChain", chain),
        ("condition", choice_value(cond)),
        ("weight", number(weight)),
    ])
}

fn uniform_boundary_condition(options: &SquareBoundaryOptions) -> Option<(ContinuityOrder, f64)> {
    let at = |index: usize| {
        options
            .constraints
            .get(index)
            .map_or((ContinuityOrder::G0Position, 1.0), |c| {
                (c.continuity, c.tangent_scale)
            })
    };
    let first = at(0);
    let same = (0..options.constraints.len()).all(|index| at(index) == first);
    same.then_some(first)
}

fn boundary_edge_refs(
    surface: &SurfacingFeatureDefinition,
    rail_count: usize,
) -> Vec<SurfacingGeometryRef> {
    let refs = surface.input_refs();
    let all = [refs.sketch_curve_refs.as_slice(), refs.body_refs.as_slice()].concat();
    let mut edges = all[..all.len().saturating_sub(rail_count)].to_vec();
    edges.dedup();
    edges
}

/// Edges with different conditions show nothing, and the edit then refuses the feature.
fn boundary_of_edges(surface: &SurfacingFeatureDefinition) -> InitialPanelValues {
    let options = surface.boundary_options().cloned().unwrap_or_default();
    let Some((continuity, weight)) = uniform_boundary_condition(&options) else {
        return InitialPanelValues::new();
    };
    let edges = boundary_edge_refs(surface, options.guide_rail_refs.len());
    let crown = match surface.operation() {
        SurfacingOperation::Square { crown, .. } => *crown,
        _ => 0.0,
    };
    panel_map([
        ("edges", shown_list(&edges)),
        ("automaticEdgeChain", PanelValue::Toggle(true)),
        ("condition", shown_continuity(continuity)),
        ("weight", number(weight)),
        ("crown", expr_val(crown, "cm")),
        ("guideRails", shown_list(&options.guide_rail_refs)),
    ])
}

pub(super) fn hydrate_ruled(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    match def {
        PartFeatureDefinition::RuledSurface(ruled) => ruled_of_edges(ruled),
        PartFeatureDefinition::Surfacing(surface) => match surface.operation() {
            SurfacingOperation::Flange { .. } => ruled_of_side(surface),
            _ => ruled_of_sketch(surface, doc),
        },
        _ => InitialPanelValues::new(),
    }
}

fn shown_direction(direction: Option<[f64; 3]>) -> PanelValue {
    direction.map_or(sel_val(Vec::new()), |direction| {
        axis_values([0.0; 3], direction)
    })
}

fn ruled_of_edges(ruled: &RuledSurfaceDefinition) -> InitialPanelValues {
    let ruling = match ruled.ruled_type() {
        RuledSurfaceType::Normal => "normal",
        RuledSurfaceType::Tangent => "tangent",
        RuledSurfaceType::Sweep => "sweep",
    };
    let direction = ruled.vector().and_then(|vector| vector.origin_direction());
    panel_map([
        (
            "edges",
            sel_val(ruled.edges().iter().map(|edge| hex_key(edge)).collect()),
        ),
        ("type", shown_choice(RULINGS, ruling)),
        ("distance", expr_val(ruled.distance(), "cm")),
        ("draftAngle", expr_val(ruled.angle_deg(), "deg")),
        ("direction", shown_direction(direction)),
        ("flip", PanelValue::Toggle(ruled.flip())),
        ("chain", PanelValue::Toggle(ruled.automatic_edge_chain())),
    ])
}

fn ruled_of_side(surface: &SurfacingFeatureDefinition) -> InitialPanelValues {
    let SurfacingOperation::Flange { spec } = surface.operation() else {
        return InitialPanelValues::new();
    };
    let (ruling, direction) = match spec.direction {
        FlangeDirection::SurfaceNormal => ("normal", None),
        FlangeDirection::SurfaceTangent => ("tangent", None),
        FlangeDirection::PullDirection(direction) => ("sweep", Some(direction)),
    };
    panel_map([
        ("edges", flange_source(surface, spec)),
        ("type", shown_choice(RULINGS, ruling)),
        ("distance", expr_val(spec.length, "cm")),
        ("draftAngle", expr_val(spec.draft_angle_deg, "deg")),
        ("direction", shown_direction(direction)),
        ("flip", PanelValue::Toggle(spec.flip)),
        ("chain", PanelValue::Toggle(false)),
    ])
}

/// The edge of a flange, or the isoparametric curve inside its surface.
fn flange_source(surface: &SurfacingFeatureDefinition, spec: &FlangeSpec) -> PanelValue {
    let refs = surface.input_refs();
    let Some(at) = spec.iso_at else {
        return shown_list(&refs.sketch_curve_refs);
    };
    let curve = |source: &SurfacingGeometryRef| match source {
        SurfacingGeometryRef::SurfaceBody { reference_key, .. } => Some(IsoCurve {
            constant_v: !spec.edge.is_u_boundary(),
            at,
            face: reference_key.clone()?,
        }),
        _ => None,
    };
    let curves = refs.body_refs.iter().filter_map(curve);
    sel_val(curves.map(|curve| curve.to_string()).collect())
}

fn sweep_direction_and_flip(step: [f64; 3]) -> (PanelValue, bool) {
    let forward = axis_values([0.0; 3], step);
    let flip = matches!(&forward, PanelValue::Selection(axes) if axes.is_empty());
    let direction = match flip {
        true => axis_values([0.0; 3], vec3::scale(step, -1.0)),
        false => forward,
    };
    (direction, flip)
}

fn rail_sweep_step(surface: &SurfacingFeatureDefinition) -> Option<[f64; 3]> {
    let SurfacingOperation::Rail {
        rail_1, crown: 0.0, ..
    } = surface.operation()
    else {
        return None;
    };
    let [start, .., end] = rail_1.control_points.as_slice() else {
        return None;
    };
    Some(vec3::sub(*end, *start))
}

/// The wall keeps its line, not the ruling type; a line on an axis is a sweep.
fn ruled_of_sketch(surface: &SurfacingFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let Some(step) = rail_sweep_step(surface) else {
        return InitialPanelValues::new();
    };
    let (direction, flip) = sweep_direction_and_flip(step);
    let edges = sel_val(sketch_item(surface, doc).into_iter().collect());
    panel_map([
        ("edges", edges),
        ("type", shown_choice(RULINGS, "sweep")),
        ("distance", expr_val(vec3::norm(step), "cm")),
        ("direction", direction),
        ("flip", PanelValue::Toggle(flip)),
        ("chain", PanelValue::Toggle(false)),
    ])
}

/// One curve, or the profile that has all the curves.
fn sketch_item(surface: &SurfacingFeatureDefinition, doc: &PartDocument) -> Option<String> {
    let references = surface.input_refs().sketch_curve_refs.as_slice();
    if let [only] = references {
        return shown_reference(only);
    }
    let entity = |reference: &SurfacingGeometryRef| {
        let text = shown_reference(reference)?;
        text.split_once("/entity/")?.1.parse().ok()
    };
    let curves: Option<BTreeSet<u64>> = references.iter().map(entity).collect();
    let sketch = references
        .first()
        .and_then(SurfacingGeometryRef::bound_sketch_id)?;
    profile_with(doc, sketch, &curves?, true).map(|index| profile_text(sketch, index))
}

pub(super) fn hydrate_network(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return InitialPanelValues::new();
    };
    let curves = surface.input_refs().sketch_curve_refs.as_slice();
    let Some(along) = curves_along(surface.operation(), curves.len()) else {
        return InitialPanelValues::new();
    };
    let (along, across) = curves.split_at(along.min(curves.len()));
    let mut shown = super::skin::shown_options_of(surface.operation());
    shown.insert("uCurves".into(), shown_list(along));
    shown.insert("vCurves".into(), shown_list(across));
    shown
}

/// How many of `count` curves go in the U direction.
fn curves_along(operation: &SurfacingOperation, count: usize) -> Option<usize> {
    match operation {
        SurfacingOperation::Network {
            u_curves,
            crown: 0.0,
            ..
        } => Some(u_curves.len()),
        SurfacingOperation::Skin { .. } => Some(count),
        _ => None,
    }
}
