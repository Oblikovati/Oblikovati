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
    let body = resolve_body_key(doc, eval, v)?;
    let kind = parse_operation(doc, v)?;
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

fn parse_operation(doc: &PartDocument, v: &Value) -> Result<DirectEditOperationKind, DomainError> {
    let mode = v.get("mode").and_then(Value::as_str).unwrap_or("scale");
    let faces = decode_ref_keys(v, "faceKeys", "faceRefs")?;
    match mode.trim().to_ascii_lowercase().as_str() {
        "scale" => parse_scale_op(v),
        "move" => parse_move_op(v, faces),
        "size" => Ok(DirectEditOperationKind::Size {
            faces,
            offset: json_length_cm(doc, v, "offset", 0.2)?,
        }),
        "rotate" => parse_rotate_op(doc, v, faces),
        "delete" => Ok(DirectEditOperationKind::Delete { faces }),
        other => Err(wire_err(
            format!("directEdit mode {other:?}"),
            "scale, move, size, rotate, or delete",
        )),
    }
}

fn parse_scale_op(v: &Value) -> Result<DirectEditOperationKind, DomainError> {
    let uniform = v
        .get("factor")
        .and_then(Value::as_f64)
        .filter(|val| val.is_finite() && *val > 0.0)
        .unwrap_or(1.1);
    Ok(DirectEditOperationKind::Scale {
        mode: DirectEditScaleMode::Uniform,
        uniform,
        factors: [uniform, uniform, uniform],
    })
}

fn parse_move_op(v: &Value, faces: Vec<Vec<u8>>) -> Result<DirectEditOperationKind, DomainError> {
    let raw = v
        .get("translation")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(Value::as_f64).collect::<Vec<_>>());
    let translation = vec3_from(raw.as_deref(), [1.0, 0.0, 0.0])?;
    let filter = if faces.is_empty() {
        DirectEditSelectionFilter::Solids
    } else {
        DirectEditSelectionFilter::Faces
    };
    Ok(DirectEditOperationKind::Move {
        filter,
        faces,
        translation,
    })
}

fn parse_rotate_op(
    doc: &PartDocument,
    v: &Value,
    faces: Vec<Vec<u8>>,
) -> Result<DirectEditOperationKind, DomainError> {
    let angle_deg = json_angle_rad(doc, v, "angleDeg", 15.0)?.to_degrees();
    let filter = if faces.is_empty() {
        DirectEditSelectionFilter::Solids
    } else {
        DirectEditSelectionFilter::Faces
    };
    Ok(DirectEditOperationKind::Rotate {
        filter,
        faces,
        coordinate: DirectEditCoordinateMode::World,
        origin: [0.0, 0.0, 0.0],
        axis: [0.0, 0.0, 1.0],
        angle_deg,
    })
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
    let val = first_scalar_f64(req)?;
    let mut recipe = d.recipe();
    let first = recipe
        .operations
        .first_mut()
        .ok_or_else(|| wire_err("edit directEdit", "at least one sub-operation"))?;
    apply_scalar_to_op(&mut first.kind, val)?;
    let updated =
        DirectEditDefinition::from_recipe(recipe).map_err(|e| wire_err("edit directEdit", e))?;
    Ok(PartFeatureDefinition::DirectEdit(Box::new(updated)))
}

fn apply_scalar_to_op(kind: &mut DirectEditOperationKind, val: f64) -> Result<(), DomainError> {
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
        DirectEditOperationKind::Delete { .. } => {
            return Err(wire_err(
                "edit directEdit delete",
                "scalar edit requires move, size, scale, or rotate",
            ));
        }
    }
    Ok(())
}
