// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Loft panel, and the `features.add` request that they make.
use super::{open_sections, wire_add::profile_index};
use crate::document::PartDocument;
use crate::feature::sketch_loft::SketchLoftOutput;
use crate::feature::sketch_loft::SketchLoftRecipe;
use crate::feature::sketch_loft::{SketchLoftProfile, SketchLoftSection, SketchLoftSections};
use crate::features::panel_values::choice_value;
use crate::features::spec::{InitialPanelValues, expr_val, panel_map, sel_val};
use crate::features::{
    field::toggle,
    panel_input::{PanelInput, PanelRequest, SketchPick},
    spec::FieldBlueprint,
    surfacing_slices::skin,
};
use oblikovati_api::wire::featureargs;
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_sketch::{DocumentSketchId, SketchEntityId};
use serde_json::{Value, json};

/// The curves that guide the loft between its sections. The words are not the names of the
/// selection fields, because two controls with one name are not clear for a screen reader.
const PATH: &str = "path";
pub(crate) const RAILS: &str = "With Rails";
const CENTER_LINE: &str = "With Center Line";
/// A center line with one more section on it.
const PLACED: &str = "With Placed Sections";

pub(super) const CURVES: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sections",
        label: "Sections",
        kind: SelectorKind::Section,
        min_count: 2,
        max_count: None,
    },
    FieldBlueprint::Choice {
        id: PATH,
        label: "Path Mode",
        options: &[RAILS, CENTER_LINE, PLACED],
        default_selected: RAILS,
        radio: true,
    },
    FieldBlueprint::Selector {
        id: "rails",
        label: "Rails",
        kind: SelectorKind::SketchEntity,
        min_count: 0,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "centerline",
        label: "Center Line",
        kind: SelectorKind::SketchEntity,
        min_count: 0,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "output",
        label: "Output",
        options: &["Solid", "Surface"],
        default_selected: "Solid",
        radio: true,
    },
    toggle("closed", "Closed Loop", false),
];

pub(super) const CONDITIONS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "start",
        label: "First Section (Surface)",
        options: &["Free", "Angle"],
        default_selected: "Free",
        radio: true,
    },
    FieldBlueprint::Quantity {
        id: "takeoff_angle",
        label: "Takeoff Angle",
        dimension: Dimension::Angle,
        default_expr: "90 deg",
    },
    FieldBlueprint::PositiveQuantity {
        id: "takeoff_weight",
        label: "Takeoff Weight",
        dimension: Dimension::Unitless,
        default_expr: "1.0",
    },
    FieldBlueprint::PositiveQuantity {
        id: "placed_position",
        label: "Section Position (0 to 1)",
        dimension: Dimension::Unitless,
        default_expr: "0.5",
    },
    FieldBlueprint::PositiveQuantity {
        id: "placed_scale",
        label: "Section Area Factor",
        dimension: Dimension::Unitless,
        default_expr: "1.0",
    },
];

/// True when a field has an effect for the path mode and the condition of the first section.
pub(crate) fn is_shown(field: &str, path: &str, start: &str) -> bool {
    match field {
        "rails" => path == RAILS,
        "centerline" => path != RAILS,
        "placed_position" | "placed_scale" => path == PLACED,
        "takeoff_angle" | "takeoff_weight" => start == "Angle",
        _ => true,
    }
}

fn fill_loft_guides(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    if input.choice(PATH)? != RAILS {
        let (sk, path) = input.sweep_path("centerline")?;
        args["centerline"] = json!({ "pathSketchIndex": sk.index, "pathIndex": path });
    } else if !input.picks("rails")?.is_empty() {
        let rails: Vec<Value> = input
            .sweep_paths("rails")?
            .into_iter()
            .map(|(sk, path)| json!({ "pathSketchIndex": sk.index, "pathIndex": path }))
            .collect();
        args["rails"] = json!(rails);
    }
    Ok(())
}

fn fill_loft_modifiers(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    if input.choice("start")? == "Angle" {
        args["first"] = json!({
            "condition": "angle",
            "angle": input.expression("takeoff_angle")?,
            "impact": input.number("takeoff_weight")?,
        });
    }
    if input.choice(PATH)? == PLACED {
        let pos = input.number("placed_position")?;
        let scale = input.number("placed_scale")?;
        args["areaGraph"] = json!([{ "t": pos, "scale": scale }]);
    }
    Ok(())
}

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    if open_sections::are_open(input)? {
        return open_sections::request(input);
    }
    input.not_applicable(skin::FIELDS);
    profile_request(input)
}

