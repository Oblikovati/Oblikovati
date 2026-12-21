// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.DirectEdit` (alias `"DE"`) (#3918).

mod edit;

use self::edit::apply_edit;
use crate::{
    feature::direct_edit::{
        DirectEditCoordinateMode, DirectEditDefinition, DirectEditOperation,
        DirectEditOperationKind, DirectEditScaleMode, DirectEditSelectionFilter,
    },
    features::{
        spec::prelude::*,
        wire_helpers::{
            dto::{json_selector_str, resolve_body_selector},
            json_opt_angle_rad, json_opt_length_cm,
        },
    },
};

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "body",
        label: "Body / Faces",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Operation",
        options: &["Move", "Size", "Scale", "Rotate", "Delete"],
        default_selected: "Scale",
        radio: true,
    },
    FieldBlueprint::Quantity {
        id: "value",
        label: "Value",
        dimension: Dimension::Unitless,
        default_expr: "1.1",
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "direct_edit",
    title: "Direct Edit",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.DirectEdit",
    label: "Direct Edit",
    alias: "DE",
    primary_word: "DIRECTEDIT",
    aliases: &["DIRECT"],
    syntax: "DIRECTEDIT (body) [Move|Size|Scale|Rotate|Delete] <value>",
    prompt: "Select solid or faces for direct edit operation",
    options: &["Move", "Size", "Scale", "Rotate", "Delete"],
    button_style: LARGE_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: Some("value"),
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
});

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: featureargs::DirectEdit = deserialize_dto(v, featureargs::KIND_DIRECT_EDIT)?;
    let faces = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
    let body = resolve_direct_edit_body(doc, eval, v, &faces)?;
    let kind = parse_operation(doc, v, &args, faces)?;
    let op = DirectEditOperation {
        name: format!("{}1", kind.mode().label()),
        kind,
    };
    let def = DirectEditDefinition::new(body, vec![op]).map_err(|e| wire_err("directEdit", e))?;
    Ok((
        json_name(v, "Direct"),
        PartFeatureDefinition::DirectEdit(Box::new(def)),
    ))
}

fn resolve_direct_edit_body(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    faces: &[Vec<u8>],
) -> Result<Vec<u8>, DomainError> {
    if let Some(first) = faces.first() {
        let evaluated = eval.evaluate(doc)?;
        return owner_body_for_face(&evaluated, first, "faceRefs");
    }
    if let Some(raw) = json_selector_str(v, "body")? {
        let evaluated = eval.evaluate(doc)?;
        return resolve_body_selector(&evaluated, raw, "body");
    }
    resolve_solid_target_body(doc, eval, v, "directEdit body")
}

fn parse_operation(
    doc: &PartDocument,
    v: &Value,
    args: &featureargs::DirectEdit,
    faces: Vec<Vec<u8>>,
) -> Result<DirectEditOperationKind, DomainError> {
    let op_name = if !args.operation.trim().is_empty() {
        args.operation.as_str()
    } else {
        v.get("mode").and_then(Value::as_str).unwrap_or("")
    };
    match op_name.trim().to_ascii_lowercase().as_str() {
        "" | "scale" => parse_scale_from_wire(doc, v, args.scale),
        "move" => parse_move_op(doc, v, args, faces),
        "size" => parse_size_op(doc, v, args, faces),
        "rotate" => parse_rotate_op(doc, v, args, faces),
        "delete" => Ok(DirectEditOperationKind::Delete { faces }),
        other => Err(wire_err(
            format!("directEdit operation {other:?}"),
            "scale, move, size, rotate, or delete",
        )),
    }
}

fn parse_scale_from_wire(
    doc: &PartDocument,
    v: &Value,
    raw_scale: f64,
) -> Result<DirectEditOperationKind, DomainError> {
    let Some(raw_val) = v.get("value").filter(|x| !x.is_null()) else {
        return parse_scale_op(raw_scale);
    };
    let val = eval_scale_value(doc, raw_val)?;
    if !val.is_finite() || val <= 0.0 {
        return Err(wire_err(
            format!("directEdit value {raw_val}"),
            "positive finite scale factor",
        ));
    }
    parse_scale_op(val)
}

fn eval_scale_value(doc: &PartDocument, raw_val: &Value) -> Result<f64, DomainError> {
    if let Some(n) = raw_val.as_f64() {
        return Ok(n);
    }
    let text = raw_val.as_str().map(str::trim).ok_or_else(|| {
        wire_err(
            format!("directEdit value {raw_val}"),
            "positive finite number or unitless expression",
        )
    })?;
    let qty = doc
        .parameters()
        .evaluate_expression(text)
        .map_err(|e| wire_err(format!("directEdit value {raw_val}"), e))?;
    if qty.dimension != Dimension::Unitless {
        return Err(wire_err(
            format!("directEdit value {raw_val}"),
            format!("unitless scale factor, got {:?}", qty.dimension),
        ));
    }
    Ok(qty.value)
}

fn parse_size_op(
    doc: &PartDocument,
    v: &Value,
    args: &featureargs::DirectEdit,
    faces: Vec<Vec<u8>>,
) -> Result<DirectEditOperationKind, DomainError> {
    let offset = if args.distance.trim().is_empty()
        && let Some(val) = json_opt_length_cm(doc, v, "value")?
    {
        val
    } else {
        eval_length_expr_cm(doc, &args.distance, "distance", 0.2)?
    };
    Ok(DirectEditOperationKind::Size { faces, offset })
}

