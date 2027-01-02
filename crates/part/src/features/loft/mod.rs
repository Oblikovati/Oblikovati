// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Loft` (alias `"LOFT"`, wire `KIND_LOFT`).

mod open_sections;
mod panel;
mod wire_add;
pub(crate) use open_sections::permits;
pub(crate) use panel::{RAILS, is_shown, panel_request};
pub(crate) use wire_add::wire_add;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_loft::{
            LoftTakeoffCondition, SketchLoftDefinition, SketchLoftOutput, SketchLoftPlacedSection,
            SketchLoftRecipe, SketchLoftSection, SketchLoftSections,
        },
    },
    features::{
        spec::{InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint},
        surfacing_slices::{network_edit, network_scalars, skin},
        wire_helpers::{json_bool, json_u64, parse_leading_f64, scalar, scalar_int, wire_err},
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
use oblikovati_command_core::WireEndpoint;
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Loft feature (KIND_LOFT)"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Loft feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Loft feature"),
];

pub(crate) const COMMAND: &str = "Create.Loft";

const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "curves",
        title: "Curves",
        collapsed: false,
        fields: panel::CURVES,
    },
    SectionBlueprint {
        id: "conditions",
        title: "Conditions",
        collapsed: false,
        fields: panel::CONDITIONS,
    },
    skin::SECTION,
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: COMMAND,
        label: "Loft",
        tab: "3D Model",
        category: "Create",
        alias: "LOFT",
        primary_word: "LOFT",
        aliases: &["SKIN", "SURFSKIN"],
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
    panel_request,
    selects_result: false,
};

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

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::SketchLoft(d) = def else {
        return open_sections::shown_values(def);
    };
    panel::shown_values(d.recipe(), doc)
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::SketchLoft(d) = def else {
        return network_scalars(def, params);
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
        r.sections.sketches()[0].0 as f64,
    )]
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::SketchLoft(d) = def else {
        return network_edit(doc, eval, def, req);
    };
    let mut recipe = d.recipe().clone();
    let args = req.args.0.as_ref();
    let mutated = apply_loft_args(&mut recipe, args)? | apply_loft_scalars(&mut recipe, req)?;
    if !mutated {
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
        recipe.sections.reverse();
        changed = true;
    }
    if v.get("sketch2").is_some() && v.get("circle2").is_some() {
        replace_last_circle(recipe, parse_section(v, "sketch2", "circle2")?)?;
        changed = true;
    }
    Ok(changed)
}

fn replace_last_circle(
    recipe: &mut SketchLoftRecipe,
    circle: SketchLoftSection,
) -> Result<(), DomainError> {
    let SketchLoftSections::Circles([_, last]) = &mut recipe.sections else {
        let subject = format!("edit loft circle2 {}", circle.circle.0);
        return Err(wire_err(subject, "a loft through two circles"));
    };
    *last = circle;
    Ok(())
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

fn apply_centerless_loft_scalars(
    recipe: &mut SketchLoftRecipe,
    first: Option<f64>,
    position: Option<f64>,
) -> Result<bool, DomainError> {
    if let Some(position) = position {
        let subject = format!("edit loft position {position} without center line");
        return Err(wire_err(subject, "a loft with a center line"));
    }
    match first {
        Some(weight) => apply_surface_takeoff(recipe, weight),
        None => Ok(false),
    }
}

/// The first number is the area factor on a center line, or the takeoff weight of a surface.
fn apply_loft_scalars(
    recipe: &mut SketchLoftRecipe,
    req: &EditFeatureArgs,
) -> Result<bool, DomainError> {
    let first = strict_loft_scalar(req, 0, "scalar 0")?;
    let position = strict_loft_scalar(req, 1, "scalar 1")?;
    if recipe.center_line.is_none() {
        return apply_centerless_loft_scalars(recipe, first, position);
    }
    let Some(scale) = first else {
        return Ok(false);
    };
    let pos = position.unwrap_or_else(|| recipe.placed.map_or(0.5, |p| p.position));
    recipe.placed = Some(SketchLoftPlacedSection::new(pos, scale).map_err(loft_err)?);
    Ok(true)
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
