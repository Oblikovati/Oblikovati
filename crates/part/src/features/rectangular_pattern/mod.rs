// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Pattern.Rectangular` (alias `"RPAT"`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        rectangular_pattern::{RectangularPatternDefinition, RectangularPatternRecipe},
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            json_length_cm, json_name, json_u64, resolve_source_feature_id, scalar, scalar_f64_at,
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

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Rectangular Pattern feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Rectangular Pattern feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Rectangular Pattern feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sources",
        label: "Features / Solid",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::PositiveQuantity {
        id: "spacing1",
        label: "Direction 1 Spacing",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::PositiveQuantity {
        id: "count1",
        label: "Direction 1 Count",
        dimension: Dimension::Unitless,
        default_expr: "2",
    },
    FieldBlueprint::Quantity {
        id: "spacing2",
        label: "Direction 2 Spacing",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::PositiveQuantity {
        id: "count2",
        label: "Direction 2 Count",
        dimension: Dimension::Unitless,
        default_expr: "1",
    },
    FieldBlueprint::Choice {
        id: "spacing_mode",
        label: "Spacing",
        options: &["Spacing", "Distance", "MidPlane"],
        default_selected: "Spacing",
        radio: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "rectangular_pattern",
    title: "Rectangular Pattern",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Pattern.Rectangular",
        label: "Rectangular Pattern",
        tab: "3D Model",
        category: "Pattern",
        alias: "RPAT",
        primary_word: "RECTPATTERN",
        aliases: &["RECTANGULARPATTERN"],
        syntax: "RECTPATTERN (feature) <count1> <spacing1> [Spacing|Distance|MidPlane]",
        prompt: "Select feature or solid and enter pattern spacing",
        options: &["Spacing", "Distance", "MidPlane"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("spacing1"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let source = FeatureId(resolve_source_feature_id(doc, v)?);
    let count = json_u64(v, "count").unwrap_or(2) as u32;
    let step = json_length_cm(doc, v, "spacing", 1.5)?;
    let def = PartFeatureDefinition::rectangular_pattern_solid(source, count, [step, 0.0, 0.0])?;
    Ok((json_name(v, "RectangularPattern"), def))
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::RectangularPattern(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let sources = r
        .sources
        .iter()
        .map(|id| format!("feature:{}", id.0))
        .collect();
    panel_map([
        ("sources", sel_val(sources)),
        ("count1", PanelValue::Expression(r.counts[0].to_string())),
        ("spacing1", expr_val(crate::vec3::norm(r.steps[0]), "cm")),
        ("count2", PanelValue::Expression(r.counts[1].to_string())),
        ("spacing2", expr_val(crate::vec3::norm(r.steps[1]), "cm")),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::RectangularPattern(d) = def else {
        return Vec::new();
    };
    let r = d.recipe();
    vec![
        scalar(0, "Spacing", "cm", crate::vec3::norm(r.steps[0])),
        scalar_int(1, "Count", r.counts[0] as f64),
        scalar(2, "Spacing 2", "cm", crate::vec3::norm(r.steps[1])),
        scalar_int(3, "Count 2", r.counts[1] as f64),
    ]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::RectangularPattern(d) = def else {
        return Err(wire_err("edit rectPattern", "RectangularPattern"));
    };
    let mut recipe = d.recipe().clone();
    apply_rect_scalars(&mut recipe, req)?;
    let updated = RectangularPatternDefinition::from_parts(recipe)
        .map_err(|e| wire_err("edit rectPattern", e))?;
    Ok(PartFeatureDefinition::RectangularPattern(Box::new(updated)))
}

fn apply_rect_scalars(
    recipe: &mut RectangularPatternRecipe,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let s = [0, 1, 2, 3].map(|i| scalar_f64_at(req, i));
    if s.iter().all(Option::is_none) {
        return Err(wire_err(
            format!("edit rectPattern scalars {:?}", req.scalars),
            "at least one finite scalar at index 0, 1, 2, or 3",
        ));
    }
    let fallbacks = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    for axis in 0..2 {
        apply_rect_axis(recipe, axis, s[axis * 2], s[axis * 2 + 1], fallbacks[axis])?;
    }
    Ok(())
}

fn apply_rect_axis(
    recipe: &mut RectangularPatternRecipe,
    axis: usize,
    spacing: Option<f64>,
    count: Option<f64>,
    fallback: [f64; 3],
) -> Result<(), DomainError> {
    if let Some(v) = count {
        recipe.counts[axis] = v.round().max(1.0) as u32;
    }
    let Some(v) = spacing else {
        return Ok(());
    };
    if recipe.counts[axis] > 1 && (!v.is_finite() || v <= 0.0) {
        return Err(wire_err(
            format!("edit rectPattern spacing{}={v}", axis + 1),
            "finite positive spacing when count > 1",
        ));
    }
    recipe.steps[axis] = scale_along_direction(recipe.steps[axis], v, fallback);
    Ok(())
}

fn scale_along_direction(current: [f64; 3], magnitude: f64, fallback: [f64; 3]) -> [f64; 3] {
    let len = crate::vec3::norm(current);
    let dir = if len > crate::tolerances::DIRECTION_TOL {
        [current[0] / len, current[1] / len, current[2] / len]
    } else {
        fallback
    };
    [dir[0] * magnitude, dir[1] * magnitude, dir[2] * magnitude]
}
