// SPDX-License-Identifier: GPL-2.0-only
//! Persist the export status that the user gave to objects of the part.
use super::*;

const SECTION: &str = "exportObjects";

impl DocumentPackage {
    /// Restore the statuses by object key; an absent or null section means the defaults.
    /// Example: `let statuses = package.restore_export_objects()?;`.
    pub fn restore_export_objects(&self) -> Result<BTreeMap<String, bool>, PackageCodecError> {
        let section = self.root().get(SECTION).filter(|value| !value.is_null());
        let Some(section) = section else {
            return Ok(BTreeMap::new());
        };
        let rows = section.as_mapping().ok_or_else(|| {
            PackageCodecError(format!(
                "{SECTION} {section:?}: expected object keys with true or false"
            ))
        })?;
        rows.iter().map(|(key, value)| status(key, value)).collect()
    }

    /// Store the statuses; without one, the package has no section.
    /// Example: `let updated = package.with_export_objects(&statuses)?;`.
    pub fn with_export_objects(
        &self,
        statuses: &BTreeMap<String, bool>,
    ) -> Result<Self, PackageCodecError> {
        if &self.restore_export_objects()? == statuses {
            return Ok(self.clone());
        }
        let mut candidate = self.clone();
        if statuses.is_empty() {
            candidate.root_mut().remove(SECTION);
            return Ok(candidate);
        }
        let rows = statuses.iter();
        let rows = rows.map(|(key, exported)| (key.as_str().into(), Value::Bool(*exported)));
        let rows: Mapping = rows.collect();
        candidate
            .root_mut()
            .insert(SECTION.into(), Value::Mapping(rows));
        Ok(candidate)
    }
}

fn status(key: &Value, value: &Value) -> Result<(String, bool), PackageCodecError> {
    let name = key.as_str().filter(|name| !name.is_empty());
    let (Some(name), Some(exported)) = (name, value.as_bool()) else {
        return Err(PackageCodecError(format!(
            "{SECTION} {key:?}: {value:?}: expected an object key with true or false"
        )));
    };
    Ok((name.to_owned(), exported))
}
