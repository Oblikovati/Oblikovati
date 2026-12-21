// SPDX-License-Identifier: GPL-2.0-only
//! Edit-patch and unit-aware scalar evaluation helpers for `Modify.DirectEdit`.

use super::selection_filter;
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        direct_edit::{
            DirectEditCoordinateMode, DirectEditDefinition, DirectEditMode, DirectEditOperation,
            DirectEditOperationKind, DirectEditRecipe, DirectEditScaleMode,
            DirectEditSelectionFilter,
        },
        part::PartFeatureDefinition,
    },
    features::wire_helpers::{
        dto::{json_selector_str, resolve_body_selector},
        wire_err,
    },
};
use oblikovati_api::wire::EditFeatureArgs;
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::Value;

pub(super) fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::DirectEdit(d) = def else {
        return Err(wire_err("edit directEdit", "DirectEdit definition"));
    };
    let mut recipe = d.recipe();
    apply_direct_edit_patch(doc, eval, &mut recipe, req)?;
    let updated =
        DirectEditDefinition::from_recipe(recipe).map_err(|e| wire_err("edit directEdit", e))?;
    Ok(PartFeatureDefinition::DirectEdit(Box::new(updated)))
}

fn apply_direct_edit_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut DirectEditRecipe,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let args = req.args.0.as_ref();
    let body_arg = args
        .and_then(|v| json_selector_str(v, "body").transpose())
        .transpose()?;
    let mode_str = args.and_then(|v| v.get("mode")).and_then(Value::as_str);
    let parsed_mode = mode_str.map(parse_edit_mode).transpose()?;
    let first = recipe
        .operations
        .first()
        .ok_or_else(|| wire_err("edit directEdit", "sub-operation"))?;
    let target = parsed_mode.unwrap_or_else(|| first.kind.mode());
    let switched = parsed_mode.is_some_and(|m| m != first.kind.mode());
    let val = parse_scalar_0(doc, req, target, &first.kind, switched, body_arg.is_some())?;
    if body_arg.is_none() && parsed_mode.is_none() && val.is_none() {
        let got = format!("edit directEdit scalars={:?} args={args:?}", req.scalars);
        return Err(wire_err(got, "scalar 0, mode, or body arg"));
    }
    apply_body_and_op(doc, eval, recipe, body_arg, parsed_mode, switched, val)
}

fn apply_body_and_op(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut DirectEditRecipe,
    body_arg: Option<&str>,
    parsed_mode: Option<DirectEditMode>,
    switched: bool,
    val: Option<f64>,
) -> Result<(), DomainError> {
    if let Some(raw_body) = body_arg {
        let ev = eval.evaluate(doc)?;
        recipe.body = resolve_body_selector(&ev, raw_body, "body")?;
    }
    let first = &mut recipe.operations[0];
    if let Some(mode) = parsed_mode {
        switch_direct_edit_mode(first, mode, val)?;
    }
    if !switched && let Some(v) = val {
        apply_scalar_to_op(&mut first.kind, v)?;
    }
    Ok(())
}

fn parse_edit_mode(raw: &str) -> Result<DirectEditMode, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "move" => Ok(DirectEditMode::Move),
        "size" => Ok(DirectEditMode::Size),
        "scale" => Ok(DirectEditMode::Scale),
        "rotate" => Ok(DirectEditMode::Rotate),
        "delete" => Ok(DirectEditMode::Delete),
        _ => Err(wire_err(
            format!("edit directEdit mode {raw:?}"),
            "Move, Size, Scale, Rotate, or Delete",
        )),
    }
}

fn parse_scalar_0(
    doc: &PartDocument,
    req: &EditFeatureArgs,
    target_mode: DirectEditMode,
    current_kind: &DirectEditOperationKind,
    switched: bool,
    has_body_arg: bool,
) -> Result<Option<f64>, DomainError> {
    let Some(entry) = req
        .scalars
        .as_deref()
        .and_then(|s| s.iter().find(|e| e.index == 0))
    else {
        return Ok(None);
    };
    let qty = eval_finite_scalar_expr(doc, &entry.value)?;
    convert_direct_edit_scalar(
        target_mode,
        current_kind,
        switched,
        has_body_arg,
        &entry.value,
        qty,
    )
}

fn eval_finite_scalar_expr(
    doc: &PartDocument,
    raw: &str,
) -> Result<oblikovati_foundation::Quantity, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(wire_err(
            "edit directEdit scalar \"\"",
            "finite numeric expression",
        ));
    }
    let qty = doc
        .parameters()
        .evaluate_expression(trimmed)
        .map_err(|e| wire_err(format!("edit directEdit scalar {raw:?}"), e))?;
    if !qty.value.is_finite() {
        return Err(wire_err(
            format!("edit directEdit scalar {raw:?}"),
            "finite numeric expression",
        ));
    }
    Ok(qty)
}

