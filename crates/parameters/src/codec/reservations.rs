// SPDX-License-Identifier: GPL-2.0-only

use super::*;

pub(super) fn restore_mark(
    package: &RawDocumentPackage,
    parameters: &ParameterCollection<u64>,
) -> Result<i64, PackageCodecError> {
    let minimum = parameters
        .derived_tables()
        .iter()
        .map(|table| table.id)
        .max()
        .unwrap_or(0);
    let Some(value) = package
        .root()
        .get("model")
        .and_then(|model| model.get("derivedTableHighWater"))
    else {
        return Ok(minimum);
    };
    validate_derived_mark(value, package.manifest().schema_version, minimum)
}

fn validate_derived_mark(
    value: &Value,
    schema: u32,
    minimum: i64,
) -> Result<i64, PackageCodecError> {
    let mark = value.as_i64().ok_or_else(|| {
        PackageCodecError(format!(
            "derivedTableHighWater {value:?}: expected a signed integer at least {minimum}"
        ))
    })?;
    if schema < 3 || mark < minimum {
        return Err(PackageCodecError(format!(
            "derivedTableHighWater {mark} in schema {schema}: expected schema 3 and a mark at least {minimum}"
        )));
    }
    Ok(mark)
}

impl ParameterCodec {
    /// Capture permanent table reservations before capturing the current snapshot.
    pub fn with_derived_reservations(
        package: &RawDocumentPackage,
        mark: i64,
    ) -> Result<RawDocumentPackage, PackageCodecError> {
        let previous = Self::restore_document_parameters(package)?.derived_high_water;
        if mark < previous {
            return Err(PackageCodecError(format!(
                "derivedTableHighWater {mark}: expected at least retained mark {previous}"
            )));
        }
        let mut candidate = package.clone();
        if mark != 0 {
            write_derived_mark(&mut candidate, mark);
        }
        Ok(candidate)
    }
}

fn write_derived_mark(candidate: &mut RawDocumentPackage, mark: i64) {
    let mut model = candidate
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default();
    model.insert("derivedTableHighWater".into(), mark.into());
    candidate
        .root_mut()
        .insert("model".into(), Value::Mapping(model));
    candidate
        .root_mut()
        .insert("schemaVersion".into(), 3u32.into());
    candidate.manifest_mut().schema_version = 3;
}
