// SPDX-License-Identifier: GPL-2.0-only
//! Wire argument parsers for Wave 1 unified surfacing features (`cvSculpt`,
//! `convertFreeformToNurbs`, `surfaceFromSubdiv`), `parameterExpressions` extraction,
//! and `features.edit` support for `Surfacing` features (#4248, #4249, #4251, #4253, #4261).

use super::parse_refs::{refs_bag, resolve_first_surface};
use super::wire_refs::{WireSurfaceRef, into_surface_refs};
use oblikovati_api::{Error, wire::EditFeatureArgs};
use oblikovati_model::{
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            CvSculptOffset, SubdEdgeCrease, SurfacingFeatureDefinition, SurfacingGeometryRef,
            SurfacingInputRefs, SurfacingOperation, apply_parameter_expressions,
            freeform_to_subd_cage,
        },
    },
    history::DocumentSnapshot,
    surfacing::primary_surfaces::NurbsSurfacePatch,
};
use serde::Deserialize;
use std::collections::BTreeMap;

fn default_subd_levels() -> usize {
    2
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireCvSculptArgs {
    #[serde(default)]
    pub base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub face_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub offsets: Vec<CvSculptOffset>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WireConvertFreeformArgs {
    #[serde(default)]
    pub freeform_feature: Option<String>,
    #[serde(default)]
    pub source_feature: Option<String>,
    #[serde(default)]
    pub feature: Option<String>,
    #[serde(default)]
    pub body_refs: Vec<WireSurfaceRef>,
    #[serde(default)]
    pub vertices: Vec<[f64; 3]>,
    #[serde(default)]
    pub faces: Vec<Vec<usize>>,
    #[serde(default = "default_subd_levels")]
    pub subdiv_levels: usize,
    #[serde(default)]
    pub edge_creases: Vec<SubdEdgeCrease>,
    #[serde(default)]
    pub vertex_creases: BTreeMap<usize, f64>,
    #[serde(default)]
    pub name: Option<String>,
}

/// Pop optional `parameterExpressions` map from a raw JSON arguments object before strict struct decoding.
pub(super) fn extract_parameter_expressions(
    raw: &mut serde_json::Value,
) -> Result<BTreeMap<String, String>, Error> {
    let Some(obj) = raw.as_object_mut() else {
        return Ok(BTreeMap::new());
    };
    let Some(val) = obj.remove("parameterExpressions") else {
        return Ok(BTreeMap::new());
    };
    if val.is_null() {
        return Ok(BTreeMap::new());
    }
    serde_json::from_value(val).map_err(|cause| {
        Error(format!(
            "parameterExpressions: expected string map: {cause}"
        ))
    })
}

/// Parse `cvSculpt` (`SurfaceDirectEdit`) wire arguments into a `SurfacingOperation::CvSculpt`.
pub(super) fn parse_cv_sculpt(
    snapshot: &DocumentSnapshot,
    args: WireCvSculptArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    let body_refs = into_surface_refs(args.body_refs);
    let face_refs = into_surface_refs(args.face_refs);
    let base_surface = resolve_first_surface(
        snapshot,
        args.base_surface,
        &body_refs,
        &face_refs,
        "cvSculpt",
    )?;
    let refs = refs_bag(Vec::new(), body_refs, face_refs);
    Ok((
        SurfacingOperation::CvSculpt {
            base_surface,
            offsets: args.offsets,
        },
        refs,
        args.name,
    ))
}

/// Parse `convertFreeformToNurbs` / `surfaceFromSubdiv` wire arguments by converting an existing
/// `Freeform` feature's cage (or inline SubD cage) into a first-class multi-patch NURBS `SurfaceBody`.
pub(super) fn parse_convert_freeform_to_nurbs(
    snapshot: &DocumentSnapshot,
    args: WireConvertFreeformArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    if !args.vertices.is_empty() && !args.faces.is_empty() {
        return Ok((
            SurfacingOperation::SubdSurface {
                vertices: args.vertices,
                faces: args.faces,
                subdiv_levels: args.subdiv_levels,
                edge_creases: args.edge_creases,
                vertex_creases: args.vertex_creases,
            },
            SurfacingInputRefs::default(),
            args.name,
        ));
    }
    let body_refs = into_surface_refs(args.body_refs);
    let feature_name = args
        .freeform_feature
        .or(args.source_feature)
        .or(args.feature)
        .or_else(|| {
            body_refs.first().and_then(|r| match r {
                SurfacingGeometryRef::SurfaceBody { feature, .. } => Some(feature.clone()),
                _ => None,
            })
        })
        .ok_or_else(|| {
            Error(
                "convertFreeformToNurbs: provide freeformFeature (or bodyRefs / vertices+faces)"
                    .into(),
            )
        })?;
    let record = snapshot
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == feature_name)
        .ok_or_else(|| {
            Error(format!(
                "convertFreeformToNurbs: feature {feature_name:?} not found in document"
            ))
        })?;
    let PartFeatureDefinition::Freeform(def) = record.definition() else {
        return Err(Error(format!(
            "convertFreeformToNurbs: feature {feature_name:?} is not a Freeform feature"
        )));
    };
    let cage = freeform_to_subd_cage(snapshot, def).map_err(Error)?;
    let refs = SurfacingInputRefs {
        body_refs: vec![SurfacingGeometryRef::SurfaceBody {
            feature: record.name().to_string(),
            feature_id: Some(record.id()),
            face_index: 0,
            reference_key: None,
        }],
        ..Default::default()
    };
    Ok((
        SurfacingOperation::SubdSurface {
            vertices: cage.vertices,
            faces: cage.faces,
            subdiv_levels: args.subdiv_levels,
            edge_creases: args.edge_creases,
            vertex_creases: args.vertex_creases,
        },
        refs,
        args.name,
    ))
}

/// Edit a first-class `Surfacing` feature's scalar parameter expressions (or `CvSculpt` normal offsets)
/// via `features.edit`.
pub(crate) fn apply_surfacing_feature_edit(
    snapshot: &mut DocumentSnapshot,
    request: &EditFeatureArgs,
) -> Result<(), Error> {
    let fid = FeatureId(request.id);
    let feature = snapshot
        .work_geometry
        .get(fid)
        .map_err(|e| Error(e.to_string()))?;
    let PartFeatureDefinition::Surfacing(def) = feature.definition() else {
        return Err(Error(format!(
            "features.edit id {}: expected a surfacing feature",
            request.id
        )));
    };
    let mut recipe = def.recipe();
    let edits = request.scalars.as_deref().unwrap_or_default();
    if edits.is_empty() {
        return Err(Error(format!(
            "features.edit id {}: expected at least one scalar edit",
            request.id
        )));
    }
    let scale = snapshot.parameters.units().working_scale();
    for edit in edits {
        let trimmed = edit.value.trim();
        if trimmed.is_empty() {
            return Err(Error(format!(
                "features.edit id {} scalar[{}]: expected non-empty expression",
                request.id, edit.index
            )));
        }
        if let Some((key, expr)) = trimmed.split_once('=') {
            recipe
                .input_refs
                .parameter_expressions
                .insert(key.trim().to_string(), expr.trim().to_string());
        } else if let SurfacingOperation::CvSculpt {
            ref mut offsets, ..
        } = recipe.operation
        {
            let idx = usize::try_from(edit.index).map_err(|_| {
                Error(format!(
                    "features.edit id {} cvSculpt scalar index {}: expected non-negative",
                    request.id, edit.index
                ))
            })?;
            let count = offsets.len();
            let off = offsets.get_mut(idx).ok_or_else(|| {
                Error(format!(
                    "features.edit id {} cvSculpt offset index {idx} out of range 0..{count}",
                    request.id,
                ))
            })?;
            let qty = snapshot
                .parameters
                .evaluate_expression(trimmed)
                .map_err(|e| Error(format!("features.edit id {}: {e}", request.id)))?;
            off.delta_uvn[2] = qty.value * scale;
        } else {
            let key = default_primary_param_key(&recipe.operation);
            recipe
                .input_refs
                .parameter_expressions
                .insert(key.to_string(), trimmed.to_string());
        }
    }
    if !recipe.input_refs.parameter_expressions.is_empty() {
        apply_parameter_expressions(
            &mut recipe.operation,
            &recipe.input_refs.parameter_expressions,
            &snapshot.parameters,
        )
        .map_err(Error)?;
    }
    recipe.input_refs.bind_ids(snapshot);
    let updated = SurfacingFeatureDefinition::new_with_refs(recipe.operation, recipe.input_refs)
        .map_err(Error)?;
    snapshot
        .edit_surfacing_feature(fid, updated)
        .map_err(|e| Error(e.to_string()))
}

fn default_primary_param_key(op: &SurfacingOperation) -> &'static str {
    match op {
        SurfacingOperation::Skin { .. }
        | SurfacingOperation::Rail { .. }
        | SurfacingOperation::Square { .. }
        | SurfacingOperation::FreeformBlend { .. } => "crown",
        SurfacingOperation::SurfaceFillet { .. }
        | SurfacingOperation::PrimitiveCylinder { .. }
        | SurfacingOperation::PrimitiveSphere { .. } => "radius",
        SurfacingOperation::SurfaceOffset { .. } | SurfacingOperation::ExtendSurface { .. } => {
            "distance"
        }
        SurfacingOperation::Flange { .. } => "length",
        SurfacingOperation::Revolve { .. } => "angle",
        SurfacingOperation::FairSurface { .. } => "smoothingFactor",
        SurfacingOperation::DeformSurface { .. } => "magnitude",
        _ => "distance",
    }
}
