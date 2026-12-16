// SPDX-License-Identifier: GPL-2.0-only
//! Extended wire handlers for motion, transitional, and custom constraints (#4302).

use crate::{
    document::AssemblyDocument,
    slices::{
        wire::{decode_json, wire_err},
        wire_relations::add_constraint,
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

/// Dispatch mutating extended constraint commands.
pub(super) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE => handle_rotate_rotate(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE => {
            handle_rotate_translate(doc, method, json)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE => {
            handle_translate_translate(doc, method, json)
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL => handle_transitional(doc, method, json),
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM => handle_custom(doc, method, json),
        _ => return None,
    })
}

fn handle_rotate_rotate(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddRotateRotateArgs = decode_json(method, json)?;
    if !a.ratio.is_finite() || a.ratio == 0.0 {
        return Err(wire_err(
            method,
            format!("non-zero finite ratio, got {}", a.ratio),
        ));
    }
    add_constraint(doc, "rotateRotate", "RotateRotate", a.a, a.b, a.ratio, "")
}

fn handle_rotate_translate(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddRotateTranslateArgs = decode_json(method, json)?;
    if !a.distance.is_finite() || a.distance == 0.0 {
        return Err(wire_err(
            method,
            format!("non-zero finite distance, got {}", a.distance),
        ));
    }
    add_constraint(
        doc,
        "rotateTranslate",
        "RotateTranslate",
        a.a,
        a.b,
        a.distance,
        "",
    )
}

fn handle_translate_translate(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddTranslateTranslateArgs = decode_json(method, json)?;
    if !a.ratio.is_finite() || a.ratio == 0.0 {
        return Err(wire_err(
            method,
            format!("non-zero finite ratio, got {}", a.ratio),
        ));
    }
    add_constraint(
        doc,
        "translateTranslate",
        "TranslateTranslate",
        a.a,
        a.b,
        a.ratio,
        "",
    )
}

fn handle_transitional(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddTransitionalArgs = decode_json(method, json)?;
    add_constraint(doc, "transitional", "Transitional", a.a, a.b, 0.0, "")
}

fn handle_custom(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let a: AddCustomArgs = decode_json(method, json)?;
    let kind = a.kind.trim();
    if kind.is_empty() {
        return Err(wire_err(method, "non-empty custom constraint kind"));
    }
    let val = a
        .params
        .as_deref()
        .and_then(|p| p.first())
        .copied()
        .unwrap_or(0.0);
    add_constraint(doc, kind, "Custom", a.a, a.b, val, "")
}