fn convert_direct_edit_scalar(
    mode: DirectEditMode,
    current_kind: &DirectEditOperationKind,
    switched: bool,
    has_body_arg: bool,
    raw: &str,
    qty: oblikovati_foundation::Quantity,
) -> Result<Option<f64>, DomainError> {
    match mode {
        DirectEditMode::Scale => convert_scale_scalar(raw, qty).map(Some),
        DirectEditMode::Move | DirectEditMode::Size => convert_length_scalar(raw, qty).map(Some),
        DirectEditMode::Rotate => convert_angle_scalar(raw, qty).map(Some),
        DirectEditMode::Delete => {
            check_delete_scalar(current_kind, switched, has_body_arg, raw, qty)
        }
    }
}

fn convert_scale_scalar(
    raw: &str,
    qty: oblikovati_foundation::Quantity,
) -> Result<f64, DomainError> {
    if qty.dimension != Dimension::Unitless || qty.value <= 0.0 {
        return Err(wire_err(
            format!("edit directEdit scale {raw:?}"),
            "positive finite unitless scale factor",
        ));
    }
    Ok(qty.value)
}

fn convert_length_scalar(
    raw: &str,
    qty: oblikovati_foundation::Quantity,
) -> Result<f64, DomainError> {
    match qty.dimension {
        Dimension::Length | Dimension::Unitless => Ok(qty.value),
        other => Err(wire_err(
            format!("edit directEdit scalar {raw:?}"),
            format!("length or unitless quantity, got {other:?}"),
        )),
    }
}

fn convert_angle_scalar(
    raw: &str,
    qty: oblikovati_foundation::Quantity,
) -> Result<f64, DomainError> {
    match qty.dimension {
        Dimension::Angle => Ok(qty.value.to_degrees()),
        Dimension::Unitless => Ok(qty.value),
        other => Err(wire_err(
            format!("edit directEdit scalar {raw:?}"),
            format!("angle or unitless quantity, got {other:?}"),
        )),
    }
}

fn check_delete_scalar(
    current_kind: &DirectEditOperationKind,
    switched: bool,
    has_body_arg: bool,
    raw: &str,
    qty: oblikovati_foundation::Quantity,
) -> Result<Option<f64>, DomainError> {
    if switched {
        return Ok(None);
    }
    let face_count = match current_kind {
        DirectEditOperationKind::Delete { faces } => faces.len() as f64,
        _ => 0.0,
    };
    if has_body_arg
        && qty.dimension == Dimension::Unitless
        && (qty.value - face_count).abs() < crate::tolerances::DIRECTION_TOL
    {
        return Ok(None);
    }
    Err(wire_err(
        format!("edit directEdit scalar {raw:?} on Delete"),
        "Delete has no editable scalar (change mode or body instead)",
    ))
}

fn switch_direct_edit_mode(
    op: &mut DirectEditOperation,
    mode: DirectEditMode,
    val: Option<f64>,
) -> Result<(), DomainError> {
    if op.kind.mode() == mode {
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
    mode: DirectEditMode,
    faces: Vec<Vec<u8>>,
    val: Option<f64>,
) -> Result<DirectEditOperationKind, DomainError> {
    let filter = selection_filter(&faces);
    match mode {
        DirectEditMode::Move => Ok(DirectEditOperationKind::Move {
            filter,
            faces,
            translation: [val.unwrap_or(1.0), 0.0, 0.0],
        }),
        DirectEditMode::Size => Ok(DirectEditOperationKind::Size {
            faces,
            offset: val.unwrap_or(0.2),
        }),
        DirectEditMode::Scale => parse_switched_scale(val),
        DirectEditMode::Rotate => Ok(default_rotate_op(filter, faces, val.unwrap_or(15.0))),
        DirectEditMode::Delete => Ok(DirectEditOperationKind::Delete { faces }),
    }
}

fn parse_switched_scale(val: Option<f64>) -> Result<DirectEditOperationKind, DomainError> {
    let uniform = val.unwrap_or(1.1);
    if !uniform.is_finite() || uniform <= 0.0 {
        return Err(wire_err(
            format!("edit directEdit scale {uniform}"),
            "positive finite scale factor",
        ));
    }
    Ok(DirectEditOperationKind::Scale {
        mode: DirectEditScaleMode::Uniform,
        uniform,
        factors: [uniform, uniform, uniform],
    })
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

fn apply_scalar_to_op(kind: &mut DirectEditOperationKind, val: f64) -> Result<(), DomainError> {
    match kind {
        DirectEditOperationKind::Scale {
            uniform, factors, ..
        } => {
            (*uniform, *factors) = (val, [val, val, val]);
        }
        DirectEditOperationKind::Move { translation, .. } => translation[0] = val,
        DirectEditOperationKind::Size { offset, .. } => *offset = val,
        DirectEditOperationKind::Rotate { angle_deg, .. } => *angle_deg = val,
        DirectEditOperationKind::Delete { .. } => {
            return Err(wire_err(
                format!("edit directEdit scalar {val} on Delete"),
                "Delete has no editable scalar",
            ));
        }
    }
    Ok(())
}