fn parse_scale_op(raw_scale: f64) -> Result<DirectEditOperationKind, DomainError> {
    let uniform = if raw_scale == 0.0 {
        1.1
    } else if raw_scale.is_finite() && raw_scale > 0.0 {
        raw_scale
    } else {
        return Err(wire_err("directEdit scale", "positive finite scale factor"));
    };
    Ok(DirectEditOperationKind::Scale {
        mode: DirectEditScaleMode::Uniform,
        uniform,
        factors: [uniform, uniform, uniform],
    })
}

fn parse_move_op(
    doc: &PartDocument,
    v: &Value,
    args: &featureargs::DirectEdit,
    faces: Vec<Vec<u8>>,
) -> Result<DirectEditOperationKind, DomainError> {
    let translation = resolve_move_translation(doc, v, args)?;
    let filter = selection_filter(&faces);
    Ok(DirectEditOperationKind::Move {
        filter,
        faces,
        translation,
    })
}

fn resolve_move_translation(
    doc: &PartDocument,
    v: &Value,
    args: &featureargs::DirectEdit,
) -> Result<[f64; 3], DomainError> {
    if let Some(raw) = args.translation.as_deref().filter(|v| !v.is_empty()) {
        return vec3_from(Some(raw), [1.0, 0.0, 0.0]);
    }
    if let Some(dir_raw) = args.direction.as_deref().filter(|v| !v.is_empty()) {
        return scale_direction_translation(doc, dir_raw, &args.distance);
    }
    if let Some(dist) = json_opt_length_cm(doc, v, "value")? {
        return Ok([dist, 0.0, 0.0]);
    }
    Ok([1.0, 0.0, 0.0])
}

fn scale_direction_translation(
    doc: &PartDocument,
    dir_raw: &[f64],
    distance_expr: &str,
) -> Result<[f64; 3], DomainError> {
    let dir = vec3_from(Some(dir_raw), [1.0, 0.0, 0.0])?;
    let dist = eval_length_expr_cm(doc, distance_expr, "distance", 1.0)?;
    let len = crate::vec3::norm(dir);
    if len <= crate::tolerances::DIRECTION_TOL {
        return Err(wire_err(
            "directEdit direction",
            "non-zero direction vector",
        ));
    }
    Ok([
        dir[0] / len * dist,
        dir[1] / len * dist,
        dir[2] / len * dist,
    ])
}

fn parse_rotate_op(
    doc: &PartDocument,
    v: &Value,
    args: &featureargs::DirectEdit,
    faces: Vec<Vec<u8>>,
) -> Result<DirectEditOperationKind, DomainError> {
    let angle_deg = if args.angle.trim().is_empty()
        && let Some(rad) = json_opt_angle_rad(doc, v, "value")?
    {
        rad.to_degrees()
    } else {
        eval_angle_expr_rad(doc, &args.angle, "angle", 15.0)?.to_degrees()
    };
    let origin = vec3_from(args.axis_point.as_deref(), [0.0, 0.0, 0.0])?;
    let axis = vec3_from(args.axis_dir.as_deref(), [0.0, 0.0, 1.0])?;
    let filter = selection_filter(&faces);
    Ok(DirectEditOperationKind::Rotate {
        filter,
        faces,
        coordinate: DirectEditCoordinateMode::World,
        origin,
        axis,
        angle_deg,
    })
}

pub(super) fn selection_filter(faces: &[Vec<u8>]) -> DirectEditSelectionFilter {
    if faces.is_empty() {
        DirectEditSelectionFilter::Solids
    } else {
        DirectEditSelectionFilter::Faces
    }
}

fn primary_scalar(kind: &DirectEditOperationKind) -> (&'static str, &'static str, f64) {
    match kind {
        DirectEditOperationKind::Scale { uniform, .. } => ("Scale Factor", "", *uniform),
        DirectEditOperationKind::Move { translation, .. } => ("Move X", "cm", translation[0]),
        DirectEditOperationKind::Size { offset, .. } => ("Offset", "cm", *offset),
        DirectEditOperationKind::Rotate { angle_deg, .. } => ("Angle", "deg", *angle_deg),
        DirectEditOperationKind::Delete { faces } => ("Deleted Faces", "", faces.len() as f64),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::DirectEdit(d) = def else {
        return InitialPanelValues::new();
    };
    let Some(first) = d.operations().first() else {
        return InitialPanelValues::new();
    };
    let (_, unit, value) = primary_scalar(&first.kind);
    let body_tag = format!("body:{}", d.body_source().0);
    panel_map([
        ("body", sel_val(vec![body_tag])),
        ("mode", PanelValue::Choice(first.kind.mode().label().into())),
        ("value", expr_val(value, unit)),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::DirectEdit(d) = def else {
        return Vec::new();
    };
    let Some(first) = d.operations().first() else {
        return Vec::new();
    };
    let (label, unit, value) = primary_scalar(&first.kind);
    vec![scalar(0, label, unit, value)]
}
