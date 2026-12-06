// SPDX-License-Identifier: GPL-2.0-only
//! Backward-compatible decoder for legacy `model.workPlanes` (`WorkPlaneProgramRecipe` v1..v88)
//! in `.opd` fixtures, mapping cleanly into [`PartFeatureGraph`].

use crate::graph::{
    BooleanOp, ChamferRecipe, DeleteBodyRecipe, ExtendedFeatureKind, ExtendedFeatureRecipe,
    ExtrudeRecipe, FilletRecipe, HoleRecipe, LoftRecipe, MoveBodyRecipe, PartFeatureGraph,
    PartFeatureNode, PartFeatureRecipe, RevolveRecipe, ScalarExpr, ShellRecipe, SweepRecipe,
    WorkAxisRecipe, WorkPlaneRecipe, WorkPointRecipe,
};
use oblikovati_foundation::{FeatureId, ParameterId, SketchId};
use oblikovati_storage::PackageCodecError;
use serde_yaml_ng::Value;

/// Decode a legacy `model.workPlanes` YAML section into a [`PartFeatureGraph`] and high-water mark.
pub(super) fn decode_legacy_work_planes(
    section: &Value,
) -> Result<(PartFeatureGraph, u64), PackageCodecError> {
    let high_water = section
        .get("featureHighWater")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let Some(recipe) = section.get("recipe") else {
        return Ok((PartFeatureGraph::default(), high_water));
    };
    let mut graph = PartFeatureGraph::default();
    if let Some(items) = recipe.get("features").and_then(Value::as_sequence) {
        for item in items {
            let node = decode_legacy_feature_node(item)?;
            graph
                .add_feature(node)
                .map_err(|e| codec_err(&format!("legacy workPlanes feature: {e}")))?;
        }
    }
    if let Some(cut) = recipe.get("end_of_part").and_then(Value::as_u64) {
        graph
            .set_end_of_part(Some(cut as usize))
            .map_err(|e| codec_err(&format!("legacy end_of_part: {e}")))?;
    }
    Ok((graph, high_water))
}

fn decode_legacy_feature_node(item: &Value) -> Result<PartFeatureNode, PackageCodecError> {
    let raw_id = item
        .get("id")
        .and_then(Value::as_u64)
        .ok_or_else(|| codec_err("legacy feature missing numeric id"))?;
    let id = FeatureId::new(raw_id).map_err(|e| codec_err(&e.to_string()))?;
    let name = item
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Feature")
        .to_owned();
    let def_wrapper = item
        .get("definition")
        .ok_or_else(|| codec_err("legacy feature missing definition"))?;
    let version = def_wrapper
        .get("version")
        .and_then(Value::as_u64)
        .unwrap_or(1) as u32;
    let inner = def_wrapper.get("definition").unwrap_or(def_wrapper);
    let recipe = decode_tagged_definition(inner, version, item)?;
    let mut node = PartFeatureNode::new(id, name, recipe);
    apply_legacy_metadata(&mut node, item);
    Ok(node)
}

fn apply_legacy_metadata(node: &mut PartFeatureNode, item: &Value) {
    let suppressed = item
        .get("suppressed")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let visible = item.get("visible").and_then(Value::as_bool).unwrap_or(true);
    let construction = item
        .get("construction")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let flipped = item
        .get("normal_flipped")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    node.set_suppressed(suppressed);
    node.set_metadata(visible, construction, flipped);
    if let Some(scalars) = item.get("owned_scalars").and_then(Value::as_sequence) {
        let ids = scalars
            .iter()
            .filter_map(|s| s.get("parameter").and_then(Value::as_u64))
            .filter_map(|raw| ParameterId::new(raw).ok())
            .collect();
        node.set_owned_scalars(ids);
    }
}

fn decode_tagged_definition(
    value: &Value,
    version: u32,
    node_item: &Value,
) -> Result<PartFeatureRecipe, PackageCodecError> {
    let Value::Tagged(tagged) = value else {
        return Ok(PartFeatureRecipe::Extended(preserve_extended(
            "Untagged", version, value, node_item,
        )));
    };
    let tag = tagged.tag.to_string();
    let tag = tag.trim_start_matches('!');
    let body = &tagged.value;
    match tag {
        "SketchPrism" => decode_sketch_prism(body),
        "Fixed" => decode_fixed_plane(body),
        "Offset" => decode_offset_plane(body),
        "Axis" => decode_axis(body),
        "Point" => decode_point(body),
        "Fillet" | "Chamfer" | "Hole" | "Shell" | "MoveBody" | "DeleteBody" => {
            decode_modify_tag(tag, body, version, node_item)
        }
        "SketchRevolve" | "SketchSweep" | "SketchLoft" => {
            decode_sketched_tag(tag, body, version, node_item)
        }
        _ => Ok(PartFeatureRecipe::Extended(preserve_extended(
            tag, version, body, node_item,
        ))),
    }
}

