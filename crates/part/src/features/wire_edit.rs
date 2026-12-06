// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire edit handlers and scalar extractors for all 13 solid, modify, body, and pattern
//! features (`METHOD_FEATURES_EDIT` & `METHOD_FEATURES_GET`).

use crate::{
    document::PartDocument,
    feature::{
        chamfer::ChamferDefinition,
        circular_pattern::CircularPatternDefinition,
        fillet::FilletDefinition,
        hole::HoleDefinition,
        mirror::{MirrorDefinition, MirrorMode, MirrorRecipe, MirrorSolidOperation},
        move_body::{MoveBodyDefinition, MoveBodyOperation},
        part::PartFeatureDefinition,
        rectangular_pattern::{
            PatternTargetMode, RectangularPatternDefinition, RectangularPatternOptions,
            RectangularPatternRecipe,
        },
        shell::{ShellDefinition, ShellDirection},
        sketch_loft::{
            LoftTakeoffCondition, SketchLoftDefinition, SketchLoftOutput, SketchLoftPlacedSection,
        },
        sketch_prism::SketchPrismDefinition,
        sketch_revolve::SketchRevolveDefinition,
        sketch_sweep::SketchSweepDefinition,
        work_geometry::{DatumAngle, DatumLength},
    },
    features::wire_add::wire_err,
};
use oblikovati_api::wire::{EditFeatureArgs, FeatureScalar};
use oblikovati_foundation::DomainError;

/// Apply scalar or args edits from [`EditFeatureArgs`] onto an existing solid/modify/pattern feature.
pub(crate) fn apply_feature_edit(
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    match def {
        PartFeatureDefinition::SketchPrism(d) => edit_extrude(d, req),
        PartFeatureDefinition::SketchRevolve(d) => edit_revolve(d, req),
        PartFeatureDefinition::SketchSweep(d) => edit_sweep(d, req),
        PartFeatureDefinition::SketchLoft(d) => edit_loft(d, req),
        PartFeatureDefinition::Fillet(d) => edit_fillet(d, req),
        PartFeatureDefinition::Chamfer(d) => edit_chamfer(d, req),
        PartFeatureDefinition::Hole(d) => edit_hole(d, req),
        PartFeatureDefinition::Shell(d) => edit_shell(d, req),
        PartFeatureDefinition::MoveBody(d) => edit_move_body(d, req),
        PartFeatureDefinition::DeleteBody(d) => Ok(PartFeatureDefinition::DeleteBody(d.clone())),
        PartFeatureDefinition::RectangularPattern(d) => edit_rect_pattern(d, req),
        PartFeatureDefinition::CircularPattern(d) => edit_circ_pattern(d, req),
        PartFeatureDefinition::Mirror(d) => edit_mirror(d, req),
        _ => Err(wire_err("edit feature", "editable Part feature")),
    }
}

/// Extract display scalars for `METHOD_FEATURES_GET` across all solid, modify, and pattern features.
pub(crate) fn feature_scalars(
    doc: &PartDocument,
    def: &PartFeatureDefinition,
) -> Vec<FeatureScalar> {
    let p = doc.parameters();
    if let Some(single) = single_feature_scalar(def, p) {
        return vec![single];
    }
    match def {
        PartFeatureDefinition::MoveBody(d) => move_body_scalars(d, p),
        PartFeatureDefinition::RectangularPattern(d) => rect_pattern_scalars(d),
        PartFeatureDefinition::CircularPattern(d) => circ_pattern_scalars(d, p),
        _ => Vec::new(),
    }
}

fn single_feature_scalar(
    def: &PartFeatureDefinition,
    p: &oblikovati_parameters::ParameterSheet,
) -> Option<FeatureScalar> {
    match def {
        PartFeatureDefinition::SketchPrism(d) => Some(scalar(
            0,
            "Distance",
            "cm",
            d.displacement()[2].resolve(p).unwrap_or(0.0),
        )),
        PartFeatureDefinition::SketchRevolve(d) => Some(scalar(
            0,
            "Angle",
            "deg",
            d.angle().resolve(p).unwrap_or(0.0).to_degrees(),
        )),
        PartFeatureDefinition::SketchSweep(d) => {
            let deg = d
                .recipe()
                .twist
                .and_then(|a| a.resolve(p).ok())
                .unwrap_or(0.0)
                .to_degrees();
            Some(scalar(0, "Twist", "deg", deg))
        }
        PartFeatureDefinition::SketchLoft(d) => Some(scalar(
            0,
            "Takeoff Weight",
            "",
            d.recipe().takeoff.map_or(1.0, |t| t.weight),
        )),
        PartFeatureDefinition::Fillet(d) => Some(scalar(
            0,
            "Radius",
            "cm",
            d.radius().resolve(p).unwrap_or(0.0),
        )),
        PartFeatureDefinition::Chamfer(d) => Some(scalar(
            0,
            "Distance",
            "cm",
            d.distance().resolve(p).unwrap_or(0.0),
        )),
        PartFeatureDefinition::Hole(d) => Some(scalar(
            0,
            "Diameter",
            "cm",
            d.recipe().diameter.resolve(p).unwrap_or(0.0),
        )),
        PartFeatureDefinition::Shell(d) => Some(scalar(
            0,
            "Thickness",
            "cm",
            d.resolved_thickness(p).unwrap_or(0.0),
        )),
        _ => None,
    }
}

