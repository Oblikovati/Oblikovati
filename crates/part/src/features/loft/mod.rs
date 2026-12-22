// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Loft` (alias `"LOFT"`, wire `KIND_LOFT`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_loft::{
            LoftTakeoffCondition, SketchLoftDefinition, SketchLoftOutput, SketchLoftPlacedSection,
            SketchLoftRecipe, SketchLoftSection,
        },
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map, sel_val,
        },
        wire_helpers::{
            json_bool, json_name, json_u64, parse_leading_f64, scalar, scalar_int, wire_err,
        },
    },
    sketch::SketchEntityId,
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Loft feature (KIND_LOFT)"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Loft feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Loft feature"),
];

const SECTION_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sections",
        label: "Sections",
        kind: SelectorKind::Profile,
        min_count: 2,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "centerline",
        label: "Centerline",
        kind: SelectorKind::SketchEntity,
        min_count: 0,
        max_count: Some(1),
    },
];

const CONDITION_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::PositiveQuantity {
        id: "takeoff_weight",
        label: "Takeoff Weight",
        dimension: Dimension::Unitless,
        default_expr: "1.0",
    },
    FieldBlueprint::PositiveQuantity {
        id: "placed_position",
        label: "Placed Section Position",
        dimension: Dimension::Unitless,
        default_expr: "0.5",
    },
    FieldBlueprint::Choice {
        id: "output",
        label: "Output",
        options: &["Solid", "Surface"],
        default_selected: "Solid",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "curves",
        title: "Curves",
        collapsed: false,
        fields: SECTION_FIELDS,
    },
    SectionBlueprint {
        id: "conditions",
        title: "Conditions",
        collapsed: false,
        fields: CONDITION_FIELDS,
    },
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Create.Loft",
        label: "Loft",
        tab: "3D Model",
        category: "Create",
        alias: "LOFT",
        primary_word: "LOFT",
        aliases: &[],
        syntax: "LOFT (section1) (section2) [Solid|Surface]",
        prompt: "Select two or more loft sections",
        options: &["Solid", "Surface"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("takeoff_weight"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(v: &Value) -> Result<(String, PartFeatureDefinition), DomainError> {
    let sections = [
        parse_section(v, "sketch1", "circle1")?,
        parse_section(v, "sketch2", "circle2")?,
    ];
    let output = loft_output(json_bool(v, "surface").unwrap_or(false));
    let recipe = SketchLoftRecipe {
        sections,
        output,
        center_line: None,
        placed: None,
        takeoff: None,
    };
    let def = SketchLoftDefinition::from_recipe(recipe).map_err(|e| wire_err("loft", e))?;
    Ok((
        json_name(v, "Loft"),
        PartFeatureDefinition::SketchLoft(Box::new(def)),
    ))
}

fn loft_output(surface: bool) -> SketchLoftOutput {
    if surface {
        SketchLoftOutput::Surface
    } else {
        SketchLoftOutput::Solid
    }
}

fn parse_section(v: &Value, sk_key: &str, cir_key: &str) -> Result<SketchLoftSection, DomainError> {
    let sketch = DocumentSketchId(json_u64(v, sk_key).ok_or_else(|| wire_err("loft", sk_key))?);
    let circle = SketchEntityId(json_u64(v, cir_key).ok_or_else(|| wire_err("loft", cir_key))?);
    Ok(SketchLoftSection { sketch, circle })
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::SketchLoft(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let picks = loft_section_tags(r);
    let output = if r.output == SketchLoftOutput::Surface {
        "Surface"
    } else {
        "Solid"
    };
    let placed = format!("{:.4}", r.placed.map_or(0.5, |p| p.position));
    let takeoff = format!("{:.4}", r.takeoff.map_or(1.0, |t| t.weight));
    panel_map([
        ("sections", sel_val(picks)),
        ("output", PanelValue::Choice(output.into())),
        ("placed_position", PanelValue::Expression(placed)),
        ("takeoff_weight", PanelValue::Expression(takeoff)),
    ])
}

fn loft_section_tags(r: &SketchLoftRecipe) -> Vec<String> {
    r.sections
        .iter()
        .map(|s| format!("sketch:{}:circle:{}", s.sketch.0, s.circle.0))
        .collect()
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::SketchLoft(d) = def else {
        return Vec::new();
    };
    let r = d.recipe();
    if let Some(takeoff) = r.takeoff {
        return vec![scalar(0, "Takeoff Weight", "", takeoff.weight)];
    }
    if let Some(placed) = r.placed {
        return vec![
            scalar(0, "Placed Scale", "", placed.area_scale),
            scalar(1, "Placed Position", "", placed.position),
        ];
    }
    vec![scalar_int(
        0,
        "Section 1 Sketch",
        r.sections[0].sketch.0 as f64,
    )]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::SketchLoft(d) = def else {
        return Err(wire_err("edit loft", "SketchLoft definition"));
    };
    let mut recipe = d.recipe().clone();
    let args = req.args.0.as_ref();
    let has_panel = args.is_some_and(|v| json_bool(v, "panelEdit").unwrap_or(false));
    let mutated = apply_loft_args(&mut recipe, args)?
        | apply_loft_scalars(&mut recipe, req, args, has_panel)?;
    if !mutated && !has_panel {
        let got = format!("edit loft scalars={:?} args={args:?}", req.scalars);
        return Err(wire_err(got, "loft args or compatible scalar edit"));
    }
    let updated = SketchLoftDefinition::from_recipe(recipe).map_err(loft_err)?;
    Ok(PartFeatureDefinition::SketchLoft(Box::new(updated)))
}

fn apply_loft_args(
    recipe: &mut SketchLoftRecipe,
    args: Option<&Value>,
) -> Result<bool, DomainError> {
    let Some(v) = args.filter(|v| !v.is_null()) else {
        return Ok(false);
    };
    let mut changed = apply_loft_surface_arg(recipe, v);
    if json_bool(v, "swapSections").unwrap_or(false) {
        recipe.sections.swap(0, 1);
        changed = true;
    }
    if v.get("sketch2").is_some() && v.get("circle2").is_some() {
        recipe.sections[1] = parse_section(v, "sketch2", "circle2")?;
        changed = true;
    }
    Ok(changed)
}

fn apply_loft_surface_arg(recipe: &mut SketchLoftRecipe, v: &Value) -> bool {
    let surface =
        json_bool(v, "surface").or_else(|| match v.get("output").and_then(Value::as_str) {
            Some("Surface") => Some(true),
            Some("Solid") => Some(false),
            _ => None,
        });
    let Some(surface) = surface else {
        return false;
    };
    recipe.output = loft_output(surface);
    if !surface {
        recipe.takeoff = None;
    }
    true
}

fn apply_loft_scalars(
    recipe: &mut SketchLoftRecipe,
    req: &EditFeatureArgs,
    args: Option<&Value>,
    has_panel: bool,
) -> Result<bool, DomainError> {
    let s0 = strict_loft_scalar(req, 0, "scalar 0")?;
    let s1 = strict_loft_scalar(req, 1, "scalar 1")?;
    let takeoff_dirty = args.is_some_and(|v| json_bool(v, "takeoffDirty").unwrap_or(false));
    let placed_dirty = args.is_some_and(|v| json_bool(v, "placedDirty").unwrap_or(false));
    if recipe.center_line.is_some() {
        return apply_centerline_scalars(recipe, s0, s1, takeoff_dirty, placed_dirty, has_panel);
    }
    if placed_dirty {
        return Err(wire_err(
            "edit loft placed_position without center line",
            "centerline loft",
        ));
    }
    apply_non_centerline_takeoff(recipe, s0, takeoff_dirty, has_panel)
}

fn apply_non_centerline_takeoff(
    recipe: &mut SketchLoftRecipe,
    weight: Option<f64>,
    takeoff_dirty: bool,
    has_panel: bool,
) -> Result<bool, DomainError> {
    if takeoff_dirty && recipe.output != SketchLoftOutput::Surface {
        return Err(wire_err(
            "edit loft takeoff_weight on Solid loft",
            "Surface output required for takeoff weight",
        ));
    }
    let Some(weight) = weight else {
        return Ok(false);
    };
    let skip_panel =
        !takeoff_dirty && (recipe.output != SketchLoftOutput::Surface || recipe.takeoff.is_none());
    if has_panel && skip_panel {
        return Ok(false);
    }
    apply_surface_takeoff(recipe, weight)
}

fn apply_centerline_scalars(
    recipe: &mut SketchLoftRecipe,
    s0: Option<f64>,
    s1: Option<f64>,
    takeoff_dirty: bool,
    placed_dirty: bool,
    has_panel: bool,
) -> Result<bool, DomainError> {
    if takeoff_dirty {
        return Err(wire_err(
            "edit loft takeoff_weight on centerline loft",
            "surface loft without center line",
        ));
    }
    if has_panel && recipe.placed.is_none() && !placed_dirty {
        return Ok(false);
    }
    let Some((pos, scale)) = centerline_placed_pair(recipe.placed, s0, s1, has_panel) else {
        return Ok(false);
    };
    recipe.placed = Some(SketchLoftPlacedSection::new(pos, scale).map_err(loft_err)?);
    Ok(true)
}

fn centerline_placed_pair(
    cur: Option<SketchLoftPlacedSection>,
    s0: Option<f64>,
    s1: Option<f64>,
    has_panel: bool,
) -> Option<(f64, f64)> {
    if has_panel {
        return s1.map(|p| (p, cur.map_or(1.0, |c| c.area_scale)));
    }
    s0.map(|s| (s1.unwrap_or_else(|| cur.map_or(0.5, |c| c.position)), s))
}

fn strict_loft_scalar(
    req: &EditFeatureArgs,
    idx: i64,
    label: &str,
) -> Result<Option<f64>, DomainError> {
    let Some(entry) = req
        .scalars
        .as_deref()
        .and_then(|s| s.iter().find(|e| e.index == idx))
    else {
        return Ok(None);
    };
    let val = parse_leading_f64(&entry.value).ok_or_else(|| {
        wire_err(
            format!("edit loft {label} {:?}", entry.value),
            "finite numeric scalar",
        )
    })?;
    Ok(Some(val))
}

fn apply_surface_takeoff(recipe: &mut SketchLoftRecipe, weight: f64) -> Result<bool, DomainError> {
    if recipe.output != SketchLoftOutput::Surface {
        return Err(wire_err(
            "edit loft",
            "surface output or center line required",
        ));
    }
    let deg = recipe.takeoff.map_or(90.0, |t| t.angle_degrees);
    recipe.takeoff = Some(LoftTakeoffCondition::new(deg, weight).map_err(loft_err)?);
    Ok(true)
}

fn loft_err(err: impl std::fmt::Display) -> DomainError {
    wire_err("edit loft", err)
}
