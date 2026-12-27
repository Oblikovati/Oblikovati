// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_api::types::*;

impl ParameterCodec {
    /// Return a package with edited parameter sections; preserve all other sections.
    pub fn with_parameters(
        package: &RawDocumentPackage,
        parameters: &ParameterCollection<u64>,
        units_val: UnitsOfMeasure,
    ) -> Result<RawDocumentPackage, PackageCodecError> {
        validate_health(parameters, true)?;
        units::require_preserved_scale(package, &units_val)?;
        let mut candidate = package.clone();
        let (mut model, extended_tables) = build_model_mapping(package, parameters, &units_val)?;
        if has_extended_records(parameters) || extended_tables {
            upgrade_schema_v3(&mut candidate);
        }
        finalize_exported_model(&mut candidate, &mut model, parameters)?;
        Ok(candidate)
    }
}

fn finalize_exported_model(
    candidate: &mut RawDocumentPackage,
    model: &mut serde_yaml_ng::Mapping,
    parameters: &ParameterCollection<u64>,
) -> Result<(), PackageCodecError> {
    if candidate.manifest().schema_version >= 3 {
        identities::capture_ids(model, parameters, None)?;
    }
    let taken = std::mem::take(model);
    candidate
        .root_mut()
        .insert("model".into(), Value::Mapping(taken));
    let restored = ParameterCodec::restore_document_parameters(candidate)?.parameters;
    verify_parameter_capture(parameters, &restored)
}

fn has_extended_records(parameters: &ParameterCollection<u64>) -> bool {
    parameters.ids().iter().any(|id| {
        let state = parameters.get(*id).expect("owned ID");
        !matches!(state.health, ParameterHealth::Healthy)
            || state.built_in
            || state.expression_context.is_some()
    })
}

fn upgrade_schema_v3(candidate: &mut RawDocumentPackage) {
    candidate.manifest_mut().schema_version = 3;
    candidate
        .root_mut()
        .insert("schemaVersion".into(), 3u32.into());
}

fn build_model_mapping(
    package: &RawDocumentPackage,
    parameters: &ParameterCollection<u64>,
    units_val: &UnitsOfMeasure,
) -> Result<(serde_yaml_ng::Mapping, bool), PackageCodecError> {
    let mut model = clone_model_or_default(package);
    model.insert("units".into(), units::capture_units(units_val)?);
    model.insert("parameters".into(), capture_parameter_recipes(parameters)?);
    model.insert(
        "parameterGroups".into(),
        groups::capture_groups(parameters)?,
    );
    model.insert(
        "parameterSettings".into(),
        settings::capture_settings(parameters.settings())?,
    );
    let (tables, extended) = derived::capture_tables(parameters)?;
    model.insert("derivedParameterTables".into(), tables);
    Ok((model, extended))
}

fn clone_model_or_default(package: &RawDocumentPackage) -> serde_yaml_ng::Mapping {
    package
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default()
}

fn capture_parameter_recipes(
    parameters: &ParameterCollection<u64>,
) -> Result<Value, PackageCodecError> {
    let records = parameters
        .ids()
        .iter()
        .map(|id| ParameterRecipe::capture(parameters.get(*id).expect("owned parameter")))
        .collect::<Result<Vec<_>, _>>()?;
    serde_yaml_ng::to_value(records).map_err(codec_error)
}

fn verify_parameter_capture(
    original: &ParameterCollection<u64>,
    restored: &ParameterCollection<u64>,
) -> Result<(), PackageCodecError> {
    for (before, after) in original.ids().iter().zip(restored.ids()) {
        let before = original.get(*before).expect("owned parameter");
        if before != restored.get(*after).expect("restored parameter") {
            return Err(PackageCodecError(format!(
                "parameter {:?}: expected recipe-representable state with an exact value round trip",
                before.name
            )));
        }
    }
    Ok(())
}

pub(super) fn kind_name(kind: ParameterKind) -> Result<&'static str, PackageCodecError> {
    crate::parameter::kind_name(kind).ok_or_else(|| {
        PackageCodecError(format!(
            "parameter kind {kind:?}: expected a supported API kind"
        ))
    })
}

pub(super) fn display_name(
    display: ParameterDisplayFormat,
) -> Result<&'static str, PackageCodecError> {
    crate::parameter::vocabulary::display_name(display).ok_or_else(|| {
        PackageCodecError(format!(
            "parameter display {display:?}: expected a supported API format"
        ))
    })
}

pub(super) fn selection_name(selection: ModelValueType) -> Result<&'static str, PackageCodecError> {
    let name = crate::parameter::vocabulary::selection_name(selection).ok_or_else(|| {
        PackageCodecError(format!(
            "model selection {selection:?}: expected nominal, lower, upper, or median"
        ))
    })?;
    Ok(if name == "nominal" { "" } else { name })
}
