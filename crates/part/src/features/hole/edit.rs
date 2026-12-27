// SPDX-License-Identifier: GPL-2.0-only
//! Edit-patch, seat, and strict scalar helpers for `Modify.Hole`.

use super::{
    hole_to_surface, non_empty_selector, resolve_planar_face_selector, termination_surface_arg,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        hole::{HoleDefinition, HoleExtent, HoleRecipe, HoleSeat},
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
    },
    features::feature_args::positive_length,
    features::wire_helpers::{
        json_opt_angle_rad, json_opt_length_cm, parse_leading_f64, resolve_body_and_face, wire_err,
    },
};
use oblikovati_api::wire::EditFeatureArgs;
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// A new seat needs its sizes; a seat of the same type keeps the sizes that are not given.
pub(super) fn apply_hole_seat(
    doc: &PartDocument,
    recipe: &mut HoleRecipe,
    args: Option<&Value>,
) -> Result<bool, DomainError> {
    let Some(args) = args.filter(|v| v.get("seat").is_some_and(|seat| !seat.is_null())) else {
        return Ok(false);
    };
    recipe.options.seat = parse_edited_seat(doc, recipe.options.seat, args)?;
    Ok(true)
}

fn parse_edited_seat(
    doc: &PartDocument,
    current: HoleSeat,
    args: &Value,
) -> Result<HoleSeat, DomainError> {
    let (diameter, depth, angle) = seat_sizes(current);
    match args["seat"].as_str().unwrap_or_default() {
        "None" => Ok(HoleSeat::None),
        "Counterbore" => parse_cylindrical_seat(doc, args, diameter, depth, false),
        "Spotface" => parse_cylindrical_seat(doc, args, diameter, depth, true),
        "Countersink" => parse_edited_countersink(doc, args, diameter, angle),
        _ => Err(wire_err(
            format!("hole seat {}", args["seat"]),
            "None, Counterbore, Countersink, or Spotface",
        )),
    }
}

fn parse_cylindrical_seat(
    doc: &PartDocument,
    args: &Value,
    diameter: Option<DatumLength>,
    depth: Option<DatumLength>,
    spotface: bool,
) -> Result<HoleSeat, DomainError> {
    let diameter = seat_size(doc, args, "seat_diameter", diameter)?;
    let depth = seat_size(doc, args, "seat_depth", depth)?;
    Ok(if spotface {
        HoleSeat::Spotface { diameter, depth }
    } else {
        HoleSeat::Counterbore { diameter, depth }
    })
}

fn seat_size(
    doc: &PartDocument,
    args: &Value,
    key: &str,
    current: Option<DatumLength>,
) -> Result<DatumLength, DomainError> {
    match current {
        Some(existing) if args.get(key).is_none() => Ok(existing),
        _ => positive_length(doc, args, key, "hole"),
    }
}

fn parse_edited_countersink(
    doc: &PartDocument,
    args: &Value,
    diameter: Option<DatumLength>,
    angle: Option<f64>,
) -> Result<HoleSeat, DomainError> {
    let angle_deg = json_opt_angle_rad(doc, args, "seat_angle")?
        .map(f64::to_degrees)
        .or(angle)
        .ok_or_else(|| wire_err("hole seat_angle", "an angle for a countersink"))?;
    Ok(HoleSeat::Countersink {
        diameter: seat_size(doc, args, "seat_diameter", diameter)?,
        angle_deg,
    })
}

/// The diameter, the depth, and the angle in degrees of a seat.
pub(super) fn seat_sizes(
    seat: HoleSeat,
) -> (Option<DatumLength>, Option<DatumLength>, Option<f64>) {
    match seat {
        HoleSeat::None => (None, None, None),
        HoleSeat::Counterbore { diameter, depth } | HoleSeat::Spotface { diameter, depth } => {
            (Some(diameter), Some(depth), None)
        }
        HoleSeat::Countersink {
            diameter,
            angle_deg,
        } => (Some(diameter), None, Some(angle_deg)),
    }
}

pub(super) fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Hole(d) = def else {
        return Err(wire_err("edit hole", "Hole definition"));
    };
    let mut recipe = d.recipe();
    apply_hole_patch(doc, eval, &mut recipe, req)?;
    recipe.version = recipe.canonical_version();
    let updated = HoleDefinition::from_recipe(recipe).map_err(|e| wire_err("edit hole", e))?;
    Ok(PartFeatureDefinition::Hole(Box::new(updated)))
}

fn apply_hole_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut HoleRecipe,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let args = req.args.0.as_ref();
    let mutated = apply_hole_diameter(recipe, req)?
        | apply_hole_placement(doc, eval, recipe, args)?
        | apply_hole_extent(doc, eval, recipe, req)?
        | apply_hole_seat(doc, recipe, args)?;
    if !mutated {
        let got = format!("edit hole scalars={:?} args={args:?}", req.scalars);
        return Err(wire_err(
            got,
            "diameter, depth, placement, termination, or seat",
        ));
    }
    Ok(())
}

