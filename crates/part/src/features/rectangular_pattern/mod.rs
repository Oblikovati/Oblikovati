// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Pattern.Rectangular` (alias `"RPAT"`).

mod options;
mod panel;

use crate::features::panel_values::{feature_values, origin_axis_tag, step_values};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        rectangular_pattern::{
            PatternTargetMode, RectangularPatternDefinition, RectangularPatternRecipe,
        },
        thicken_offset::ThickenBoolean,
    },
    features::{
        feature_args::vector_arg,
        pattern_args::{
            host_options, occurrence_count, pattern_args, require_supported_placement,
            suppressed_elements,
        },
        pattern_fields::{advanced, extents},
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map,
        },
        wire_helpers::{json_name, scalar, scalar_f64_at, scalar_int, wire_err},
    },
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
        featureargs::{self, PatternRectangular},
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
pub(crate) use panel::panel_request;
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
    FieldBlueprint::Selector {
        id: "direction1",
        label: "Direction 1 (default: X axis)",
        kind: SelectorKind::Axis,
        min_count: 0,
        max_count: Some(1),
    },
    panel::REVERSE_1,
    FieldBlueprint::Quantity {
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
    options::distribution("distribution1", "Direction 1 Distribution"),
    options::ROWS_1,
    options::members("members1"),
    options::member_distance("member_distance1"),
    FieldBlueprint::Selector {
        id: "direction2",
        label: "Direction 2 (default: Y axis)",
        kind: SelectorKind::Axis,
        min_count: 0,
        max_count: Some(1),
    },
    panel::REVERSE_2,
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
    options::distribution("distribution2", "Direction 2 Distribution"),
    options::ROWS_2,
    options::members("members2"),
    options::member_distance("member_distance2"),
];

const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "input",
        title: "Input Geometry",
        collapsed: false,
        fields: FIELDS,
    },
    extents(options::EXTENTS),
    advanced(options::ADVANCED),
];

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
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
    selects_result: false,
};

pub(crate) fn wire_add(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let kind = featureargs::KIND_PATTERN_RECTANGULAR;
    let (sources, args) = pattern_args::<PatternRectangular>(doc, v, kind)?;
    let mut recipe = rectangular_recipe(sources, args)?;
    recipe.options = host_options(v)?;
    recipe.options.pattern_mode = pattern_mode(doc, &recipe.sources)?;
    let def = RectangularPatternDefinition::from_parts(recipe);
    let def = def.map_err(|cause| wire_err("rectangular pattern", cause))?;
    let def = PartFeatureDefinition::RectangularPattern(Box::new(def));
    Ok((json_name(v, "RectangularPattern"), def))
}

/// Sources that made bodies of their own repeat as bodies; the others repeat their operation.
fn pattern_mode(
    doc: &PartDocument,
    sources: &[FeatureId],
) -> Result<PatternTargetMode, DomainError> {
    for source in sources {
        let feature = doc.features().get(*source);
        let feature = feature.map_err(|cause| wire_err("sourceFeatures", cause))?;
        match feature.definition() {
            PartFeatureDefinition::SketchPrism(prism) if prism.boolean_operation().is_none() => {}
            PartFeatureDefinition::ThickenOffset(plate)
                if plate.recipe().boolean == ThickenBoolean::NewSolid => {}
            _ => return Ok(PatternTargetMode::Features),
        }
    }
    Ok(PatternTargetMode::Solid)
}

fn rectangular_recipe(
    sources: Vec<FeatureId>,
    args: PatternRectangular,
) -> Result<RectangularPatternRecipe, DomainError> {
    let placement = &args.pattern_placement;
    require_supported_placement(placement, &[&args.count_x_expr, &args.count_y_expr])?;
    let (counts, steps) = rectangular_grid(&args)?;
    Ok(RectangularPatternRecipe {
        version: 1,
        sources,
        counts,
        fitted: is_fitted(&placement.spacing_type)?,
        suppressed: suppressed_elements(placement)?,
        steps,
        mid_plane: [args.mid_plane_x, args.mid_plane_y],
        options: Default::default(),
    })
}

fn rectangular_grid(args: &PatternRectangular) -> Result<([u32; 2], [[f64; 3]; 2]), DomainError> {
    let counts = [
        occurrence_count(args.count_x, "countX", 2)?,
        occurrence_count(args.count_y, "countY", 1)?,
    ];
    let steps = [
        grid_step(args.step_x.clone(), "stepX", counts[0])?,
        grid_step(args.step_y.clone(), "stepY", counts[1])?,
    ];
    Ok((counts, steps))
}

fn is_fitted(spacing: &str) -> Result<bool, DomainError> {
    match spacing {
        "" | "spacing" => Ok(false),
        "fitted" => Ok(true),
        other => Err(wire_err(
            format!("spacingType {other:?}"),
            "spacing or fitted",
        )),
    }
}

fn grid_step(step: Option<Vec<f64>>, key: &str, count: u32) -> Result<[f64; 3], DomainError> {
    match vector_arg(step, key)? {
        Some(step) => Ok(step),
        None if count == 1 => Ok([0.0; 3]),
        None => Err(wire_err(key, format!("three components for count {count}"))),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::RectangularPattern(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let [(first, spacing1, reverse1), (second, spacing2, reverse2)] = r.steps.map(shown_step);
    let mut values = panel_map([
        ("sources", feature_values(&r.sources)),
        ("direction1", first),
        ("spacing1", spacing1),
        ("reverse1", reverse1),
        ("count1", PanelValue::Expression(r.counts[0].to_string())),
        ("direction2", second),
        ("spacing2", spacing2),
        ("reverse2", reverse2),
        ("count2", PanelValue::Expression(r.counts[1].to_string())),
    ]);
    values.extend(options::shown_options(r));
    values
}

/// The axis, the distance, and the reverse box of one direction. The distance has no sign, as the
/// user typed it.
fn shown_step(step: [f64; 3]) -> (PanelValue, PanelValue, PanelValue) {
    let is_reversed = origin_axis_tag([0.0; 3], step).is_some_and(|(_, sign)| sign < 0.0);
    let step = if is_reversed {
        step.map(|part| -part)
    } else {
        step
    };
    let (axis, distance) = step_values(step);
    (axis, distance, PanelValue::Toggle(is_reversed))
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
        let msg = format!("edit rectPattern scalars {:?}", req.scalars);
        return Err(wire_err(msg, "at least one finite scalar at index 0..=3"));
    }
    let fallbacks = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    for axis in 0..2 {
        let pair = (s[axis * 2], s[axis * 2 + 1]);
        apply_rect_axis(recipe, axis, pair, fallbacks[axis])?;
    }
    Ok(())
}

fn apply_rect_axis(
    recipe: &mut RectangularPatternRecipe,
    axis: usize,
    (spacing, count): (Option<f64>, Option<f64>),
    fallback: [f64; 3],
) -> Result<(), DomainError> {
    if let Some(v) = count {
        recipe.counts[axis] = v.round().max(1.0) as u32;
    }
    let Some(v) = spacing else {
        return Ok(());
    };
    if recipe.counts[axis] > 1 && (!v.is_finite() || v <= 0.0) {
        let subj = format!("edit rectPattern spacing{}={v}", axis + 1);
        return Err(wire_err(subj, "finite positive spacing when count > 1"));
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