fn move_body_scalars(
    def: &MoveBodyDefinition,
    p: &oblikovati_parameters::ParameterSheet,
) -> Vec<FeatureScalar> {
    let dx = match def.operations().first() {
        Some(MoveBodyOperation::Translation(v)) => v[0].resolve(p).unwrap_or(0.0),
        Some(MoveBodyOperation::AlongRay { distance, .. }) => distance.resolve(p).unwrap_or(0.0),
        _ => 0.0,
    };
    vec![scalar(0, "X Offset", "cm", dx)]
}

fn rect_pattern_scalars(def: &RectangularPatternDefinition) -> Vec<FeatureScalar> {
    let r = def.recipe();
    let step = (r.steps[0][0].powi(2) + r.steps[0][1].powi(2) + r.steps[0][2].powi(2)).sqrt();
    vec![
        scalar(0, "Spacing", "cm", step),
        scalar_int(1, "Count", r.counts[0] as f64),
    ]
}

fn circ_pattern_scalars(
    def: &CircularPatternDefinition,
    p: &oblikovati_parameters::ParameterSheet,
) -> Vec<FeatureScalar> {
    let r = def.recipe();
    let deg = r.angle.resolve(p).unwrap_or(0.0).to_degrees();
    vec![
        scalar(0, "Angle", "deg", deg),
        scalar_int(1, "Count", r.count as f64),
    ]
}

fn edit_extrude(
    def: &SketchPrismDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = first_scalar_f64(req)?;
    let mut updated = SketchPrismDefinition::new(
        def.sketch(),
        def.selection().clone(),
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(val),
        ],
    )
    .map_err(|e| wire_err("edit extrude", e))?;
    if let Some(taper) = def.taper() {
        updated = updated
            .with_taper(Some(taper))
            .map_err(|e| wire_err("edit extrude taper", e))?;
    }
    Ok(PartFeatureDefinition::SketchPrism(Box::new(updated)))
}

fn edit_revolve(
    def: &SketchRevolveDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let deg = first_scalar_f64(req)?;
    let angle = DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit revolve", e))?;
    let updated = def
        .clone()
        .with_angle(angle)
        .map_err(|e| wire_err("edit revolve", e))?;
    Ok(PartFeatureDefinition::SketchRevolve(Box::new(updated)))
}

