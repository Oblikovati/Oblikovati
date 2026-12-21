// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.DirectEdit` (alias `"DE"`) (#3918).

use crate::{
    feature::direct_edit::{
        DirectEditCoordinateMode, DirectEditDefinition, DirectEditOperation,
        DirectEditOperationKind, DirectEditScaleMode, DirectEditSelectionFilter,
    },
    features::spec::prelude::*,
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
    let kind = parse_operation(doc, &args, faces)?;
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
    resolve_solid_target_body(doc, eval, v, "directEdit body")
}

fn parse_operation(
    doc: &PartDocument,
    args: &featureargs::DirectEdit,
    faces: Vec<Vec<u8>>,
) -> Result<DirectEditOperationKind, DomainError> {
    match args.operation.trim().to_ascii_lowercase().as_str() {
        "" | "scale" => parse_scale_op(args.scale),
        "move" => parse_move_op(doc, args, faces),
        "size" => Ok(DirectEditOperationKind::Size {
            faces,
            offset: eval_length_expr_cm(doc, &args.distance, "distance", 0.2)?,
        }),
        "rotate" => parse_rotate_op(doc, args, faces),
        "delete" => Ok(DirectEditOperationKind::Delete { faces }),
        other => Err(wire_err(
            format!("directEdit operation {other:?}"),
            "scale, move, size, rotate, or delete",
        )),
    }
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
    args: &featureargs::DirectEdit,
    faces: Vec<Vec<u8>>,
) -> Result<DirectEditOperationKind, DomainError> {
    let translation = resolve_move_translation(doc, args)?;
    let filter = selection_filter(&faces);
    Ok(DirectEditOperationKind::Move {
        filter,
        faces,
        translation,
    })
}

fn resolve_move_translation(
    doc: &PartDocument,
    args: &featureargs::DirectEdit,
) -> Result<[f64; 3], DomainError> {
    if let Some(raw) = args.translation.as_deref().filter(|v| !v.is_empty()) {
        return vec3_from(Some(raw), [1.0, 0.0, 0.0]);
    }
    if let Some(dir_raw) = args.direction.as_deref().filter(|v| !v.is_empty()) {
        return scale_direction_translation(doc, dir_raw, &args.distance);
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
    args: &featureargs::DirectEdit,
    faces: Vec<Vec<u8>>,
) -> Result<DirectEditOperationKind, DomainError> {
    let angle_deg = eval_angle_expr_rad(doc, &args.angle, "angle", 15.0)?.to_degrees();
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

fn selection_filter(faces: &[Vec<u8>]) -> DirectEditSelectionFilter {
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
    panel_map([
        ("body", sel_val(vec!["body:direct".into()])),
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

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::DirectEdit(d) = def else {
        return Err(wire_err("edit directEdit", "DirectEdit definition"));
    };
    let mut recipe = d.recipe();
    let first = recipe
        .operations
        .first_mut()
        .ok_or_else(|| wire_err("edit directEdit", "at least one sub-operation"))?;
    apply_direct_edit_patch(first, req)?;
    let updated =
        DirectEditDefinition::from_recipe(recipe).map_err(|e| wire_err("edit directEdit", e))?;
    Ok(PartFeatureDefinition::DirectEdit(Box::new(updated)))
}

fn apply_direct_edit_patch(
    op: &mut DirectEditOperation,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let args = req.args.0.as_ref();
    let mode_arg = args.and_then(|v| v.get("mode")).and_then(Value::as_str);
    let val = scalar_f64_at(req, 0);
    if mode_arg.is_none() && val.is_none() {
        let got = format!("edit directEdit scalars={:?} args={args:?}", req.scalars);
        return Err(wire_err(got, "scalar 0 or mode arg"));
    }
    let switched = mode_arg.is_some_and(|m| !op.kind.mode().label().eq_ignore_ascii_case(m));
    if let Some(mode) = mode_arg {
        switch_direct_edit_mode(op, mode, val)?;
    }
    if !switched && let Some(v) = val {
        apply_scalar_to_op(&mut op.kind, v);
    }
    Ok(())
}

fn switch_direct_edit_mode(
    op: &mut DirectEditOperation,
    mode: &str,
    val: Option<f64>,
) -> Result<(), DomainError> {
    if op.kind.mode().label().eq_ignore_ascii_case(mode) {
        return Ok(());
    }
    let faces = direct_edit_faces(&op.kind);
    op.kind = build_switched_op(mode, faces, val)?;
    op.name = format!("{}1", op.kind.mode().label());
    Ok(())
}

fn direct_edit_faces(kind: &DirectEditOperationKind) -> Vec<Vec<u8>> {
    match kind {
        DirectEditOperationKind::Move { faces, .. }
        | DirectEditOperationKind::Size { faces, .. }
        | DirectEditOperationKind::Rotate { faces, .. }
        | DirectEditOperationKind::Delete { faces } => faces.clone(),
        DirectEditOperationKind::Scale { .. } => Vec::new(),
    }
}

fn build_switched_op(
    mode: &str,
    faces: Vec<Vec<u8>>,
    val: Option<f64>,
) -> Result<DirectEditOperationKind, DomainError> {
    let filter = selection_filter(&faces);
    let lower = mode.trim().to_ascii_lowercase();
    match lower.as_str() {
        "move" => Ok(DirectEditOperationKind::Move {
            filter,
            faces,
            translation: [val.unwrap_or(1.0), 0.0, 0.0],
        }),
        "size" => Ok(DirectEditOperationKind::Size {
            faces,
            offset: val.unwrap_or(0.2),
        }),
        "scale" => parse_scale_op(val.filter(|&v| v > 0.0).unwrap_or(1.1)),
        "rotate" => Ok(default_rotate_op(filter, faces, val.unwrap_or(15.0))),
        "delete" => Ok(DirectEditOperationKind::Delete { faces }),
        other => Err(wire_err(
            format!("edit directEdit mode {other:?}"),
            "Move, Size, Scale, Rotate, or Delete",
        )),
    }
}

fn default_rotate_op(
    filter: DirectEditSelectionFilter,
    faces: Vec<Vec<u8>>,
    angle_deg: f64,
) -> DirectEditOperationKind {
    DirectEditOperationKind::Rotate {
        filter,
        faces,
        coordinate: DirectEditCoordinateMode::World,
        origin: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        angle_deg,
    }
}

fn apply_scalar_to_op(kind: &mut DirectEditOperationKind, val: f64) {
    match kind {
        DirectEditOperationKind::Scale {
            uniform, factors, ..
        } => {
            *uniform = val;
            *factors = [val, val, val];
        }
        DirectEditOperationKind::Move { translation, .. } => translation[0] = val,
        DirectEditOperationKind::Size { offset, .. } => *offset = val,
        DirectEditOperationKind::Rotate { angle_deg, .. } => *angle_deg = val,
        DirectEditOperationKind::Delete { .. } => {}
    }
}
