// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Bend Part.
use crate::{
    feature::bend_part::{BendDirection, BendMethod, BendPartDefinition, BendPartRecipe, BendSide},
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::{
            datum_angle, flag_arg, index_arg, named_arg, optional_index_arg, positive_length,
            require_unused, sole_solid_key,
        },
        spec::prelude::*,
        wire_helpers::sketch_at_index,
    },
    sketch::SketchEntityId,
};
use oblikovati_sketch::DocumentSketchId;

const SUBJECT: &str = "bend part";

pub(crate) const ARGS: ArgTable = ArgTable {
    integer: &["sketchIndex", "lineIndex"],
    text: &["radius", "angle", "arcLength"],
    boolean: &["flip"],
    choice: &[(
        "bendType",
        &["radiusAndAngle", "radiusAndArcLength", "arcLengthAndAngle"],
    )],
    ..NO_ARGS
};

const METHODS: &[(&str, BendMethod)] = &[
    ("radiusAndAngle", BendMethod::RadiusAndAngle),
    ("radiusAndArcLength", BendMethod::RadiusAndArcLength),
    ("arcLengthAndAngle", BendMethod::ArcLengthAndAngle),
];

/// Bend the only solid body of the part about one line of a sketch.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let recipe = build_bend_recipe(doc, eval, v)?;
    let bend = BendPartDefinition::from_recipe(recipe).map_err(|c| wire_err(SUBJECT, c))?;
    Ok((
        json_name(v, "BendPart"),
        PartFeatureDefinition::BendPart(Box::new(bend)),
    ))
}

fn build_bend_recipe(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<BendPartRecipe, DomainError> {
    let sketch = sketch_at_index(doc, index_arg(v, "sketchIndex")?)?;
    let method = named_arg(v, "bendType", METHODS, SUBJECT)?;
    let sizes = sizes(doc, v, method)?;
    let body = sole_solid_key(doc, eval, SUBJECT)?;
    let line_entity = bend_line(doc, sketch, v)?;
    let mut recipe = assemble_bend_recipe((body, sketch, line_entity), method, sizes);
    recipe.direction = bend_direction(v)?;
    Ok(recipe)
}

fn assemble_bend_recipe(
    (body, sketch, line_entity): (Vec<u8>, DocumentSketchId, SketchEntityId),
    method: BendMethod,
    [radius_cm, angle_rad, arc_length_cm]: [f64; 3],
) -> BendPartRecipe {
    BendPartRecipe {
        version: 1,
        body,
        sketch,
        line_entity,
        method,
        radius_cm,
        angle_rad,
        arc_length_cm,
        side: BendSide::default(),
        direction: BendDirection::Up,
        bend_minimum: true,
    }
}

fn bend_direction(v: &Value) -> Result<BendDirection, DomainError> {
    Ok(if flag_arg(v, "flip", SUBJECT)? {
        BendDirection::Down
    } else {
        BendDirection::Up
    })
}

fn bend_line(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    v: &Value,
) -> Result<SketchEntityId, DomainError> {
    let index = optional_index_arg(v, "lineIndex")?.unwrap_or(0);
    let placed = doc.sketches().get(sketch);
    let placed = placed.map_err(|cause| wire_err(SUBJECT, cause))?;
    let lines = placed.geometry().lines();
    let line = usize::try_from(index)
        .ok()
        .and_then(|index| lines.get(index));
    line.map(|line| line.id).ok_or_else(|| {
        let expected = format!(
            "the index of one of the {} lines of the sketch",
            lines.len()
        );
        wire_err(format!("{SUBJECT} lineIndex {index}"), expected)
    })
}

/// The radius, the angle, and the arc length. The size that the method calculates is zero, and a
/// value for it is refused, because it would have no effect.
fn sizes(doc: &PartDocument, v: &Value, method: BendMethod) -> Result<[f64; 3], DomainError> {
    let len = |k| bend_length(doc, v, k);
    match method {
        BendMethod::RadiusAndAngle => {
            require_unused(v, &["arcLength"], SUBJECT)?;
            Ok([len("radius")?, angle(doc, v)?, 0.0])
        }
        BendMethod::RadiusAndArcLength => {
            require_unused(v, &["angle"], SUBJECT)?;
            Ok([len("radius")?, 0.0, len("arcLength")?])
        }
        BendMethod::ArcLengthAndAngle => {
            require_unused(v, &["radius"], SUBJECT)?;
            Ok([0.0, angle(doc, v)?, len("arcLength")?])
        }
    }
}

fn bend_length(doc: &PartDocument, v: &Value, key: &str) -> Result<f64, DomainError> {
    positive_length(doc, v, key, SUBJECT)?
        .resolve(doc.parameters())
        .map_err(|c| wire_err(format!("{SUBJECT} {key}"), c))
}

fn angle(doc: &PartDocument, v: &Value) -> Result<f64, DomainError> {
    let subject = format!("{SUBJECT} angle");
    let angle = datum_angle(doc, v, "angle")?;
    let angle = angle.ok_or_else(|| wire_err(&subject, "an angle of more than zero"))?;
    let radians = angle.resolve(doc.parameters());
    radians.map_err(|cause| wire_err(subject, cause))
}
