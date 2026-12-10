// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing (`skin`, `surfacePrimitive`, `cvSculpt`), work-surface (`get`, `rename`, `setVisible`),
//! and Work-Plane-bound Symmetric Modeling (`symmetry.get`, `symmetry.set`, `symmetry.realize`)
//! wire handlers for `#4248` (`F01`) and `#4249` (`F02`).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        stitch::{StitchDefinition, StitchRecipe},
        surfacing_feature::{CvSculptOffset, SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::{
        wire_ext::{body_key_and_topo, decode_hex_key, parse_tolerance_mm, work_surfaces_snapshot},
        wire_helpers::wire_err,
    },
    kernel::body_queries::hex_key,
    surfacing::{
        NurbsCurve3D,
        primary_surfaces::{NurbsSurfacePatch, SkinOptions},
    },
};
use oblikovati_api::wire::{
    FeatureDetail, FeatureInfo, FeatureOutputs, METHOD_SYMMETRY_GET, METHOD_SYMMETRY_REALIZE,
    METHOD_SYMMETRY_SET, METHOD_WORK_SURFACES_GET, METHOD_WORK_SURFACES_RENAME,
    METHOD_WORK_SURFACES_SET_VISIBLE, RenameWorkSurfaceArgs, SetWorkSurfaceVisibleArgs,
    SymmetryRealizeArgs, SymmetryRealizeResult, SymmetrySetArgs, SymmetryState,
    WorkSurfaceDetailResult, WorkSurfaceRefArgs,
};
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Dispatch `workSurfaces.{get,rename,setVisible}` and `symmetry.{get,set,realize}`.
pub(super) fn try_dispatch_surfacing(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_WORK_SURFACES_GET => handle_work_surface_get(doc, eval, json),
        METHOD_WORK_SURFACES_RENAME => handle_work_surface_rename(doc, eval, json),
        METHOD_WORK_SURFACES_SET_VISIBLE => handle_work_surface_visible(doc, eval, json),
        METHOD_SYMMETRY_GET => encode_json(&doc.symmetry_state()),
        METHOD_SYMMETRY_SET => handle_symmetry_set(doc, eval, json),
        METHOD_SYMMETRY_REALIZE => handle_symmetry_realize(doc, eval, json),
        _ => return None,
    })
}

/// Parse `features.add` for P0 surfacing kinds (`skin`, `surfacePrimitive`, `cvSculpt`).
pub(crate) fn wire_add_surfacing(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op) = match kind {
        "skin" => parse_skin_args(p)?,
        "surfacePrimitive" => parse_primitive_args(p)?,
        "cvSculpt" => parse_cv_sculpt_args(p)?,
        other => {
            return Err(wire_err(
                "surfacing feature kind",
                format!("skin|surfacePrimitive|cvSculpt, got {other:?}"),
            ));
        }
    };
    let prefix = op.default_feature_prefix();
    let def = SurfacingFeatureDefinition::new(op).map_err(|e| wire_err(kind, e))?;
    let name = requested
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("{prefix}{}", doc.features().features().len() + 1));
    Ok((name, PartFeatureDefinition::Surfacing(Box::new(def))))
}

fn parse_skin_args(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: SkinWireArgs = serde_json::from_value(p.clone()).map_err(|e| wire_err("skin", e))?;
    if args.sections.len() < 2 {
        return Err(wire_err("skin", "at least 2 section curves"));
    }
    Ok((
        args.name,
        SurfacingOperation::Skin {
            sections: args.sections,
            options: args.options,
        },
    ))
}

