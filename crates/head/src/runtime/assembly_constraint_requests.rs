// SPDX-License-Identifier: GPL-2.0-only
//! Pure wire-request builders for the declarative Assembly Constraint panel (#4302).

use super::assembly_panels_helpers::{spec_choice, spec_scalar_cm, spec_scalar_deg};
use oblikovati_api::wire::{
    AddAngleArgs, AddFlushArgs, AddInsertArgs, AddMateArgs, AddTangentArgs, ConstraintGeomRef,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT, METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
};
use oblikovati_command_core::PropertyPanelSpec;
use serde::Serialize;

/// Wire method, serialized payload, and success message for one constraint commit.
pub(super) type ConstraintRequest = (&'static str, serde_json::Value, &'static str);

/// Build the constraint request selected by the panel's `type` choice and `offset` quantity.
pub(super) fn constraint_request(
    spec: &PropertyPanelSpec,
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
) -> Result<ConstraintRequest, String> {
    let kind = spec_choice(spec, "type", "Mate");
    if kind == "Angle" {
        // The panel shows degrees, and the API reads radians (#4380).
        let angle = spec_scalar_deg(spec, "offset")?.to_radians();
        return angle_request(a, b, angle);
    }
    linear_constraint_request(&kind, a, b, spec_scalar_cm(spec, "offset")?)
}

fn request<T: Serialize>(
    method: &'static str,
    args: &T,
    msg: &'static str,
) -> Result<ConstraintRequest, String> {
    serde_json::to_value(args)
        .map(|payload| (method, payload, msg))
        .map_err(|e| format!("{method}: expected serializable constraint args, got error {e}"))
}

fn angle_request(
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
    angle: f64,
) -> Result<ConstraintRequest, String> {
    let args = AddAngleArgs {
        a,
        b,
        angle,
        solution: "directed".into(),
        ..AddAngleArgs::default()
    };
    let method = METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE;
    request(method, &args, "Placed Angle constraint")
}

/// Build the request for a non-angular (`Mate`, `Flush`, `Tangent`, `Insert`) constraint.
pub(super) fn linear_constraint_request(
    kind: &str,
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
    offset: f64,
) -> Result<ConstraintRequest, String> {
    match kind {
        "Flush" => flush_request(a, b, offset),
        "Tangent" => tangent_request(a, b),
        "Insert" => insert_request(a, b, offset),
        _ => mate_request(a, b, offset),
    }
}

fn flush_request(
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
    offset: f64,
) -> Result<ConstraintRequest, String> {
    let args = AddFlushArgs { a, b, offset };
    let method = METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH;
    request(method, &args, "Placed Flush constraint")
}

fn tangent_request(
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
) -> Result<ConstraintRequest, String> {
    let args = AddTangentArgs {
        a,
        b,
        inside: false,
    };
    let method = METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT;
    request(method, &args, "Placed Tangent constraint")
}

fn insert_request(
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
    offset: f64,
) -> Result<ConstraintRequest, String> {
    let args = AddInsertArgs {
        a,
        b,
        offset,
        aligned: false,
    };
    let method = METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT;
    request(method, &args, "Placed Insert constraint")
}

fn mate_request(
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
    offset: f64,
) -> Result<ConstraintRequest, String> {
    let args = AddMateArgs {
        a,
        b,
        offset,
        solution: "opposed".into(),
    };
    let method = METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE;
    request(method, &args, "Placed Mate constraint")
}
