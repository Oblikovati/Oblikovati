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

/// Make a Shell from its contract arguments.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Shell = contract_args(v, featureargs::KIND_SHELL)?;
    let thickness = positive_length(doc, v, "thickness", "shell")?;
    let direction = direction(&args.direction)?;
    let part = eval.evaluate(doc)?;
    let removed = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
    let removed = face_selection(&part, removed, args.faces_geom.as_deref(), "shell")?;
    let walls = face_thicknesses(doc, &part, v, &removed)?;
    let BodySelection { body, keys } = removed;
    let names = [("sharp", ShellType::Sharp), ("rounded", ShellType::Rounded)];
    let options = ShellOptions {
        shell_type: named_arg(v, SHELL_TYPE, &names, "shell")?,
        ..ShellOptions::default()
    };
    let def = ShellDefinition::new_with_options(body, keys, thickness, direction, walls, options);
    let def = def.map_err(|cause| wire_err("shell", cause))?;
    let name = json_name(v, "Shell");
    Ok((name, PartFeatureDefinition::Shell(Box::new(def))))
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
    let mut walls = Vec::new();
    let items = v["faceThicknesses"].as_array();
    for (index, item) in items.into_iter().flatten().enumerate() {
        let subject = format!("shell faceThicknesses[{index}]");
        let face = item["faceRef"].as_str().unwrap_or_default();
        let face = decode_wire_ref(face, &subject)?;
        let owner = face_selection(part, vec![face.clone()], None, &subject)?;
        if owner.body != removed.body || removed.keys.contains(&face) {
            let expected = "a face of the same body that the shell does not remove";
            return Err(wire_err(format!("{subject} faceRef"), expected));
        }
        let thickness = positive_length(doc, item, "thickness", &subject)?;
        walls.push(ShellFaceThickness { face, thickness });
    }
    Ok(walls)
}