fn decode_sketch_prism(body: &Value) -> Result<PartFeatureRecipe, PackageCodecError> {
    let raw_sketch = body
        .get("sketch")
        .and_then(Value::as_u64)
        .ok_or_else(|| codec_err("SketchPrism missing sketch id"))?;
    let sketch_id = SketchId::new(raw_sketch).map_err(|e| codec_err(&e.to_string()))?;
    let distance = decode_prism_displacement(body.get("displacement"));
    let symmetric = body
        .get("symmetric")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let operation = decode_boolean_op(body.get("operation"));
    Ok(PartFeatureRecipe::Extrude(ExtrudeRecipe {
        sketch_id,
        distance,
        symmetric,
        taper_angle_rad: None,
        operation,
        target_body: None,
    }))
}

fn decode_prism_displacement(val: Option<&Value>) -> ScalarExpr {
    let Some(seq) = val.and_then(Value::as_sequence) else {
        return ScalarExpr::Constant(1.0);
    };
    let Some(last) = seq.get(2) else {
        return ScalarExpr::Constant(1.0);
    };
    decode_scalar_expr(last)
}

fn decode_scalar_expr(val: &Value) -> ScalarExpr {
    if let Value::Tagged(tagged) = val {
        let tag = tagged.tag.to_string();
        if tag.trim_start_matches('!') == "Parameter"
            && let Some(raw) = tagged.value.as_u64()
            && let Ok(pid) = ParameterId::new(raw)
        {
            return ScalarExpr::Parameter(pid);
        }
        if let Some(num) = tagged.value.as_f64() {
            return ScalarExpr::Constant(num);
        }
    }
    ScalarExpr::Constant(val.as_f64().unwrap_or(1.0))
}

fn decode_boolean_op(val: Option<&Value>) -> BooleanOp {
    match val.and_then(Value::as_str).unwrap_or("NewBody") {
        "Join" | "join" => BooleanOp::Join,
        "Cut" | "cut" => BooleanOp::Cut,
        "Intersect" | "intersect" => BooleanOp::Intersect,
        _ => BooleanOp::NewBody,
    }
}

fn decode_fixed_plane(body: &Value) -> Result<PartFeatureRecipe, PackageCodecError> {
    let origin = decode_vec3(body.get("origin"), [0.0, 0.0, 0.0]);
    let x_axis = decode_vec3(body.get("x_axis"), [1.0, 0.0, 0.0]);
    let y_axis = decode_vec3(body.get("y_axis"), [0.0, 1.0, 0.0]);
    Ok(PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::Fixed {
        origin,
        x_axis,
        y_axis,
    }))
}

fn decode_offset_plane(body: &Value) -> Result<PartFeatureRecipe, PackageCodecError> {
    let distance = body
        .get("distance")
        .map_or(ScalarExpr::Constant(1.0), decode_scalar_expr);
    let base_plane = match body.get("base") {
        Some(Value::Tagged(t)) => t.value.as_u64().and_then(|raw| FeatureId::new(raw).ok()),
        _ => None,
    };
    Ok(PartFeatureRecipe::WorkPlane(WorkPlaneRecipe::Offset {
        base_plane,
        base_origin: [0.0, 0.0, 0.0],
        base_normal: [0.0, 0.0, 1.0],
        distance,
    }))
}

fn decode_axis(body: &Value) -> Result<PartFeatureRecipe, PackageCodecError> {
    let origin = decode_vec3(body.get("origin"), [0.0, 0.0, 0.0]);
    let direction = decode_vec3(body.get("direction"), [0.0, 0.0, 1.0]);
    Ok(PartFeatureRecipe::WorkAxis(WorkAxisRecipe::Line {
        origin,
        direction,
    }))
}