fn apply_hole_diameter(
    recipe: &mut HoleRecipe,
    req: &EditFeatureArgs,
) -> Result<bool, DomainError> {
    let Some(dia) = strict_positive_scalar(req, 0, "diameter")? else {
        return Ok(false);
    };
    recipe.diameter = DatumLength::Constant(dia);
    Ok(true)
}

fn apply_hole_placement(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut HoleRecipe,
    args: Option<&Value>,
) -> Result<bool, DomainError> {
    let Some(v) = args else {
        return Ok(false);
    };
    let pair = if v.get("faceKey").is_some_and(|f| !f.is_null()) {
        resolve_body_and_face(doc, eval, v)?
    } else if v.get("placement").is_some_and(|p| !p.is_null()) {
        resolve_placement_arg(doc, eval, v)?
    } else {
        return Ok(false);
    };
    (recipe.body, recipe.face) = pair;
    Ok(true)
}

fn resolve_placement_arg(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(Vec<u8>, Vec<u8>), DomainError> {
    let raw = non_empty_selector(v, "placement")?.ok_or_else(|| {
        wire_err(
            format!("edit hole placement {}", v["placement"]),
            "planar B-Rep face (face:<hex>, body/<n>/face/<m>, or hex/base64 face key)",
        )
    })?;
    resolve_planar_face_selector(doc, eval, raw.trim(), "placement")
}

fn apply_hole_extent(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut HoleRecipe,
    req: &EditFeatureArgs,
) -> Result<bool, DomainError> {
    let args = req.args.0.as_ref();
    let depth = strict_positive_scalar(req, 1, "depth")?;
    let term = args.and_then(|v| v["termination"].as_str());
    match term.map(str::to_ascii_lowercase).as_deref() {
        Some("throughall") => Ok(set_extent(recipe, HoleExtent::ThroughAll)),
        Some("distance") => apply_distance_extent(doc, recipe, args, depth),
        Some("tosurface") => apply_to_surface_extent(doc, eval, recipe, args),
        Some(o) => Err(wire_err(
            format!("edit hole termination {o:?}"),
            "ThroughAll, Distance, or ToSurface",
        )),
        None => apply_implicit_extent(doc, eval, recipe, args, depth),
    }
}

fn apply_to_surface_extent(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut HoleRecipe,
    args: Option<&Value>,
) -> Result<bool, DomainError> {
    let extent = hole_to_surface(doc, eval, args, &recipe.extent)?;
    Ok(set_extent(recipe, extent))
}

fn set_extent(recipe: &mut HoleRecipe, extent: HoleExtent) -> bool {
    recipe.extent = extent;
    true
}

fn apply_distance_extent(
    doc: &PartDocument,
    recipe: &mut HoleRecipe,
    args: Option<&Value>,
    depth: Option<f64>,
) -> Result<bool, DomainError> {
    let arg_depth = args
        .and_then(|v| json_opt_length_cm(doc, v, "depth").transpose())
        .transpose()?;
    let next = match depth.or(arg_depth) {
        Some(d) => DatumLength::Constant(d),
        None => match recipe.extent {
            HoleExtent::Distance(existing) => existing,
            _ => DatumLength::Constant(1.0),
        },
    };
    recipe.extent = HoleExtent::Distance(next);
    Ok(true)
}

fn apply_implicit_extent(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut HoleRecipe,
    args: Option<&Value>,
    depth: Option<f64>,
) -> Result<bool, DomainError> {
    if termination_surface_arg(args)?.is_some() {
        recipe.extent = hole_to_surface(doc, eval, args, &recipe.extent)?;
        return Ok(true);
    }
    if let Some(d) = depth
        && matches!(recipe.extent, HoleExtent::Distance(_))
    {
        recipe.extent = HoleExtent::Distance(DatumLength::Constant(d));
        return Ok(true);
    }
    Ok(false)
}

fn strict_positive_scalar(
    req: &EditFeatureArgs,
    idx: i64,
    field: &str,
) -> Result<Option<f64>, DomainError> {
    let Some(scalars) = req.scalars.as_deref() else {
        return Ok(None);
    };
    let Some(entry) = scalars.iter().find(|e| e.index == idx) else {
        return Ok(None);
    };
    let err = || {
        wire_err(
            format!("edit hole {field} {:?}", entry.value),
            "finite positive number",
        )
    };
    parse_leading_f64(&entry.value)
        .filter(|v| *v > 0.0)
        .map(Some)
        .ok_or_else(err)
}
