// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Hole.
use super::clearance::clearance_bore;
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        hole::{
            HoleDefinition, HoleDrillPoint, HoleExtent, HoleFastenerSpec, HoleKind, HoleOptions,
            HolePosition, HoleRecipe, HoleSeat, HoleTerminationSurface, HoleThreadSpec,
        },
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
    },
    features::{
        feature_args::{contract_args, datum_length, positive_length, require_unused, vector_arg},
        selection::{BodySelection, face_at, face_selection},
        wire_helpers::{
            ResolvedPlaneRef, dto::decode_wire_ref, json_name, json_opt_angle_rad,
            resolve_origin_or_work_plane, wire_err,
        },
    },
};
use oblikovati_api::wire::featureargs::{self, Hole};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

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
    let BodySelection { body, mut keys } = placement_face(&part, &args)?;
    let (diameter, fastener) = bore(doc, v, &args)?;
    let extent = extent(doc, &part, v, &args)?;
    let options = options(doc, v, &args, fastener, &extent)?;
    let mut recipe = HoleRecipe {
        version: 1,
        body,
        face: keys.remove(0),
        position: position(doc, &args)?,
        diameter,
        extent,
        options,
    };
    recipe.version = recipe.canonical_version();
    let def = HoleDefinition::from_recipe(recipe).map_err(|cause| wire_err("hole", cause))?;
    let name = json_name(v, "Hole");
    Ok((name, PartFeatureDefinition::Hole(Box::new(def))))
}

fn placement_face(part: &EvaluatedPart, args: &Hole) -> Result<BodySelection, DomainError> {
    let key = match args.placement_face_geom.as_deref() {
        Some(selector) => face_at(part, selector, "hole placementFaceGeom")?,
        None => decode_wire_ref(&args.face_ref, "hole faceRef")?,
    };
    face_selection(part, vec![key], None, "hole")
}

