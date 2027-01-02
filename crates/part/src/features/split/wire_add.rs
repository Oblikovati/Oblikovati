// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of `splitSolid` and `split`.
//!
//! The host adds two arguments to the contract: `workPlaneRef` (`plane/4`, `origin/plane/xy`)
//! names a plane as the mirror does, and `split` accepts the cutting tool of `splitSolid`.
use super::parse_keep_side;
use crate::{
    feature::split::{
        SplitDefinition, SplitKeepSide, SplitMode, SplitRecipe, SplitTarget, SplitTool,
    },
    features::{
        feature_args::{index_arg, require_unused},
        selection::{BodySelection, face_selection},
        spec::prelude::*,
        wire_helpers::sketch_at_index,
    },
};
use oblikovati_sketch::SketchEntityId;

type Added = Result<(String, PartFeatureDefinition), DomainError>;

fn solid_split_target(
    kind: &str,
    body: Vec<u8>,
    keep_side: SplitKeepSide,
) -> Result<SplitTarget, DomainError> {
    match kind.trim() {
        "" | "splitSolid" => Ok(SplitTarget::Solid { body }),
        "trimSolid" if keep_side == SplitKeepSide::Both => Err(wire_err(
            "splitSolid keep",
            "positive or negative for trimSolid",
        )),
        "trimSolid" => Ok(SplitTarget::Solid { body }),
        "splitFace" => Ok(SplitTarget::AllFaces { body }),
        other => Err(wire_err(
            format!("splitSolid type {other:?}"),
            "splitSolid, trimSolid, or splitFace",
        )),
    }
}

/// Cut a solid, or all of its faces.
pub(crate) fn wire_add_solid(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Added {
    let args: featureargs::SplitSolid = deserialize_dto(v, featureargs::KIND_SPLIT_SOLID)?;
    let body = resolve_solid_target_body(doc, eval, v, "splitSolid body")?;
    let keep_side = parse_keep_side(&args.keep)?;
    let target = solid_split_target(&args.type_, body, keep_side)?;
    split(doc, v, target, keep_side)
}

/// Cut only the given faces.
pub(crate) fn wire_add_faces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Added {
    let args: featureargs::Split = deserialize_dto(v, featureargs::KIND_SPLIT)?;
    let tools = ["workPlaneIndex", "workPlaneRef", "tool"];
    if !tools.iter().any(|key| v.get(*key).is_some()) {
        // The engine has no split of faces along their own intersections.
        return Err(wire_err("split tool", format!("one of {tools:?}")));
    }
    let faces = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
    let part = eval.evaluate(doc)?;
    let BodySelection { body, keys: faces } = face_selection(&part, faces, None, "split")?;
    let target = SplitTarget::Faces { body, faces };
    split(doc, v, target, SplitKeepSide::Both)
}

fn split(doc: &PartDocument, v: &Value, target: SplitTarget, keep_side: SplitKeepSide) -> Added {
    let recipe = SplitRecipe {
        version: 1,
        mode: match target {
            SplitTarget::Solid { .. } => SplitMode::Solid,
            _ => SplitMode::Faces,
        },
        tool: cutting_tool(doc, v)?,
        target,
        keep_side,
    };
    let def = SplitDefinition::from_recipe(recipe).map_err(|cause| wire_err("split", cause))?;
    let def = PartFeatureDefinition::Split(Box::new(def));
    Ok((json_name(v, "Split"), def))
}

fn cutting_tool(doc: &PartDocument, v: &Value) -> Result<SplitTool, DomainError> {
    require_unused(v, &["toolIndex"], "split")?;
    match v.get("tool").and_then(Value::as_str).unwrap_or_default() {
        "" | "workPlane" => cutting_plane(doc, v),
        // The engine cuts with one curve, so `profileIndex` is the number of a sketch entity.
        "path" => Ok(SplitTool::SketchCurve {
            sketch: sketch_at_index(doc, index_arg(v, "sketchIndex")?)?,
            entity: SketchEntityId(index_arg(v, "profileIndex")?),
        }),
        other => Err(wire_err(
            format!("split tool {other:?}"),
            "workPlane or path",
        )),
    }
}

fn cutting_plane(doc: &PartDocument, v: &Value) -> Result<SplitTool, DomainError> {
    let Some(plane) = v.get("workPlaneRef").and_then(Value::as_str) else {
        let index = index_arg(v, "workPlaneIndex")?;
        let index = i64::try_from(index).map_err(|cause| wire_err("workPlaneIndex", cause))?;
        return plane_at_index(doc, index).map(split_plane);
    };
    resolve_origin_or_work_plane(doc, plane, "workPlaneRef").map(split_plane)
}

fn split_plane(plane: ResolvedPlaneRef) -> SplitTool {
    match plane {
        ResolvedPlaneRef::Origin(plane) => SplitTool::OriginPlane(plane),
        ResolvedPlaneRef::WorkPlane(id) => SplitTool::WorkPlane(id),
    }
}
