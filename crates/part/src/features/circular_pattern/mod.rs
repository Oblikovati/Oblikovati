// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Pattern.Circular` (alias `"CPAT"`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        circular_pattern::{
            CircularPatternDefinition, CircularPatternRecipe, CircularPatternSpacing,
        },
        part::PartFeatureDefinition,
        work_geometry::DatumAngle,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            json_angle_rad, json_name, json_u64, resolve_source_feature_id, scalar, scalar_f64_at,
            scalar_int, wire_err,
        },
    },
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use serde_json::Value;
use std::collections::BTreeSet;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Circular Pattern feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Circular Pattern feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Circular Pattern feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sources",
        label: "Features / Solid",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "axis",
        label: "Rotation Axis",
        kind: SelectorKind::Axis,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Quantity {
        id: "angle",
        label: "Placement Angle",
        dimension: Dimension::Angle,
        default_expr: "360 deg",
    },
    FieldBlueprint::PositiveQuantity {
        id: "count",
        label: "Placement Count",
        dimension: Dimension::Unitless,
        default_expr: "6",
    },
    FieldBlueprint::Choice {
        id: "spacing",
        label: "Spacing",
        options: &["Sweep", "Between", "Fitted"],
        default_selected: "Sweep",
        radio: false,
    },
    FieldBlueprint::Toggle {
        id: "mid_plane",
        label: "Mid-Plane",
        default_checked: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "circular_pattern",
    title: "Circular Pattern",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Pattern.Circular",
        label: "Circular Pattern",
        tab: "3D Model",
        category: "Pattern",
        alias: "CPAT",
        primary_word: "CIRCLEPATTERN",
        aliases: &["CIRCULARPATTERN"],
        syntax: "CIRCLEPATTERN (feature) (axis) <count> <angle> [Sweep|Between|Fitted]",
        prompt: "Select feature, axis, count, and sweep angle",
        options: &["Sweep", "Between", "Fitted"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("angle"),
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let source = FeatureId(resolve_source_feature_id(doc, v)?);
    let recipe = build_circular_recipe(doc, source, v)?;
    let def = CircularPatternDefinition::new(recipe).map_err(|e| wire_err("circularPattern", e))?;
    Ok((
        json_name(v, "CircularPattern"),
        PartFeatureDefinition::CircularPattern(Box::new(def)),
    ))
}

fn build_circular_recipe(
    doc: &PartDocument,
    source: FeatureId,
    v: &Value,
) -> Result<CircularPatternRecipe, DomainError> {
    let count = json_u64(v, "count").unwrap_or(4) as u32;
    let rad = json_angle_rad(doc, v, "angleDeg", 360.0)?;
    let angle = DatumAngle::constant(rad).map_err(|e| wire_err("circular angle", e))?;
    Ok(CircularPatternRecipe::v1(
        vec![source],
        count,
        angle,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        false,
        CircularPatternSpacing::Sweep,
        BTreeSet::new(),
    ))
}

fn hydrate_edit(def: &PartFeatureDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::CircularPattern(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let angle = r
        .angle
        .resolve(params)
        .unwrap_or(std::f64::consts::TAU)
        .to_degrees();
    let space = spacing_label(r.spacing);
    panel_map([
        ("sources", sel_val(source_tags(&r.sources))),
        ("axis", sel_val(vec![axis_tag(r)])),
        ("count", PanelValue::Expression(r.count.to_string())),
        ("angle", expr_val(angle, "deg")),
        ("spacing", PanelValue::Choice(space.into())),
        ("mid_plane", PanelValue::Toggle(r.mid_plane)),
    ])
}

fn source_tags(sources: &[FeatureId]) -> Vec<String> {
    sources
        .iter()
        .map(|id| format!("feature:{}", id.0))
        .collect()
}

fn axis_tag(r: &CircularPatternRecipe) -> String {
    r.axis_ref
        .as_ref()
        .map_or_else(|| format!("dir:{:?}", r.direction), |a| format!("{a:?}"))
}

fn spacing_label(spacing: CircularPatternSpacing) -> &'static str {
    match spacing {
        CircularPatternSpacing::Sweep => "Sweep",
        CircularPatternSpacing::Between => "Between",
        CircularPatternSpacing::Fitted => "Fitted",
    }
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::CircularPattern(d) = def else {
        return Vec::new();
    };
    let r = d.recipe();
    let deg = r.angle.resolve(params).unwrap_or(0.0).to_degrees();
    vec![
        scalar(0, "Angle", "deg", deg),
        scalar_int(1, "Count", r.count as f64),
    ]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::CircularPattern(d) = def else {
        return Err(wire_err("edit circPattern", "CircularPattern definition"));
    };
    let mut recipe = d.recipe().clone();
    apply_circular_scalars(&mut recipe, req)?;
    let updated =
        CircularPatternDefinition::new(recipe).map_err(|e| wire_err("edit circPattern", e))?;
    Ok(PartFeatureDefinition::CircularPattern(Box::new(updated)))
}

fn apply_circular_scalars(
    recipe: &mut CircularPatternRecipe,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let (angle_deg, count) = (scalar_f64_at(req, 0), scalar_f64_at(req, 1));
    if angle_deg.is_none() && count.is_none() {
        return Err(wire_err(
            "edit circPattern",
            "scalar 0 (angle) or 1 (count)",
        ));
    }
    if let Some(deg) = angle_deg {
        recipe.angle =
            DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit circPattern", e))?;
    }
    if let Some(cnt) = count {
        recipe.count = cnt.round().max(1.0) as u32;
    }
    Ok(())
}