fn parse_primitive_args(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: PrimitiveWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("surfacePrimitive", e))?;
    let op = match args.shape.trim().to_ascii_lowercase().as_str() {
        "" | "plane" => SurfacingOperation::PrimitivePlane {
            origin: args.origin.unwrap_or([0.0, 0.0, 0.0]),
            u_axis: args.u_axis.unwrap_or([1.0, 0.0, 0.0]),
            v_axis: args.v_axis.unwrap_or([0.0, 1.0, 0.0]),
            width: args.width.unwrap_or(10.0),
            height: args.height.unwrap_or(10.0),
            degree: args.degree,
            spans: args.spans,
        },
        other => {
            return Err(wire_err(
                "surfacePrimitive",
                format!("plane primitive shape, got {other:?}"),
            ));
        }
    };
    Ok((args.name, op))
}

fn parse_cv_sculpt_args(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: CvSculptWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("cvSculpt", e))?;
    if args.offsets.is_empty() {
        return Err(wire_err("cvSculpt", "at least one CV offset"));
    }
    Ok((
        args.name,
        SurfacingOperation::CvSculpt {
            base_surface: args.base_surface,
            offsets: args.offsets,
        },
    ))
}

fn handle_work_surface_get(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: WorkSurfaceRefArgs = decode_json(METHOD_WORK_SURFACES_GET, json)?;
    let surfaces = work_surfaces_snapshot(doc, eval)?;
    let surface = find_surface_by_index(&surfaces, args.index)?;
    encode_json(&WorkSurfaceDetailResult { surface })
}

fn handle_work_surface_rename(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: RenameWorkSurfaceArgs = decode_json(METHOD_WORK_SURFACES_RENAME, json)?;
    let trimmed = args.name.trim();
    if trimmed.is_empty() {
        return Err(wire_err("workSurfaces.rename", "non-empty surface name"));
    }
    let surfaces = work_surfaces_snapshot(doc, eval)?;
    let current = find_surface_by_index(&surfaces, args.index)?;
    doc.set_body_name(current.ref_, trimmed);
    let refreshed = work_surfaces_snapshot(doc, eval)?;
    let surface = find_surface_by_index(&refreshed, args.index)?;
    encode_json(&WorkSurfaceDetailResult { surface })
}

fn handle_work_surface_visible(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetWorkSurfaceVisibleArgs = decode_json(METHOD_WORK_SURFACES_SET_VISIBLE, json)?;
    let surfaces = work_surfaces_snapshot(doc, eval)?;
    let current = find_surface_by_index(&surfaces, args.index)?;
    doc.set_work_surface_visible(current.ref_, args.visible);
    let refreshed = work_surfaces_snapshot(doc, eval)?;
    let surface = find_surface_by_index(&refreshed, args.index)?;
    encode_json(&WorkSurfaceDetailResult { surface })
}

fn find_surface_by_index(
    surfaces: &[oblikovati_api::wire::WorkSurfaceInfo],
    index: i64,
) -> Result<oblikovati_api::wire::WorkSurfaceInfo, DomainError> {
    surfaces
        .iter()
        .find(|s| s.index == index)
        .cloned()
        .ok_or_else(|| wire_err("workSurface", format!("existing surface index {index}")))
}

fn handle_symmetry_set(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: SymmetrySetArgs = decode_json(METHOD_SYMMETRY_SET, json)?;
    let plane_ref = normalize_plane_ref(&args.work_plane_ref);
    let _ = resolve_plane_frame(doc, eval, &plane_ref)?;
    let continuity = parse_continuity(&args.centerline_continuity)?;
    let keys: Vec<String> = args
        .target_body_keys
        .unwrap_or_default()
        .into_iter()
        .map(|k| k.trim().to_owned())
        .filter(|k| !k.is_empty())
        .collect();
    let state = SymmetryState {
        enabled: args.enabled,
        work_plane_ref: plane_ref,
        target_body_keys: (!keys.is_empty()).then_some(keys),
        collection_id: args.collection_id.trim().to_owned(),
        centerline_continuity: continuity.into(),
        show_zebra: args.show_zebra,
    };
    doc.set_symmetry_state(state.clone());
    encode_json(&state)
}

