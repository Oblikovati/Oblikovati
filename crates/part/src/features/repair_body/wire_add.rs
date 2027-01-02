// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Repair Bodies.
//!
//! The engine can also turn or detach one face, but it finds the face by its position in the
//! body. An earlier feature can change that position, thus these operations have no argument.
use crate::{
    feature::repair_bodies::{
        RepairBodiesDefinition, RepairBodiesRecipe, RepairBodyOperation as Operation,
        RepairBodyStatus,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        feature_args::{named_arg, positive_length, require_unused, sole_solid_key},
        selection::find_body_by_key,
        spec::prelude::*,
    },
};

const SUBJECT: &str = "repair bodies";
const OPERATIONS: &[&str] = &["heal", "stitch", "reverseNormals"];

pub(crate) const ARGS: ArgTable = ArgTable {
    choice: &[("operation", OPERATIONS)],
    ..ArgTable::of(fields_of::<featureargs::RepairBodies>)
};

/// A tenth of the smallest gap between two edges that a user can see.
pub(super) const DEFAULT_TOLERANCE_CM: f64 = 0.001; // tol:sewing

/// Repair one body with one operation.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let recipe = RepairBodiesRecipe {
        version: 1,
        source_body: body(doc, eval, v)?,
        source_name: "Body".into(),
        operations: vec![operation(doc, v)?],
        status: RepairBodyStatus::default(),
    };
    let repair = RepairBodiesDefinition::from_recipe(recipe);
    let repair = repair.map_err(|cause| wire_err(SUBJECT, cause))?;
    let definition = PartFeatureDefinition::RepairBodies(Box::new(repair));
    Ok((json_name(v, "RepairBodies"), definition))
}

fn operation(doc: &PartDocument, v: &Value) -> Result<Operation, DomainError> {
    let names: Vec<_> = OPERATIONS.iter().map(|name| (*name, *name)).collect();
    let operation = named_arg(v, "operation", &names, SUBJECT)?;
    if operation != "stitch" {
        require_unused(v, &["tolerance"], SUBJECT)?;
    }
    match operation {
        "stitch" => Ok(Operation::StitchBody {
            tolerance_cm: tolerance(doc, v)?,
            result_name: "Body".into(),
        }),
        "reverseNormals" => Ok(Operation::ReverseNormalLump),
        _ => Ok(Operation::HealErrors {
            allowable_change_cm: DEFAULT_TOLERANCE_CM,
        }),
    }
}

fn tolerance(doc: &PartDocument, v: &Value) -> Result<f64, DomainError> {
    if v.get("tolerance").is_none_or(Value::is_null) {
        return Ok(DEFAULT_TOLERANCE_CM);
    }
    let tolerance = positive_length(doc, v, "tolerance", SUBJECT)?;
    let tolerance = tolerance.resolve(doc.parameters());
    tolerance.map_err(|cause| wire_err(format!("{SUBJECT} tolerance"), cause))
}

fn body(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<Vec<u8>, DomainError> {
    let Some(raw) = v.get("bodyKey").filter(|raw| !raw.is_null()) else {
        return sole_solid_key(doc, eval, SUBJECT);
    };
    let subject = format!("{SUBJECT} bodyKey");
    let key = decode_wire_ref(raw.as_str().unwrap_or_default(), &subject)?;
    find_body_by_key(&eval.evaluate(doc)?, &key, &subject)?;
    Ok(key)
}
