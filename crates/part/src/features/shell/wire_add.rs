// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Shell.
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        part::PartFeatureDefinition,
        shell::{ShellDefinition, ShellDirection, ShellFaceThickness, ShellOptions, ShellType},
    },
    features::{
        feature_args::{contract_args, named_arg, positive_length},
        selection::{BodySelection, face_selection},
        shell::SHELL_TYPE,
        wire_helpers::{dto::decode_wire_ref, dto::decode_wire_refs, json_name, wire_err},
    },
};
use oblikovati_api::wire::featureargs::{self, Shell};
use oblikovati_foundation::DomainError;
use serde_json::Value;

fn build_shell_def(
    doc: &PartDocument,
    part: &crate::EvaluatedPart,
    args: &Shell,
    v: &Value,
) -> Result<ShellDefinition, DomainError> {
    let thickness = positive_length(doc, v, "thickness", "shell")?;
    let raw = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
    let removed = face_selection(part, raw, args.faces_geom.as_deref(), "shell")?;
    let walls = face_thicknesses(doc, part, v, &removed)?;
    ShellDefinition::new_with_options(
        removed.body,
        removed.keys,
        thickness,
        direction(&args.direction)?,
        walls,
        shell_options(v)?,
    )
    .map_err(|cause| wire_err("shell", cause))
}

/// Make a Shell from its contract arguments.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Shell = contract_args(v, featureargs::KIND_SHELL)?;
    let part = eval.evaluate(doc)?;
    let def = build_shell_def(doc, &part, &args, v)?;
    Ok((
        json_name(v, "Shell"),
        PartFeatureDefinition::Shell(Box::new(def)),
    ))
}

fn shell_options(v: &Value) -> Result<ShellOptions, DomainError> {
    const NAMES: &[(&str, ShellType)] =
        &[("sharp", ShellType::Sharp), ("rounded", ShellType::Rounded)];
    Ok(ShellOptions {
        shell_type: named_arg(v, SHELL_TYPE, NAMES, "shell")?,
        ..Default::default()
    })
}

fn direction(text: &str) -> Result<ShellDirection, DomainError> {
    match text.trim() {
        "" | "inside" => Ok(ShellDirection::Inside),
        "outside" => Ok(ShellDirection::Outside),
        "both" => Ok(ShellDirection::Both),
        other => Err(wire_err(
            format!("shell direction {other:?}"),
            "inside, outside, or both",
        )),
    }
}

/// Read the faces that stay and have their own wall thickness (#1864).
fn face_thicknesses(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
    removed: &BodySelection,
) -> Result<Vec<ShellFaceThickness>, DomainError> {
    v["faceThicknesses"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, item)| parse_face_thickness(doc, part, item, i, removed))
        .collect()
}

fn parse_face_thickness(
    doc: &PartDocument,
    part: &EvaluatedPart,
    item: &Value,
    index: usize,
    removed: &BodySelection,
) -> Result<ShellFaceThickness, DomainError> {
    let subject = format!("shell faceThicknesses[{index}]");
    let face = decode_wire_ref(item["faceRef"].as_str().unwrap_or_default(), &subject)?;
    let owner = face_selection(part, vec![face.clone()], None, &subject)?;
    if owner.body != removed.body || removed.keys.contains(&face) {
        let msg = "a face of the same body that the shell does not remove";
        return Err(wire_err(format!("{subject} faceRef"), msg));
    }
    let thickness = positive_length(doc, item, "thickness", &subject)?;
    Ok(ShellFaceThickness { face, thickness })
}