fn edit_sweep(
    def: &SketchSweepDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let deg = first_scalar_f64(req)?;
    let mut recipe = def.recipe().clone();
    recipe.version = recipe.version.max(4);
    recipe.twist =
        Some(DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit sweep", e))?);
    let updated =
        SketchSweepDefinition::from_recipe(recipe).map_err(|e| wire_err("edit sweep", e))?;
    Ok(PartFeatureDefinition::SketchSweep(Box::new(updated)))
}

fn edit_loft(
    def: &SketchLoftDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let weight = first_scalar_f64(req)?;
    let mut recipe = def.recipe().clone();
    if recipe.center_line.is_some() {
        let pos = scalar_f64_at(req, 1).unwrap_or(0.5);
        recipe.placed =
            Some(SketchLoftPlacedSection::new(pos, weight).map_err(|e| wire_err("edit loft", e))?);
    } else {
        recipe.output = SketchLoftOutput::Surface;
        recipe.takeoff =
            Some(LoftTakeoffCondition::new(90.0, weight).map_err(|e| wire_err("edit loft", e))?);
    }
    let updated =
        SketchLoftDefinition::from_recipe(recipe).map_err(|e| wire_err("edit loft", e))?;
    Ok(PartFeatureDefinition::SketchLoft(Box::new(updated)))
}

fn edit_fillet(
    def: &FilletDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let r = first_scalar_f64(req)?;
    let updated = FilletDefinition::new(
        def.body().to_vec(),
        def.edges().to_vec(),
        DatumLength::Constant(r),
    )
    .map_err(|e| wire_err("edit fillet", e))?;
    Ok(PartFeatureDefinition::Fillet(Box::new(updated)))
}

fn edit_chamfer(
    def: &ChamferDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let d = first_scalar_f64(req)?;
    let updated = ChamferDefinition::new(
        def.body().to_vec(),
        def.edges().to_vec(),
        DatumLength::Constant(d),
    )
    .map_err(|e| wire_err("edit chamfer", e))?;
    Ok(PartFeatureDefinition::Chamfer(Box::new(updated)))
}

fn edit_hole(
    def: &HoleDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let diameter = first_scalar_f64(req)?;
    let mut recipe = def.recipe();
    recipe.diameter = DatumLength::Constant(diameter);
    let updated = HoleDefinition::from_recipe(recipe).map_err(|e| wire_err("edit hole", e))?;
    Ok(PartFeatureDefinition::Hole(Box::new(updated)))
}

fn edit_shell(
    def: &ShellDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let t = first_scalar_f64(req)?;
    let updated = ShellDefinition::new(
        def.body().to_vec(),
        def.openings().to_vec(),
        DatumLength::Constant(t),
        ShellDirection::Inside,
        Vec::new(),
    )
    .map_err(|e| wire_err("edit shell", e))?;
    Ok(PartFeatureDefinition::Shell(Box::new(updated)))
}

fn edit_move_body(
    def: &MoveBodyDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let dx = first_scalar_f64(req)?;
    let op = MoveBodyOperation::Translation([
        DatumLength::Constant(dx),
        DatumLength::Constant(0.0),
        DatumLength::Constant(0.0),
    ]);
    let updated = MoveBodyDefinition::new(def.body().to_vec(), vec![op])
        .map_err(|e| wire_err("edit moveBody", e))?;
    Ok(PartFeatureDefinition::MoveBody(Box::new(updated)))
}

fn edit_rect_pattern(
    def: &RectangularPatternDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let step = first_scalar_f64(req)?;
    let mut recipe = def.recipe().clone();
    recipe.steps[0] = [step, 0.0, 0.0];
    if let Some(cnt) = scalar_f64_at(req, 1) {
        recipe.counts[0] = cnt.round().max(1.0) as u32;
    }
    let updated = RectangularPatternDefinition::from_parts(RectangularPatternRecipe {
        options: RectangularPatternOptions {
            pattern_mode: PatternTargetMode::Solid,
            ..recipe.options
        },
        ..recipe
    })
    .map_err(|e| wire_err("edit rectPattern", e))?;
    Ok(PartFeatureDefinition::RectangularPattern(Box::new(updated)))
}

fn edit_circ_pattern(
    def: &CircularPatternDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let deg = first_scalar_f64(req)?;
    let mut recipe = def.recipe().clone();
    recipe.angle =
        DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit circPattern", e))?;
    let updated =
        CircularPatternDefinition::new(recipe).map_err(|e| wire_err("edit circPattern", e))?;
    Ok(PartFeatureDefinition::CircularPattern(Box::new(updated)))
}

fn edit_mirror(
    def: &MirrorDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut recipe: MirrorRecipe = def.recipe().clone();
    if let Some(x) = scalar_f64_at(req, 0) {
        recipe.origin[0] = x;
    }
    recipe.mode = MirrorMode::Solid;
    recipe.solid_operation = MirrorSolidOperation::NewSolid;
    let updated = MirrorDefinition::new(recipe).map_err(|e| wire_err("edit mirror", e))?;
    Ok(PartFeatureDefinition::Mirror(Box::new(updated)))
}

pub(crate) fn first_scalar_f64(req: &EditFeatureArgs) -> Result<f64, DomainError> {
    scalar_f64_at(req, 0).ok_or_else(|| wire_err("edit scalars", "numeric scalar at index 0"))
}

pub(crate) fn scalar_f64_at(req: &EditFeatureArgs, idx: i64) -> Option<f64> {
    req.scalars
        .as_deref()?
        .iter()
        .find(|s| s.index == idx)
        .and_then(|s| parse_leading_f64(&s.value))
}

pub(crate) fn parse_leading_f64(raw: &str) -> Option<f64> {
    raw.split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

pub(crate) fn scalar(index: i64, label: &str, unit: &str, value: f64) -> FeatureScalar {
    FeatureScalar {
        index,
        label: label.into(),
        unit: unit.into(),
        value,
        integer: false,
        expression: String::new(),
        parameter_id: 0,
    }
}

fn scalar_int(index: i64, label: &str, value: f64) -> FeatureScalar {
    FeatureScalar {
        integer: true,
        ..scalar(index, label, "", value)
    }
}
