// SPDX-License-Identifier: GPL-2.0-only
//! Persistent per-object export status overrides for Part Author Export Objects (#3918).
use super::*;

impl DocumentPackage {
    /// Restore persistent per-object export status overrides; absent or null means no overrides.
    /// Example: `let states = package.restore_export_objects()?;`.
    pub fn restore_export_objects(&self) -> Result<BTreeMap<String, bool>, PackageCodecError> {
        let mut states = BTreeMap::new();
        let Some(value) = self.root().get("exportObjects") else {
            return Ok(states);
        };
        if value.is_null() {
            return Ok(states);
        }
        let section = value.as_mapping().ok_or_else(|| {
            PackageCodecError(format!(
                "exportObjects {value:?}: expected a mapping of object keys to booleans"
            ))
        })?;
        for (key, entry) in section {
            let reference = key.as_str().ok_or_else(|| {
                PackageCodecError(format!(
                    "exportObjects key {key:?}: expected a string object key"
                ))
            })?;
            if reference.is_empty() {
                return Err(PackageCodecError(
                    "exportObjects key \"\": expected a nonempty object key".into(),
                ));
            }
            let exported = entry.as_bool().ok_or_else(|| {
                PackageCodecError(format!(
                    "exportObjects[{reference:?}]={entry:?}: expected a boolean export flag"
                ))
            })?;
            states.insert(reference.into(), exported);
        }
        Ok(states)
    }

    /// Capture export status overrides without changing unrelated package content.
    /// Example: `let updated = package.with_export_objects(&states)?;`.
    pub fn with_export_objects(
        &self,
        states: &BTreeMap<String, bool>,
    ) -> Result<Self, PackageCodecError> {
        let before = self.restore_export_objects()?;
        if &before == states {
            return Ok(self.clone());
        }
        let mut candidate = self.clone();
        if states.is_empty() {
            candidate.root_mut().remove("exportObjects");
            return Ok(candidate);
        }
        let mut section = Mapping::new();
        for (key, exported) in states {
            if key.is_empty() {
                return Err(PackageCodecError(
                    "exportObjects key \"\": expected a nonempty object key".into(),
                ));
            }
            section.insert(key.as_str().into(), Value::Bool(*exported));
        }
        candidate
            .root_mut()
            .insert("exportObjects".into(), Value::Mapping(section));
        Ok(candidate)
    }
}
