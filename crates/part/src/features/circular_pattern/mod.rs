// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Pattern.Circular` (alias `"CPAT"`).

mod options;
mod panel;

use crate::features::panel_values::{angle_value, axis_values, choice_value, feature_values};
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
        feature_args::{datum_angle, vector_arg},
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
        featureargs::{self, PatternCircular},
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
pub(crate) use panel::panel_request;
use serde_json::Value;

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
        label: "Distribution",
        options: &["Between", "Sweep", "Fitted"],
        default_selected: "Sweep",
        radio: false,
    },
    FieldBlueprint::Toggle {
        id: "mid_plane",
        label: "Mid-Plane",
        default_checked: false,
    },
    options::ORIENTATION,
    options::BASE_POINT,
    options::ROWS,
    options::MEMBERS,
    options::MEMBER_ANGLE,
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
    panel_request,
    selects_result: false,
};

pub(crate) fn wire_add(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let kind = featureargs::KIND_PATTERN_CIRCULAR;
    let (sources, args) = pattern_args::<PatternCircular>(doc, v, kind)?;
    let full = DatumAngle::constant(std::f64::consts::TAU);
    let full = full.map_err(|cause| wire_err("angle", cause))?;
    let angle = datum_angle(doc, v, "angle")?.unwrap_or(full);
    let mut recipe = circular_recipe(sources, angle, args)?;
    host_options::<options::CircularOptions>(v)?.put_into(&mut recipe);
    let def = CircularPatternDefinition::new(recipe);
    let def = def.map_err(|cause| wire_err("circular pattern", cause))?;
    let def = PartFeatureDefinition::CircularPattern(Box::new(def));
    Ok((json_name(v, "CircularPattern"), def))
}

fn circular_recipe(
    sources: Vec<FeatureId>,
    angle: DatumAngle,
    args: PatternCircular,
) -> Result<CircularPatternRecipe, DomainError> {
    let placement = &args.pattern_placement;
    require_supported_placement(placement, &[&args.count_expr])?;
    Ok(CircularPatternRecipe::v1(
        sources,
        occurrence_count(args.count, "count", 4)?,
        angle,
        vector_arg(args.axis_point, "axisPoint")?.unwrap_or([0.0; 3]),
        vector_arg(args.axis_dir, "axisDir")?.unwrap_or([0.0, 0.0, 1.0]),
        args.mid_plane,
        angular_spacing(&placement.spacing_type)?,
        suppressed_elements(placement)?,
    ))
}

fn angular_spacing(spacing: &str) -> Result<CircularPatternSpacing, DomainError> {
    match spacing {
        "" | "spacing" => Ok(CircularPatternSpacing::Sweep),
        "between" => Ok(CircularPatternSpacing::Between),
        "fitted" => Ok(CircularPatternSpacing::Fitted),
        other => Err(wire_err(
            format!("spacingType {other:?}"),
            "spacing, between, or fitted",
        )),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::CircularPattern(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let mut values = panel_map([
        ("sources", feature_values(&r.sources)),
        ("axis", axis_values(r.origin, r.direction)),
        ("count", PanelValue::Expression(r.count.to_string())),
        ("angle", angle_value(&r.angle, doc)),
        ("spacing", choice_value(spacing_label(r.spacing))),
        ("mid_plane", PanelValue::Toggle(r.mid_plane)),
    ]);
    values.extend(options::shown_options(r));
    values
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
