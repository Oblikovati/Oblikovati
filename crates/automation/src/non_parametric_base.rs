// SPDX-License-Identifier: GPL-2.0-only
//! Promote transient B-Rep bodies or inline definitions into persistent `NonParametricBaseFeature`s (ADR-0044, #4246).

use oblikovati_api::{Error, wire::AddFeatureArgs};
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_model::{
    feature::non_parametric_base::{
        BrepBodyModel, NonParametricBaseDefinition, NonParametricBaseOutputType,
    },
    history::DocumentSnapshot,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::Deserialize;

/// Wire feature kind for `features.add` (matches `Oblikovati.API` `featureargs.KindNonParametricBaseFeature`).
pub const KIND_NON_PARAMETRIC_BASE: &str = "nonParametricBaseFeature";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireNonParametricBaseArgs {
    #[serde(default)]
    body_handle: Option<u64>,
    #[serde(default)]
    definition: Option<serde_json::Value>,
    #[serde(default)]
    output_type: Option<String>,
    #[serde(default)]
    name: Option<String>,
}

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    transient_brep: &TransientBrepRegistry,
    request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let input =
        serde_json::from_value::<WireNonParametricBaseArgs>(request.args.0.unwrap_or_default())
            .map_err(|cause| Error(format!("{KIND_NON_PARAMETRIC_BASE} arguments: {cause}")))?;
    let body_def = resolve_body_definition(&input, transient_brep)?;
    let output_type = match input.output_type.as_deref().map(str::trim) {
        Some(raw) if !raw.is_empty() => NonParametricBaseOutputType::parse(raw).map_err(Error)?,
        _ => NonParametricBaseOutputType::default_for_solid(body_def.solid),
    };
    let definition = NonParametricBaseDefinition::new(body_def, output_type).map_err(Error)?;
    let (document, owner, policy, guid) =
        crate::part_feature_transaction::prepare_certified_part_base(
            files,
            replay,
            KIND_NON_PARAMETRIC_BASE,
        )?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let name = resolve_feature_name(snapshot, input.name.as_deref());
    crate::part_feature_transaction::commit_blend_feature(
        files,
        owner,
        document,
        guid,
        policy,
        "NonParametricBase",
        |snapshot, ids| {
            snapshot
                .create_non_parametric_base(&name, definition, ids)
                .map_err(|cause| Error(cause.to_string()))
        },
    )
}

fn resolve_body_definition(
    input: &WireNonParametricBaseArgs,
    transient_brep: &TransientBrepRegistry,
) -> Result<BrepBodyModel, Error> {
    let handle = input.body_handle.filter(|&h| h > 0);
    match (handle, &input.definition) {
        (Some(_), Some(_)) => Err(Error(
            "nonParametricBaseFeature: set bodyHandle OR definition, not both".into(),
        )),
        (None, None) => Err(Error(
            "nonParametricBaseFeature: expected bodyHandle or definition".into(),
        )),
        (Some(h), None) => transient_brep
            .definition_for_handle(h as i64)
            .cloned()
            .map_err(Error),
        (None, Some(raw)) => {
            if let Ok(wire_def) =
                serde_json::from_value::<oblikovati_api::types::BrepBodyDefinition>(raw.clone())
            {
                Ok(crate::body_queries::brep_wire::brep_body_from_wire(
                    &wire_def,
                ))
            } else {
                serde_json::from_value::<BrepBodyModel>(raw.clone()).map_err(|cause| {
                    Error(format!("{KIND_NON_PARAMETRIC_BASE} definition: {cause}"))
                })
            }
        }
    }
}

fn resolve_feature_name(snapshot: &DocumentSnapshot, requested: Option<&str>) -> String {
    if let Some(raw) = requested.map(str::trim)
        && !raw.is_empty()
    {
        return raw.to_string();
    }
    for idx in 1usize.. {
        let candidate = format!("Base{idx}");
        let taken = snapshot
            .work_geometry
            .features()
            .iter()
            .any(|feature| feature.name() == candidate);
        if !taken {
            return candidate;
        }
    }
    "Base1".to_string()
}
