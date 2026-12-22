// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the offset, bridge, and fill surfaces as API arguments (#4308).
use crate::{
    feature::surfacing_feature::{SurfacingGeometryRef, SurfacingOperation},
    features::{
        PartFeatureKind,
        panel_input::{PanelInput, PanelRequest, PanelRequestFn},
        spec::prelude::*,
    },
    surfacing::tool_contract::ContinuityOrder,
};
use oblikovati_api::wire::featureargs::{
    KIND_BRIDGE_SURFACE, KIND_FILL_SURFACE, KIND_SURFACE_OFFSET,
};
use serde_json::json;

const CONTINUITY: &[&str] = &["G0", "G1", "G2", "G3"];

const fn surfaces(label: &'static str, min_count: usize, max_count: usize) -> FieldBlueprint {
    FieldBlueprint::Selector {
        id: "surfaces",
        label,
        kind: SelectorKind::Face,
        min_count,
        max_count: Some(max_count),
    }
}

const fn continuity(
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

pub(super) const FILL_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "fill_surface",
    title: "Fill Surface",
    collapsed: false,
    fields: &[
        surfaces("Boundary Surfaces", 3, 8),
        continuity("continuity", "Continuity", "G1"),
    ],
}];

pub(super) const BRIDGE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "bridge_surface",
    title: "Bridge Surface",
    collapsed: false,
    fields: &[
        surfaces("Surfaces", 2, 2),
        continuity("continuityA", "Continuity A", "G2"),
        continuity("continuityB", "Continuity B", "G2"),
    ],
}];

pub(super) const OFFSET_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_offset",
    title: "Surface Offset",
    collapsed: false,
    fields: &[
        surfaces("Surface", 1, 1),
        FieldBlueprint::Quantity {
            id: "distance",
            label: "Distance",
            dimension: Dimension::Length,
            default_expr: "1.0 cm",
        },
    ],
}];

pub(super) fn panel_request(kind: PartFeatureKind) -> Option<PanelRequestFn> {
    Some(match kind {
        PartFeatureKind::FillSurface => fill_request,
        PartFeatureKind::BridgeSurface => bridge_request,
        PartFeatureKind::SurfaceOffset => offset_request,
        _ => return None,
    })
}

fn fill_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let keys = input.surfaces("surfaces")?;
    if keys.len() < 3 {
        return Err(input.refuse("surfaces", "three or more surfaces around the opening"));
    }
    let args = json!({
        "sides": keys.len(),
        "surfaceKeys": keys,
        "continuity": input.choice("continuity")?.to_lowercase(),
    });
    Ok(PanelRequest::feature(KIND_FILL_SURFACE, args))
}

fn bridge_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        "surfaceKeys": input.surfaces("surfaces")?,
        "continuityA": input.choice("continuityA")?.to_lowercase(),
        "continuityB": input.choice("continuityB")?.to_lowercase(),
    });
    Ok(PanelRequest::feature(KIND_BRIDGE_SURFACE, args))
}

fn offset_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        "surfaceKeys": input.surfaces("surfaces")?,
        "distance": input.expression("distance")?,
    });
    Ok(PanelRequest::feature(KIND_SURFACE_OFFSET, args))
}

fn operation(def: &PartFeatureDefinition) -> Option<&SurfacingOperation> {
    match def {
        PartFeatureDefinition::Surfacing(surface) => Some(surface.operation()),
        _ => None,
    }
}

/// The selected surfaces as reference keys.
fn shown_surfaces(def: &PartFeatureDefinition) -> PanelValue {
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
fn shown_continuity(order: ContinuityOrder) -> PanelValue {
    choice_value(match order {
        ContinuityOrder::G1Tangent => "G1",
        ContinuityOrder::G2Curvature => "G2",
        ContinuityOrder::G3CurvatureRate => "G3",
        _ => "G0",
    })
}

pub(super) fn hydrate_fill(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let order = match def {
        PartFeatureDefinition::Surfacing(surface) => surface
            .boundary_options()
            .and_then(|options| options.constraints.first())
            .map_or(ContinuityOrder::G0Position, |side| side.continuity),
        _ => return InitialPanelValues::new(),
    };
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("continuity", shown_continuity(order)),
    ])
}

pub(super) fn hydrate_bridge(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::FreeformBlend { spec }) = operation(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("continuityA", shown_continuity(spec.continuity_a)),
        ("continuityB", shown_continuity(spec.continuity_b)),
    ])
}

pub(super) fn hydrate_offset(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::SurfaceOffset { distance, .. }) = operation(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("distance", expr_val(*distance, "cm")),
    ])
}
