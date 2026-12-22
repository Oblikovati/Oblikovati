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
    features::wire_helpers::{
        json_opt_length_cm, parse_leading_f64, resolve_body_and_face, wire_err,
    },
};
use oblikovati_api::wire::EditFeatureArgs;
use oblikovati_foundation::DomainError;
use serde_json::Value;

pub(super) fn hole_seat_label(seat: &HoleSeat) -> &'static str {
    match seat {
        HoleSeat::None => "None",
        HoleSeat::Counterbore { .. } => "Counterbore",
        HoleSeat::Countersink { .. } => "Countersink",
        HoleSeat::Spotface { .. } => "Spotface",
    }
}

pub(super) fn apply_hole_seat(
    doc: &PartDocument,
    recipe: &mut HoleRecipe,
    args: Option<&Value>,
) -> Result<bool, DomainError> {
    let Some(raw) = args.and_then(|v| v.get("seat")).filter(|v| !v.is_null()) else {
        return Ok(false);
    };
    let label = raw.as_str().ok_or_else(|| {
        wire_err(
            format!("hole seat {raw}"),
            "None, Counterbore, Countersink, or Spotface",
        )
    })?;
    let bore = recipe.diameter.resolve(doc.parameters()).unwrap_or(0.6);
    recipe.options.seat = parse_hole_seat(label.trim(), recipe.options.seat, bore)?;
    Ok(true)
}

fn parse_hole_seat(label: &str, current: HoleSeat, bore: f64) -> Result<HoleSeat, DomainError> {
    match label.to_ascii_lowercase().as_str() {
        "none" => Ok(HoleSeat::None),
        "counterbore" => Ok(keep_or_counterbore(current, bore)),
        "spotface" => Ok(keep_or_spotface(current, bore)),
        "countersink" => Ok(keep_or_countersink(current, bore)),
        _ => Err(wire_err(
            format!("hole seat {label:?}"),
            "None, Counterbore, Countersink, or Spotface",
        )),
    }
}

fn keep_or_counterbore(current: HoleSeat, bore: f64) -> HoleSeat {
    if matches!(current, HoleSeat::Counterbore { .. }) {
        return current;
    }
    HoleSeat::Counterbore {
        diameter: DatumLength::Constant(bore * 1.6),
        depth: DatumLength::Constant(bore * 0.5),
    }
}

fn keep_or_spotface(current: HoleSeat, bore: f64) -> HoleSeat {
    if matches!(current, HoleSeat::Spotface { .. }) {
        return current;
    }
    HoleSeat::Spotface {
        diameter: DatumLength::Constant(bore * 1.6),
        depth: DatumLength::Constant(bore * 0.25),
    }
}

fn keep_or_countersink(current: HoleSeat, bore: f64) -> HoleSeat {
    if matches!(current, HoleSeat::Countersink { .. }) {
        return current;
    }
    HoleSeat::Countersink {
        diameter: DatumLength::Constant(bore * 1.6),
        angle_deg: 90.0,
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
    let term = args
        .and_then(|v| v.get("termination"))
        .and_then(Value::as_str);
    match term.map(str::to_ascii_lowercase).as_deref() {
        Some("throughall") => Ok(set_extent(recipe, HoleExtent::ThroughAll)),
        Some("distance") => apply_distance_extent(doc, recipe, args, depth),
        Some("tosurface") => {
            let ext = hole_to_surface(doc, eval, args, &recipe.extent)?;
            Ok(set_extent(recipe, ext))
        }
        Some(o) => Err(wire_err(
            format!("edit hole termination {o:?}"),
            "ThroughAll, Distance, or ToSurface",
        )),
        None => apply_implicit_extent(doc, eval, recipe, args, depth),
    }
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
    let next = if let Some(d) = depth {
        DatumLength::Constant(d)
    } else if let Some(d) = args
        .and_then(|v| json_opt_length_cm(doc, v, "depth").transpose())
        .transpose()?
    {
        DatumLength::Constant(d)
    } else if let HoleExtent::Distance(existing) = recipe.extent {
        existing
    } else {
        DatumLength::Constant(1.0)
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
    let Some(entry) = req
        .scalars
        .as_deref()
        .and_then(|s| s.iter().find(|e| e.index == idx))
    else {
        return Ok(None);
    };
    let val = parse_leading_f64(&entry.value)
        .filter(|v| *v > 0.0)
        .ok_or_else(|| {
            wire_err(
                format!("edit hole {field} {:?}", entry.value),
                "finite positive number",
            )
        })?;
    Ok(Some(val))
}