/// No center means the centroid of the face.
fn position(doc: &PartDocument, args: &Hole) -> Result<HolePosition, DomainError> {
    let expressions = args.center_expr.as_deref().unwrap_or_default();
    if expressions.is_empty() {
        let center = vector_arg(args.center.clone().filter(|c| !c.is_empty()), "hole center")?;
        return Ok(center.map_or(HolePosition::FaceCentroid, |center| {
            HolePosition::ModelPoint(center.map(DatumLength::Constant))
        }));
    }
    let [x, y, z] = expressions else {
        let subject = format!("hole centerExpr {expressions:?}");
        return Err(wire_err(subject, "three expressions"));
    };
    let coordinate = |text: &String| {
        let length = datum_length(doc, &json!({ "centerExpr": text }), "centerExpr")?;
        length.ok_or_else(|| wire_err("hole centerExpr", "three expressions that are not empty"))
    };
    let center = [coordinate(x)?, coordinate(y)?, coordinate(z)?];
    Ok(HolePosition::ModelPoint(center))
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

fn extent(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
    args: &Hole,
) -> Result<HoleExtent, DomainError> {
    let termination = match args.termination.trim() {
        "" if args.depth.trim().is_empty() => "through-all",
        "" => "distance",
        given => given,
    };
    let unused: &[&str] = match termination {
        "distance" => &["toFace", "toFaceGeom"],
        "through-all" => &["depth", "toFace", "toFaceGeom"],
        "to-face" => &["depth"],
        other => {
            let subject = format!("hole termination {other:?}");
            return Err(wire_err(subject, "distance, through-all, or to-face"));
        }
    };
    require_unused(v, unused, &format!("hole {termination}:"))?;
    match termination {
        "distance" => positive_length(doc, v, "depth", "hole").map(HoleExtent::Distance),
        "through-all" => Ok(HoleExtent::ThroughAll),
        _ => stop_surface(doc, part, args).map(HoleExtent::ToSurface),
    }
}

/// The bore stops at a plane of the part or at a face.
fn stop_surface(
    doc: &PartDocument,
    part: &EvaluatedPart,
    args: &Hole,
) -> Result<HoleTerminationSurface, DomainError> {
    if let Some(selector) = args.to_face_geom.as_deref() {
        return face_at(part, selector, "hole toFaceGeom").map(HoleTerminationSurface::Face);
    }
    let text = args.to_face.trim();
    match resolve_origin_or_work_plane(doc, text, "hole toFace") {
        Ok(ResolvedPlaneRef::Origin(plane)) => Ok(HoleTerminationSurface::OriginPlane(plane)),
        Ok(ResolvedPlaneRef::WorkPlane(id)) => Ok(HoleTerminationSurface::WorkPlane(id)),
        Err(_) => stop_face(part, text).map(HoleTerminationSurface::Face),
    }
}

fn stop_face(part: &EvaluatedPart, text: &str) -> Result<Vec<u8>, DomainError> {
    let refuse = |cause: DomainError| {
        let expected = format!("a planar face key, plane/<id>, or origin/plane/<name> ({cause})");
        wire_err(format!("hole toFace {text:?}"), expected)
    };
    let key = decode_wire_ref(text, "toFace").map_err(refuse)?;
    let mut found = face_selection(part, vec![key], None, "hole toFace").map_err(refuse)?;
    Ok(found.keys.remove(0))
}

fn options(
    doc: &PartDocument,
    v: &Value,
    args: &Hole,
    fastener: Option<HoleFastenerSpec>,
    extent: &HoleExtent,
) -> Result<HoleOptions, DomainError> {
    let (kind, thread) = thread(v, args)?;
    if fastener.is_some() && thread.is_some() {
        return Err(wire_err("hole clearance", "no thread in a clearance hole"));
    }
    Ok(HoleOptions {
        kind: match fastener {
            Some(_) => HoleKind::Clearance,
            None => kind,
        },
        seat: seat(doc, v, args)?,
        drill_point: drill_point(doc, v, args, extent)?,
        fastener,
        thread,
        ..HoleOptions::default()
    })
}

/// The seat and the thread are independent; the type `tapped` is an older name of a thread.
fn thread(v: &Value, args: &Hole) -> Result<(HoleKind, Option<HoleThreadSpec>), DomainError> {
    let kind = match (args.tap.trim(), args.type_.trim()) {
        ("tapped", _) | ("", "tapped") => HoleKind::Tapped,
        ("taperTapped", _) => HoleKind::TaperTapped,
        ("" | "none", _) => {
            require_unused(v, &["designation", "leftHanded"], "hole without a thread:")?;
            return Ok((HoleKind::Simple, None));
        }
        (other, _) => {
            let subject = format!("hole tap {other:?}");
            return Err(wire_err(subject, "none, tapped, or taperTapped"));
        }
    };
    let designation = args.designation.trim();
    let thread = HoleThreadSpec {
        profile: thread_profile(kind, designation)?.into(),
        designation: designation.into(),
        full_depth: false,
        left_hand: args.left_handed,
    };
    Ok((kind, Some(thread)))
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

fn seat(doc: &PartDocument, v: &Value, args: &Hole) -> Result<HoleSeat, DomainError> {
    let (sunk, counter) = (
        ["sinkDiameter", "includedAngle"],
        ["counterDiameter", "counterDepth"],
    );
    let kind = args.type_.trim();
    let unused: &[&str] = match kind {
        "counterbore" | "spotface" => &sunk,
        "countersink" => &counter,
        "" | "drilled" | "tapped" => &[sunk[0], sunk[1], counter[0], counter[1]],
        other => {
            let expected = "drilled, counterbore, countersink, spotface, or tapped";
            return Err(wire_err(format!("hole type {other:?}"), expected));
        }
    };
    require_unused(v, unused, &format!("hole {kind}:"))?;
    let size = |key: &str| positive_length(doc, v, key, "hole");
    match kind {
        "counterbore" => Ok(HoleSeat::Counterbore {
            diameter: size("counterDiameter")?,
            depth: size("counterDepth")?,
        }),
        "spotface" => Ok(HoleSeat::Spotface {
            diameter: size("counterDiameter")?,
            depth: size("counterDepth")?,
        }),
        "countersink" => Ok(HoleSeat::Countersink {
            diameter: size("sinkDiameter")?,
            angle_deg: degrees(doc, v, "includedAngle")?
                .ok_or_else(|| wire_err("hole includedAngle", "an angle for a countersink"))?,
        }),
        _ => Ok(HoleSeat::None),
    }
}

fn degrees(doc: &PartDocument, v: &Value, key: &str) -> Result<Option<f64>, DomainError> {
    Ok(json_opt_angle_rad(doc, v, key)?.map(f64::to_degrees))
}

/// A bore through all material has no bottom, so the contract ignores the drill point there.
fn drill_point(
    doc: &PartDocument,
    v: &Value,
    args: &Hole,
    extent: &HoleExtent,
) -> Result<HoleDrillPoint, DomainError> {
    match args.drill_point.trim() {
        "" | "flat" => {
            require_unused(v, &["tipAngle"], "hole with a flat bottom:")?;
            Ok(HoleDrillPoint::Flat)
        }
        "angled" if *extent == HoleExtent::ThroughAll => Ok(HoleDrillPoint::Flat),
        "angled" => {
            let angle = degrees(doc, v, "tipAngle")?.unwrap_or(DRILL_TIP_DEG);
            Ok(HoleDrillPoint::Angle(angle))
        }
        other => {
            let subject = format!("hole drillPoint {other:?}");
            Err(wire_err(subject, "flat or angled"))
        }
    }
}
