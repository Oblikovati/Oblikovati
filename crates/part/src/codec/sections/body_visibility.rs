// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level `bodyVisibility` document package section (#4432).
//!
//! A file without the section shows each body, as files did before the section existed.

use super::*;

const SECTION: &str = "bodyVisibility";

/// The bodies and the work surfaces that a user hid or showed, by their reference key.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BodyVisibility {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) bodies: BTreeMap<String, bool>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) surfaces: BTreeMap<String, bool>,
}

impl BodyVisibility {
    /// The entries that a new session cannot know. A body that is shown again needs no entry.
    ///
    /// # Example
    /// ```ignore
    /// let section = BodyVisibility::to_save(&bodies, &surfaces);
    /// ```
    pub(crate) fn to_save(
        bodies: &BTreeMap<String, bool>,
        surfaces: &BTreeMap<String, bool>,
    ) -> Self {
        let hidden = |entries: &BTreeMap<String, bool>, key: &str| entries.get(key) == Some(&false);
        let is_changed = |key: &String| hidden(bodies, key) || hidden(surfaces, key);
        let changed = |entries: &BTreeMap<String, bool>| {
            let entries = entries.iter().filter(|(key, _)| is_changed(key));
            entries.map(|(key, shown)| (key.clone(), *shown)).collect()
        };
        Self {
            bodies: changed(bodies),
            surfaces: changed(surfaces),
        }
    }
}

impl DocumentPackage {
    /// Restore the hidden bodies; a package without the section has none.
    pub(crate) fn restore_body_visibility(&self) -> Result<BodyVisibility, PackageCodecError> {
        let Some(section) = self.root().get(SECTION).filter(|v| !v.is_null()) else {
            return Ok(BodyVisibility::default());
        };
        serde_yaml_ng::from_value(section.clone()).map_err(|cause| {
            PackageCodecError(format!(
                "{SECTION} {section:?}: expected bodies and surfaces with true or false: {cause}"
            ))
        })
    }

    /// Store the hidden bodies, or remove the section when each body is shown.
    pub(crate) fn with_body_visibility(
        mut self,
        visibility: &BodyVisibility,
    ) -> Result<Self, PackageCodecError> {
        if self.restore_body_visibility()? == *visibility {
            return Ok(self);
        }
        if *visibility == BodyVisibility::default() {
            self.root_mut().remove(SECTION);
            return Ok(self);
        }
        let value = serde_yaml_ng::to_value(visibility)
            .map_err(|cause| PackageCodecError(format!("{SECTION} {visibility:?}: {cause}")))?;
        self.root_mut().insert(SECTION.into(), value);
        Ok(self)
    }
}

#[cfg(test)]
#[path = "body_visibility_tests.rs"]
mod tests;