fn handle_symmetry_realize(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: SymmetryRealizeArgs = if json.trim().is_empty() || json.trim() == "{}" {
        SymmetryRealizeArgs::default()
    } else {
        decode_json(METHOD_SYMMETRY_REALIZE, json)?
    };
    let active = doc.symmetry_state();
    let plane_ref = if args.work_plane_ref.trim().is_empty() {
        normalize_plane_ref(&active.work_plane_ref)
    } else {
        normalize_plane_ref(&args.work_plane_ref)
    };
    let (origin, normal) = resolve_plane_frame(doc, eval, &plane_ref)?;
    let body_key = resolve_mirror_source_key(doc, eval, &args, &active)?;
    let mirror_name = if args.name.trim().is_empty() {
        format!("SymmetryMirror{}", doc.features().features().len() + 1)
    } else {
        args.name.trim().to_owned()
    };
    let mirror_def = PartFeatureDefinition::mirror_new_solid(body_key.clone(), origin, normal)?;
    let mirror_id = doc.append_feature(&mirror_name, mirror_def)?;
    let evaluated = eval.evaluate(doc)?;
    let mirror_detail = build_feature_detail(mirror_id, &mirror_name, "mirror", &evaluated);
    let mirror_outputs = build_feature_outputs(mirror_id, &evaluated);

    if !args.stitch {
        return encode_json(&SymmetryRealizeResult {
            mirror_feature: mirror_detail,
            stitch_feature: None,
            outputs: mirror_outputs,
        });
    }
    let mirrored_key = decode_hex_key(&mirror_outputs.body_key)?;
    let tol_mm = parse_tolerance_mm(
        (!args.stitch_tolerance.trim().is_empty()).then_some(args.stitch_tolerance.as_str()),
    )?;
    let stitch_def = StitchDefinition::from_recipe(StitchRecipe {
        version: 1,
        surfaces: vec![body_key, mirrored_key],
        maintain_as_surface: true,
        maximum_tolerance_mm: tol_mm,
        show_edge_conditions: false,
        show_near_tangent: false,
    })
    .map_err(|e| wire_err("symmetry.realize stitch", e))?;
    let stitch_name = format!("SymmetryStitch{}", doc.features().features().len() + 1);
    let stitch_id = doc.append_feature(
        &stitch_name,
        PartFeatureDefinition::Stitch(Box::new(stitch_def)),
    )?;
    let evaluated_stitch = eval.evaluate(doc)?;
    let stitch_detail = build_feature_detail(stitch_id, &stitch_name, "stitch", &evaluated_stitch);
    let stitch_outputs = build_feature_outputs(stitch_id, &evaluated_stitch);
    encode_json(&SymmetryRealizeResult {
        mirror_feature: mirror_detail,
        stitch_feature: Some(Box::new(stitch_detail)),
        outputs: stitch_outputs,
    })
}

fn resolve_mirror_source_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &SymmetryRealizeArgs,
    active: &SymmetryState,
) -> Result<Vec<u8>, DomainError> {
    let explicit = args
        .target_body_keys
        .as_deref()
        .filter(|list| !list.is_empty())
        .or_else(|| {
            active
                .target_body_keys
                .as_deref()
                .filter(|list| !list.is_empty())
        });
    if let Some(keys) = explicit {
        return decode_hex_key(&keys[0]);
    }
    let evaluated = eval.evaluate(doc)?;
    for (_, solid) in evaluated.evaluation().ordered_body_slots() {
        if let Ok((raw, _)) = body_key_and_topo(solid, &evaluated, "symmetry.realize") {
            return Ok(raw.to_vec());
        }
    }
    Err(wire_err("symmetry.realize", "at least one body to mirror"))
}

fn normalize_plane_ref(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        "origin/plane/xz".into()
    } else {
        trimmed.to_ascii_lowercase()
    }
}

