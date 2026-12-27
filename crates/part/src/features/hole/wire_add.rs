// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Hole.
use super::{
    clearance::clearance_bore,
    placement::{degrees, extent, placement_face, position, seat},
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        hole::{
            HoleDefinition, HoleDrillPoint, HoleExtent, HoleFastenerSpec, HoleKind, HoleOptions,
            HoleRecipe, HoleThreadSpec,
        },
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
    },
    features::{
        feature_args::{contract_args, flag_arg, positive_length, require_unused},
        selection::BodySelection,
        wire_helpers::{json_name, wire_err},
    },
};
use oblikovati_api::wire::featureargs::{self, Hole};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// The included angle of a standard twist drill.
const DRILL_TIP_DEG: f64 = 118.0;
/// The hole engine makes one bore on one face, and it has no thread class.
const NOT_AVAILABLE: &[&str] = &[
    "placement",
    "placementSketchIndex",
    "placementFlipped",
    "concentricRef",
    "edge1Ref",
    "edge2Ref",
    "offset1",
    "offset2",
    "pointRef",
    "axisRef",
    "fromFace",
    "fromFaceGeom",
    "threadClass",
];

/// Make a Hole from its contract arguments.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Hole = contract_args(v, featureargs::KIND_HOLE)?;
    require_unused(v, NOT_AVAILABLE, "hole")?;
    let part = eval.evaluate(doc)?;
    let recipe = build_hole_recipe(doc, &part, v, &args)?;
    let def = HoleDefinition::from_recipe(recipe).map_err(|cause| wire_err("hole", cause))?;
    Ok((
        json_name(v, "Hole"),
        PartFeatureDefinition::Hole(Box::new(def)),
    ))
}

fn build_hole_recipe(
    doc: &PartDocument,
    part: &crate::EvaluatedPart,
    v: &Value,
    args: &Hole,
) -> Result<HoleRecipe, DomainError> {
    let BodySelection { body, mut keys } = placement_face(part, args, "hole")?;
    let (diameter, fastener) = bore(doc, v, args)?;
    let extent = extent(doc, part, v, args, "hole")?;
    let options = options(doc, v, args, fastener, &extent)?;
    let pos = position(doc, args, "hole")?;
    Ok(canonical_hole_recipe(
        body,
        keys.remove(0),
        pos,
        diameter,
        extent,
        options,
    ))
}

fn canonical_hole_recipe(
    body: Vec<u8>,
    face: Vec<u8>,
    position: crate::feature::hole::HolePosition,
    diameter: DatumLength,
    extent: HoleExtent,
    options: HoleOptions,
) -> HoleRecipe {
    let mut recipe = HoleRecipe {
        version: 1,
        body,
        face,
        position,
        diameter,
        extent,
        options,
    };
    recipe.version = recipe.canonical_version();
    recipe
}

fn bore(
    doc: &PartDocument,
    v: &Value,
    args: &Hole,
) -> Result<(DatumLength, Option<HoleFastenerSpec>), DomainError> {
    let Some(clearance) = args.clearance.as_deref() else {
        return positive_length(doc, v, "diameter", "hole").map(|diameter| (diameter, None));
    };
    require_unused(v, &["diameter"], "hole with clearance:")?;
    let (fastener, diameter) = clearance_bore(clearance)?;
    Ok((DatumLength::Constant(diameter), Some(fastener)))
}

fn options(
    doc: &PartDocument,
    v: &Value,
    args: &Hole,
    fastener: Option<HoleFastenerSpec>,
    extent: &HoleExtent,
) -> Result<HoleOptions, DomainError> {
    let (kind, thread) = resolve_hole_kind(v, args, fastener.is_some())?;
    Ok(HoleOptions {
        kind,
        seat: seat(doc, v, args, "hole")?,
        drill_point: drill_point(doc, v, args, extent)?,
        fastener,
        thread,
        extend_start: flag_arg(v, "extendStart", "hole")?,
        ..HoleOptions::default()
    })
}

fn resolve_hole_kind(
    v: &Value,
    args: &Hole,
    has_fastener: bool,
) -> Result<(HoleKind, Option<HoleThreadSpec>), DomainError> {
    let (kind, thread) = thread(v, args)?;
    if has_fastener && thread.is_some() {
        return Err(wire_err("hole clearance", "no thread in a clearance hole"));
    }
    Ok((
        if has_fastener {
            HoleKind::Clearance
        } else {
            kind
        },
        thread,
    ))
}

/// The seat and the thread are independent; the type `tapped` is an older name of a thread.
fn thread(v: &Value, args: &Hole) -> Result<(HoleKind, Option<HoleThreadSpec>), DomainError> {
    let Some(kind) = parse_thread_kind(v, args)? else {
        return Ok((HoleKind::Simple, None));
    };
    let designation = args.designation.trim();
    let thread = HoleThreadSpec {
        profile: thread_profile(kind, designation)?.into(),
        designation: designation.into(),
        full_depth: flag_arg(v, "fullDepth", "hole")?,
        left_hand: args.left_handed,
    };
    Ok((kind, Some(thread)))
}

fn parse_thread_kind(v: &Value, args: &Hole) -> Result<Option<HoleKind>, DomainError> {
    match (args.tap.trim(), args.type_.trim()) {
        ("tapped", _) | ("", "tapped") => Ok(Some(HoleKind::Tapped)),
        ("taperTapped", _) => Ok(Some(HoleKind::TaperTapped)),
        ("" | "none", _) => {
            require_unused(
                v,
                &["designation", "leftHanded", "fullDepth"],
                "hole without a thread:",
            )?;
            Ok(None)
        }
        (other, _) => Err(wire_err(
            format!("hole tap {other:?}"),
            "none, tapped, or taperTapped",
        )),
    }
}

fn thread_profile(kind: HoleKind, designation: &str) -> Result<&'static str, DomainError> {
    let is_pipe = designation.contains("NPT");
    match kind {
        HoleKind::TaperTapped if is_pipe => Ok("NPT"),
        HoleKind::Tapped if designation.starts_with('M') => Ok("ISO Metric profile"),
        HoleKind::Tapped if designation.contains("UN") => Ok("ANSI Unified Screw Threads"),
        _ => {
            let expected = "M5x0.8 or 1/4-20 UNC for a tapped hole, 1/8-27 NPT for a taper";
            Err(wire_err(
                format!("hole designation {designation:?}"),
                expected,
            ))
        }
    }
}

/// A bore through all material has no bottom, so the contract ignores the drill point there.
fn drill_point(
    doc: &PartDocument,
    v: &Value,
    args: &Hole,
    extent: &HoleExtent,
) -> Result<HoleDrillPoint, DomainError> {
    match args.drill_point.trim() {
        "" | "flat" => require_unused(v, &["tipAngle"], "hole with a flat bottom:")
            .map(|()| HoleDrillPoint::Flat),
        "angled" if *extent == HoleExtent::ThroughAll => Ok(HoleDrillPoint::Flat),
        "angled" => Ok(HoleDrillPoint::Angle(
            degrees(doc, v, "tipAngle")?.unwrap_or(DRILL_TIP_DEG),
        )),
        other => Err(wire_err(
            format!("hole drillPoint {other:?}"),
            "flat or angled",
        )),
    }
}