fn decode_point(body: &Value) -> Result<PartFeatureRecipe, PackageCodecError> {
    let seq = body.as_sequence();
    let c0 = seq
        .and_then(|s| s.first())
        .map_or(ScalarExpr::Constant(0.0), decode_scalar_expr);
    let c1 = seq
        .and_then(|s| s.get(1))
        .map_or(ScalarExpr::Constant(0.0), decode_scalar_expr);
    let c2 = seq
        .and_then(|s| s.get(2))
        .map_or(ScalarExpr::Constant(0.0), decode_scalar_expr);
    Ok(PartFeatureRecipe::WorkPoint(WorkPointRecipe::Coordinates(
        [c0, c1, c2],
    )))
}

fn decode_modify_tag(
    tag: &str,
    body: &Value,
    version: u32,
    node_item: &Value,
) -> Result<PartFeatureRecipe, PackageCodecError> {
    let Some(target) = first_read_feature(node_item) else {
        return Ok(PartFeatureRecipe::Extended(preserve_extended(
            tag, version, body, node_item,
        )));
    };
    let recipe = match tag {
        "Fillet" => PartFeatureRecipe::Fillet(FilletRecipe {
            target_body: target,
            edge_keys: Vec::new(),
            radius: body
                .get("radius")
                .map_or(ScalarExpr::Constant(0.1), decode_scalar_expr),
        }),
        "Chamfer" => PartFeatureRecipe::Chamfer(ChamferRecipe {
            target_body: target,
            edge_keys: Vec::new(),
            distance: body
                .get("distance")
                .map_or(ScalarExpr::Constant(0.1), decode_scalar_expr),
        }),
        "Hole" => PartFeatureRecipe::Hole(HoleRecipe {
            target_body: target,
            face_key: None,
            center: [0.0, 0.0, 0.0],
            direction: [0.0, 0.0, -1.0],
            diameter: body
                .get("diameter")
                .map_or(ScalarExpr::Constant(0.5), decode_scalar_expr),
            depth: body
                .get("depth")
                .map_or(ScalarExpr::Constant(1.0), decode_scalar_expr),
            counterbore_diameter: None,
            counterbore_depth: None,
        }),
        "Shell" => PartFeatureRecipe::Shell(ShellRecipe {
            target_body: target,
            removed_face_keys: Vec::new(),
            thickness: body
                .get("thickness")
                .map_or(ScalarExpr::Constant(0.1), decode_scalar_expr),
        }),
        "MoveBody" => PartFeatureRecipe::MoveBody(MoveBodyRecipe {
            target_body: target,
            translation: [ScalarExpr::Constant(0.0); 3],
            rotation_axis: None,
        }),
        _ => PartFeatureRecipe::DeleteBody(DeleteBodyRecipe {
            target_body: target,
        }),
    };
    Ok(recipe)
}

