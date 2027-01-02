// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level `locators` section: the measurements of a part (#4405).

use super::*;
use crate::locators::Locator;

const SECTION: &str = "locators";

impl DocumentPackage {
    /// Read the saved measurements. A file without the section has none.
    pub(crate) fn restore_locators(&self) -> Result<Vec<Locator>, PackageCodecError> {
        let Some(section) = self.root().get(SECTION).filter(|v| !v.is_null()) else {
            return Ok(Vec::new());
        };
        serde_yaml_ng::from_value(section.clone()).map_err(|cause| {
            PackageCodecError(format!(
                "{SECTION} {section:?}: expected a list of locators: {cause}"
            ))
        })
    }

    /// Write the measurements, or remove the section when there are none.
    pub(crate) fn with_locators(&self, locators: &[Locator]) -> Result<Self, PackageCodecError> {
        if self.restore_locators()? == locators {
            return Ok(self.clone());
        }
        let mut candidate = self.clone();
        if locators.is_empty() {
            candidate.root_mut().remove(SECTION);
            return Ok(candidate);
        }
        let value = serde_yaml_ng::to_value(locators)
            .map_err(|cause| PackageCodecError(format!("{SECTION}: {cause}")))?;
        candidate.root_mut().insert(SECTION.into(), value);
        Ok(candidate)
    }
}