fn resolve_plane_frame(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    plane_ref: &str,
) -> Result<([f64; 3], [f64; 3]), DomainError> {
    match plane_ref {
        "origin/plane/xy" | "xy" => return Ok(([0.0; 3], [0.0, 0.0, 1.0])),
        "origin/plane/xz" | "xz" => return Ok(([0.0; 3], [0.0, 1.0, 0.0])),
        "origin/plane/yz" | "yz" => return Ok(([0.0; 3], [1.0, 0.0, 0.0])),
        _ => {}
    }
    let id_str = plane_ref.strip_prefix("plane/").ok_or_else(|| {
        wire_err(
            "workPlaneRef",
            format!("origin/plane/{{xy,xz,yz}} or plane/<id>, got {plane_ref:?}"),
        )
    })?;
    let id = id_str.parse::<u64>().map(FeatureId).map_err(|_| {
        wire_err(
            "workPlaneRef",
            format!("numeric plane id, got {plane_ref:?}"),
        )
    })?;
    let evaluated = eval.evaluate(doc)?;
    let datum = evaluated
        .datum_plane(id)
        .map_err(|e| wire_err("workPlaneRef", e))?;
    Ok((datum.recipe().origin, datum.normal()))
}

fn parse_continuity(raw: &str) -> Result<&'static str, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "g1" => Ok("g1"),
        "none" | "g0" => Ok("none"),
        "g2" => Ok("g2"),
        other => Err(wire_err(
            "centerlineContinuity",
            format!("none|g1|g2, got {other:?}"),
        )),
    }
}

fn build_feature_detail(
    id: FeatureId,
    name: &str,
    kind: &str,
    evaluated: &EvaluatedPart,
) -> FeatureDetail {
    FeatureDetail {
        feature_info: FeatureInfo {
            id: id.0,
            name: name.into(),
            kind: kind.into(),
            suppressed: false,
            health: evaluated.feature_health_summary(id),
        },
        ..FeatureDetail::default()
    }
}

fn build_feature_outputs(id: FeatureId, evaluated: &EvaluatedPart) -> FeatureOutputs {
    let scope = evaluated.scope();
    let guid = evaluated.document_guid();
    for (index, ((fid, _), solid)) in evaluated.evaluation().ordered_body_slots().enumerate() {
        if fid == id {
            let body_key = solid
                .body_reference_key(scope, guid)
                .map(hex_key)
                .unwrap_or_default();
            let face_keys = solid
                .face_reference_keys(scope, guid)
                .ok()
                .map(|list| list.into_iter().map(|k| hex_key(&k)).collect());
            let edge_keys = solid
                .edge_reference_keys(scope, guid)
                .ok()
                .map(|list| list.into_iter().map(|k| hex_key(&k)).collect());
            return FeatureOutputs {
                body_index: Some(Box::new(index as i64)),
                body_key,
                face_keys,
                edge_keys,
                ..FeatureOutputs::default()
            };
        }
    }
    FeatureOutputs::default()
}

fn decode_json<T: for<'de> Deserialize<'de>>(subject: &str, raw: &str) -> Result<T, DomainError> {
    serde_json::from_str(raw).map_err(|e| wire_err(subject, e))
}

fn encode_json<T: Serialize>(value: &T) -> Result<String, DomainError> {
    serde_json::to_string(value).map_err(|e| wire_err("wire encode", e))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkinWireArgs {
    #[serde(default)]
    name: Option<String>,
    sections: Vec<NurbsCurve3D>,
    #[serde(default)]
    options: Option<SkinOptions>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PrimitiveWireArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    shape: String,
    #[serde(default)]
    origin: Option<[f64; 3]>,
    #[serde(default)]
    u_axis: Option<[f64; 3]>,
    #[serde(default)]
    v_axis: Option<[f64; 3]>,
    #[serde(default)]
    width: Option<f64>,
    #[serde(default)]
    height: Option<f64>,
    #[serde(default)]
    degree: Option<usize>,
    #[serde(default)]
    spans: Option<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CvSculptWireArgs {
    #[serde(default)]
    name: Option<String>,
    base_surface: NurbsSurfacePatch,
    offsets: Vec<CvSculptOffset>,
}