fn decode_sketched_tag(
    tag: &str,
    body: &Value,
    version: u32,
    node_item: &Value,
) -> Result<PartFeatureRecipe, PackageCodecError> {
    let Some(sketch_id) = first_read_sketch(node_item) else {
        return Ok(PartFeatureRecipe::Extended(preserve_extended(
            tag, version, body, node_item,
        )));
    };
    let recipe = match tag {
        "SketchRevolve" => PartFeatureRecipe::Revolve(RevolveRecipe {
            sketch_id,
            axis_origin: [0.0, 0.0, 0.0],
            axis_direction: [0.0, 1.0, 0.0],
            angle_rad: ScalarExpr::Constant(std::f64::consts::TAU),
            operation: BooleanOp::NewBody,
            target_body: None,
        }),
        "SketchSweep" => PartFeatureRecipe::Sweep(SweepRecipe {
            profile_sketch_id: sketch_id,
            path_points: vec![[0.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            operation: BooleanOp::NewBody,
            target_body: None,
        }),
        _ => PartFeatureRecipe::Loft(LoftRecipe {
            section_sketches: vec![sketch_id],
            solid: true,
            ruled: false,
            operation: BooleanOp::NewBody,
            target_body: None,
        }),
    };
    Ok(recipe)
}

fn preserve_extended(
    tag: &str,
    version: u32,
    body: &Value,
    node_item: &Value,
) -> ExtendedFeatureRecipe {
    let raw_payload = serde_json::to_value(body).unwrap_or(serde_json::Value::Null);
    let (sketches, features, params) = extract_legacy_reads(node_item);
    ExtendedFeatureRecipe {
        kind: classify_extended_kind(tag),
        legacy_version: version,
        legacy_tag: tag.to_owned(),
        raw_payload,
        referenced_sketches: sketches,
        referenced_features: features,
        referenced_parameters: params,
    }
}

fn classify_extended_kind(tag: &str) -> ExtendedFeatureKind {
    match tag {
        "SketchCoil" => ExtendedFeatureKind::Coil,
        "SketchEmboss" => ExtendedFeatureKind::Emboss,
        "SketchRib" => ExtendedFeatureKind::Rib,
        "SketchDecal" => ExtendedFeatureKind::Decal,
        "DerivedPart" => ExtendedFeatureKind::DerivedPart,
        "ImportedModel" => ExtendedFeatureKind::ImportedModel,
        "Unwrap" => ExtendedFeatureKind::Unwrap,
        "Slot" => ExtendedFeatureKind::Slot,
        "CopyObject" => ExtendedFeatureKind::CopyObject,
        "DirectEdit" => ExtendedFeatureKind::DirectEdit,
        "Thread" => ExtendedFeatureKind::Thread,
        "DeleteFace" => ExtendedFeatureKind::DeleteFace,
        "ReplaceFace" => ExtendedFeatureKind::ReplaceFace,
        "Stitch" => ExtendedFeatureKind::Stitch,
        "Sculpt" => ExtendedFeatureKind::Sculpt,
        "SurfaceTrim" => ExtendedFeatureKind::SurfaceTrim,
        "Mark" => ExtendedFeatureKind::Mark,
        "Finish" => ExtendedFeatureKind::Finish,
        "IMate" => ExtendedFeatureKind::IMate,
        "ExtendSurface" => ExtendedFeatureKind::ExtendSurface,
        "BoundaryPatch" => ExtendedFeatureKind::BoundaryPatch,
        "RuledSurface" => ExtendedFeatureKind::RuledSurface,
        "FitMeshFace" => ExtendedFeatureKind::FitMeshFace,
        "BendPart" => ExtendedFeatureKind::BendPart,
        "Freeform" => ExtendedFeatureKind::Freeform,
        "NonParametricBase" => ExtendedFeatureKind::NonParametricBase,
        "Surfacing" => ExtendedFeatureKind::Surfacing,
        "RepairBodies" => ExtendedFeatureKind::RepairBodies,
        "Simplify" => ExtendedFeatureKind::Simplify,
        "SketchDrivenPattern" => ExtendedFeatureKind::SketchDrivenPattern,
        _ => ExtendedFeatureKind::Ucs,
    }
}

fn extract_legacy_reads(node_item: &Value) -> (Vec<SketchId>, Vec<FeatureId>, Vec<ParameterId>) {
    let (mut sk, mut ft, mut pr) = (Vec::new(), Vec::new(), Vec::new());
    let Some(keys) = node_item
        .get("definition_reads")
        .and_then(|r| r.get("keys"))
        .and_then(Value::as_sequence)
    else {
        return (sk, ft, pr);
    };
    for key in keys {
        if let Value::Tagged(t) = key
            && let Some(raw) = t.value.as_u64()
        {
            match t.tag.to_string().trim_start_matches('!') {
                "Sketch" => {
                    if let Ok(id) = SketchId::new(raw) {
                        sk.push(id);
                    }
                }
                "Feature" => {
                    if let Ok(id) = FeatureId::new(raw) {
                        ft.push(id);
                    }
                }
                "Parameter" => {
                    if let Ok(id) = ParameterId::new(raw) {
                        pr.push(id);
                    }
                }
                _ => {}
            }
        }
    }
    (sk, ft, pr)
}

fn first_read_feature(node_item: &Value) -> Option<FeatureId> {
    extract_legacy_reads(node_item).1.into_iter().next()
}

fn first_read_sketch(node_item: &Value) -> Option<SketchId> {
    extract_legacy_reads(node_item).0.into_iter().next()
}

fn decode_vec3(val: Option<&Value>, fallback: [f64; 3]) -> [f64; 3] {
    let Some(seq) = val.and_then(Value::as_sequence) else {
        return fallback;
    };
    [
        seq.first().and_then(Value::as_f64).unwrap_or(fallback[0]),
        seq.get(1).and_then(Value::as_f64).unwrap_or(fallback[1]),
        seq.get(2).and_then(Value::as_f64).unwrap_or(fallback[2]),
    ]
}

fn codec_err(msg: &str) -> PackageCodecError {
    PackageCodecError::new(msg)
}
