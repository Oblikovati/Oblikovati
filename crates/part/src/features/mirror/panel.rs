// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Mirror panel.
use super::wire_parse::format_custom_mirror_plane;
use crate::{
    document::PartDocument,
    feature::{
        mirror::{
            MirrorComputeMethod as Method, MirrorMode, MirrorOriginPlane, MirrorPlaneRef,
            MirrorRecipe, MirrorSolidOperation,
        },
        part::PartFeatureDefinition,
    },
    features::{
        field::NEW_SOLID,
        panel_input::{PanelInput, PanelRequest},
        panel_values::{body_values, choice_value, feature_values},
        pattern_args::HOST_OPTIONS,
        spec::{InitialPanelValues, panel_map, sel_val},
    },
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use oblikovati_api::wire::featureargs;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};
use serde_json::json;

fn fill_body_mirror(
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
    operation: &str,
    remove_original: bool,
) -> Result<(), DomainError> {
    let keys: Vec<_> = input
        .bodies("sources")?
        .iter()
        .map(|k| STANDARD.encode(k))
        .collect();
    args["bodyKeys"] = json!(keys);
    args["operation"] = json!(operation);
    args["removeOriginal"] = json!(remove_original);
    args["includedSurfaceKeys"] = json!(input.body_keys(super::SURFACES)?);
    Ok(())
}

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mode = input.choice_as("mode", &[("Features", "features"), ("Solid", "body")])?;
    let operation = input.choice_as("operation", &[(NEW_SOLID, "newBody"), ("Join", "join")])?;
    let remove_original = input.toggle("remove_original")?;
    let mut args = json!({ "mode": mode, "workPlaneRef": input.work_plane_ref("mirror_plane")? });
    input.not_applicable(&["creation_method"]);
    if mode == "body" {
        fill_body_mirror(input, &mut args, operation, remove_original)?;
        return Ok(PanelRequest::feature(featureargs::KIND_MIRROR, args));
    }
    fill_feature_mirror(input, &mut args, operation, remove_original)?;
    Ok(PanelRequest::feature(featureargs::KIND_MIRROR, args))
}

fn fill_feature_mirror(
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
    operation: &str,
    remove_original: bool,
) -> Result<(), DomainError> {
    input.not_applicable(&[super::SURFACES]);
    if operation == "join" {
        return Err(input.refuse("operation", "New Solid for a mirror of features"));
    }
    if remove_original {
        return Err(input.refuse("remove_original", "off for a mirror of features"));
    }
    args["sourceFeatureIds"] = input.source_features("sources")?;
    args[HOST_OPTIONS] = json!(MirrorOptions {
        compute_method: compute_method(input)?
    });
    Ok(())
}

fn compute_method(input: &mut PanelInput<'_>) -> Result<Method, DomainError> {
    let choice = input.choice("creation_method")?;
    let methods = [Method::Optimized, Method::Identical, Method::Adjust];
    let found = methods.into_iter().find(|method| method.label() == choice);
    found.ok_or_else(|| input.refuse("creation_method", "Optimized, Identical, or Adjust"))
}

/// The option that the contract has no name for; the recipe stores it in this form.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct MirrorOptions {
    pub(super) compute_method: Method,
}

/// The mode of a new panel. The user selects features in the browser, as for a pattern.
pub(super) const FIRST_MODE: &str = "Features";

/// A mirror of features cannot use a solid, and a mirror of a solid cannot use a feature. Thus
/// another mode starts with no sources; the plane stays, because both modes use it.
pub(crate) fn leave_other_sources(
    command: &str,
    field: &str,
    value: &PanelValue,
    values: &mut InitialPanelValues,
) {
    let first = PanelValue::Choice(FIRST_MODE.into());
    let is_mode = command == super::SPEC.meta.command_id && field == "mode";
    // A new panel has no value for a choice that the user did not change yet.
    if is_mode && values.get(field).unwrap_or(&first) != value {
        for field in ["sources", super::SURFACES] {
            values.insert(field.into(), PanelValue::Selection(Vec::new()));
        }
    }
}

pub(super) fn hydrate_edit(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Mirror(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let (mode, operation) = mirror_labels(r.mode, r.solid_operation);
    let sources = match r.mode {
        MirrorMode::Features => feature_values(&r.sources),
        MirrorMode::Solid => body_values(r.target_body.iter().chain(&r.additional_target_bodies)),
    };
    panel_map([
        ("sources", sources),
        ("mirror_plane", sel_val(vec![mirror_plane_tag(r)])),
        ("mode", choice_value(mode)),
        ("operation", choice_value(operation)),
        ("remove_original", PanelValue::Toggle(r.remove_original)),
        ("creation_method", choice_value(r.compute_method.label())),
        (super::SURFACES, feature_values(&r.included_surfaces)),
    ])
}

fn mirror_plane_tag(r: &MirrorRecipe) -> String {
    match r.plane_ref {
        Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Xy)) => "origin/plane/xy".into(),
        Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Xz)) => "origin/plane/xz".into(),
        Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Yz)) => "origin/plane/yz".into(),
        Some(MirrorPlaneRef::WorkPlane(id)) => format!("plane/{}", id.0),
        Some(MirrorPlaneRef::Custom { origin, normal }) => {
            format_custom_mirror_plane(origin, normal)
        }
        None => format_custom_mirror_plane(r.origin, r.normal),
    }
}

fn mirror_labels(mode: MirrorMode, op: MirrorSolidOperation) -> (&'static str, &'static str) {
    let m = if mode == MirrorMode::Features {
        "Features"
    } else {
        "Solid"
    };
    let o = if op == MirrorSolidOperation::Join {
        "Join"
    } else {
        NEW_SOLID
    };
    (m, o)
}