fn profile_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = json!({
        "sections": sections(input)?,
        "operation": input.choice_as("output", &[("Solid", "new"), ("Surface", "surface")])?,
    });
    if input.toggle("closed")? {
        args["closed"] = json!(true);
    }
    fill_loft_guides(input, &mut args)?;
    fill_loft_modifiers(input, &mut args)?;
    input.not_applicable(&[
        "rails",
        "centerline",
        "takeoff_angle",
        "takeoff_weight",
        "placed_position",
        "placed_scale",
    ]);
    Ok(PanelRequest::feature(featureargs::KIND_LOFT, args))
}

fn sections(input: &mut PanelInput<'_>) -> Result<Vec<Value>, DomainError> {
    let picks = input.sketch_picks("sections")?;
    let section = |pick: &SketchPick| match &pick.item {
        None => Ok(section_args(input, pick, 0)),
        Some((kind, profile)) if kind == "profile" => Ok(section_args(input, pick, *profile)),
        Some(_) => Err(input.refuse("sections", "profiles, not other sketch items")),
    };
    picks.iter().map(section).collect()
}

/// The index of a pick counts the 3D sketches after the 2D sketches.
fn section_args(input: &PanelInput<'_>, pick: &SketchPick, profile: u64) -> Value {
    let sketches = input.doc.sketches();
    let id = pick.sketch.id;
    let spatial = sketches
        .spatial_sketches()
        .iter()
        .position(|it| it.id() == id);
    match spatial {
        Some(index) => {
            json!({ "sketchIndex": 0, "sketch3dIndex": index, "profileIndex": profile })
        }
        None => json!({ "sketchIndex": pick.sketch.index, "profileIndex": profile }),
    }
}

fn extend_loft_modifiers(values: &mut InitialPanelValues, recipe: &SketchLoftRecipe) {
    if let Some(takeoff) = &recipe.takeoff {
        values.extend(panel_map([
            ("start", choice_value("Angle")),
            ("takeoff_angle", expr_val(takeoff.angle_degrees, "deg")),
            ("takeoff_weight", expr_val(takeoff.weight, "")),
        ]));
    }
    if let Some(placed) = &recipe.placed {
        values.extend(panel_map([
            ("placed_position", expr_val(placed.position, "")),
            ("placed_scale", expr_val(placed.area_scale, "")),
        ]));
    }
}

/// The values that show the inputs of an existing loft.
pub(super) fn shown_values(recipe: &SketchLoftRecipe, doc: &PartDocument) -> InitialPanelValues {
    let (rails, line) = loft_guide_tags(recipe);
    let output = match recipe.output {
        SketchLoftOutput::Solid => "Solid",
        SketchLoftOutput::Surface => "Surface",
    };
    let mut values = panel_map([
        ("sections", sel_val(section_tags(&recipe.sections, doc))),
        ("rails", sel_val(rails)),
        ("centerline", sel_val(line)),
        ("output", choice_value(output)),
        ("closed", PanelValue::Toggle(recipe.closed)),
        (PATH, choice_value(path_mode(recipe))),
    ]);
    extend_loft_modifiers(&mut values, recipe);
    values
}

fn path_mode(recipe: &SketchLoftRecipe) -> &'static str {
    match (&recipe.center_line, &recipe.placed) {
        (None, _) => RAILS,
        (Some(_), None) => CENTER_LINE,
        (Some(_), Some(_)) => PLACED,
    }
}

fn loft_guide_tags(recipe: &SketchLoftRecipe) -> (Vec<String>, Vec<String>) {
    let rails = recipe
        .rails
        .iter()
        .map(|r| format!("sketch:{}/entity/{}", r.sketch.0, r.curve.0))
        .collect();
    let line = recipe
        .center_line
        .iter()
        .map(|l| format!("sketch:{}/entity/{}", l.sketch.0, l.line.0))
        .collect();
    (rails, line)
}

fn section_tags(sections: &SketchLoftSections, doc: &PartDocument) -> Vec<String> {
    let curves: Vec<(DocumentSketchId, Vec<SketchEntityId>)> = match sections {
        SketchLoftSections::Circles(circles) => {
            let section = |circle: &SketchLoftSection| (circle.sketch, vec![circle.circle]);
            circles.iter().map(section).collect()
        }
        SketchLoftSections::Profiles(profiles) => {
            let curves = |section: &SketchLoftProfile| {
                let curves = section.boundary.iter().map(|member| member.curve);
                (section.sketch, curves.collect())
            };
            profiles.iter().map(curves).collect()
        }
    };
    let tag = |(sketch, curves): (DocumentSketchId, Vec<SketchEntityId>)| {
        let index = profile_index(doc, sketch, &curves)?;
        Some(format!("sketch:{}/profile/{index}", sketch.0))
    };
    curves.into_iter().filter_map(tag).collect()
}
