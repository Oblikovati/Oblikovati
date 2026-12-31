// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level `dynamicSection` section: the settings of the shown sections (#4405).

use super::*;
use oblikovati_api::wire::DynamicSectionConfig;

const SECTION: &str = "dynamicSection";

impl DocumentPackage {
    /// Read the saved settings. A file without the section shows no sections.
    pub(crate) fn restore_dynamic_section(
        &self,
    ) -> Result<Option<DynamicSectionConfig>, PackageCodecError> {
        let Some(section) = self.root().get(SECTION).filter(|v| !v.is_null()) else {
            return Ok(None);
        };
        let read = serde_yaml_ng::from_value(section.clone());
        read.map(Some).map_err(|cause| {
            PackageCodecError(format!(
                "{SECTION} {section:?}: expected the settings of a dynamic section: {cause}"
            ))
        })
    }

    /// Write the settings, or remove the section when the part shows no sections.
    pub(crate) fn with_dynamic_section(
        &self,
        config: Option<&DynamicSectionConfig>,
    ) -> Result<Self, PackageCodecError> {
        if self.restore_dynamic_section()?.as_ref() == config {
            return Ok(self.clone());
        }
        let mut candidate = self.clone();
        let Some(config) = config else {
            candidate.root_mut().remove(SECTION);
            return Ok(candidate);
        };
        let value = serde_yaml_ng::to_value(config)
            .map_err(|cause| PackageCodecError(format!("{SECTION}: {cause}")))?;
        candidate.root_mut().insert(SECTION.into(), value);
        Ok(candidate)
    }
}
