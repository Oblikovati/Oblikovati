// SPDX-License-Identifier: GPL-2.0-only
//! Fields and values that the panels of several surface tools have (#4308).
use crate::{
    feature::surfacing_feature::{SurfacingGeometryRef, SurfacingOperation},
    features::spec::prelude::*,
    surfacing::tool_contract::ContinuityOrder,
};

pub(super) use crate::features::field::{choice, quantity, toggle};

const CONTINUITY: &[&str] = &["G0", "G1", "G2", "G3"];

pub(super) const fn surfaces(
    label: &'static str,
    min_count: usize,
    max_count: usize,
) -> FieldBlueprint {
    FieldBlueprint::Selector {
        id: "surfaces",
        label,
        kind: SelectorKind::Face,
        min_count,
        max_count: Some(max_count),
    }
}

pub(super) const fn continuity(
    id: &'static str,
    label: &'static str,
    default_selected: &'static str,
) -> FieldBlueprint {
    FieldBlueprint::Choice {
        id,
        label,
        options: CONTINUITY,
        default_selected,
        radio: false,
    }
}

pub(super) fn operation(def: &PartFeatureDefinition) -> Option<&SurfacingOperation> {
    match def {
        PartFeatureDefinition::Surfacing(surface) => Some(surface.operation()),
        _ => None,
    }
}

/// The selected surfaces as reference keys.
pub(super) fn shown_surfaces(def: &PartFeatureDefinition) -> PanelValue {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return sel_val(Vec::new());
    };
    let key = |reference: &SurfacingGeometryRef| match reference {
        SurfacingGeometryRef::SurfaceBody { reference_key, .. } => reference_key.clone(),
        _ => None,
    };
    let references = surface.input_refs().body_refs.iter();
    sel_val(references.filter_map(key).collect())
}

/// An order without a name in the panel shows as G0, and the edit then refuses the feature.
pub(super) fn shown_continuity(order: ContinuityOrder) -> PanelValue {
    choice_value(match order {
        ContinuityOrder::G1Tangent => "G1",
        ContinuityOrder::G2Curvature => "G2",
        ContinuityOrder::G3CurvatureRate => "G3",
        _ => "G0",
    })
}

/// The panel text of a contract name, for a table of (panel text, contract name).
pub(super) fn shown_choice(names: &[(&str, &'static str)], name: &str) -> PanelValue {
    let found = names.iter().find(|(_, contract)| *contract == name);
    choice_value(found.map_or(name, |(label, _)| label))
}

fn shown_work_plane_ref(feature_id: Option<crate::feature::FeatureId>, plane: &str) -> String {
    match feature_id {
        Some(id) => format!("plane/{}", id.0),
        None => format!("origin/plane/{}", plane.to_lowercase()),
    }
}

fn shown_model_edge_ref(
    reference_key: &Option<String>,
    feature_id: Option<crate::feature::FeatureId>,
) -> Option<String> {
    reference_key
        .clone()
        .or_else(|| feature_id.map(|id| format!("feature:{}", id.0)))
}

fn shown_sketch_curve_ref(
    sketch_id: Option<oblikovati_sketch::DocumentSketchId>,
    reference_key: &Option<String>,
) -> Option<String> {
    Some(format!(
        "sketch:{}/{}",
        sketch_id?.0,
        reference_key.as_deref()?
    ))
}

/// The selection text of a plane, an edge, or a sketch curve.
pub(super) fn shown_reference(reference: &SurfacingGeometryRef) -> Option<String> {
    use SurfacingGeometryRef as Ref;
    match reference {
        Ref::WorkPlane {
            feature_id, plane, ..
        } => Some(shown_work_plane_ref(*feature_id, plane)),
        Ref::ModelEdge {
            reference_key,
            feature_id,
            ..
        } => shown_model_edge_ref(reference_key, *feature_id),
        Ref::SketchCurve {
            sketch_id,
            reference_key,
            ..
        } => shown_sketch_curve_ref(*sketch_id, reference_key),
        Ref::SurfaceBody { .. } => None,
    }
}

/// The name of the parameter that gives the size at this place of the arguments.
pub(super) fn linked_name(
    def: &PartFeatureDefinition,
    doc: &PartDocument,
    place: &str,
) -> Option<String> {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return None;
    };
    let id = surface.parameter_links().get(place)?;
    Some(doc.parameters().get(*id)?.name.clone())
}

/// A button that gives the first value to each field and keeps the selections.
pub(super) const RESET: FieldBlueprint = FieldBlueprint::Button {
    id: "reset",
    label: "Reset",
    press: |values| values.retain(|_, value| matches!(value, PanelValue::Selection(_))),
};

/// A button that the panel window itself uses, thus it changes no value.
pub(super) const fn window_button(id: &'static str, label: &'static str) -> FieldBlueprint {
    let press = |_: &mut InitialPanelValues| {};
    FieldBlueprint::Button { id, label, press }
}

pub(super) fn number(value: f64) -> PanelValue {
    expr_val(value, "")
}
