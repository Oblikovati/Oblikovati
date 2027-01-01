// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level `hiddenBlendPoints` document package section (#4405).
//!
//! It has the features of the curves that do not show their blend points. A file without the section
//! shows the points of each curve, as files did before the section existed.

use super::*;
use std::collections::BTreeSet;

const SECTION: &str = "hiddenBlendPoints";

impl DocumentPackage {
    /// Restore the curves with hidden points; a package without the section has none.
    pub(crate) fn restore_hidden_blend_points(&self) -> Result<BTreeSet<u64>, PackageCodecError> {
        let Some(section) = self.root().get(SECTION).filter(|v| !v.is_null()) else {
            return Ok(BTreeSet::new());
        };
        serde_yaml_ng::from_value(section.clone()).map_err(|cause| {
            let expected = "a list of feature numbers";
            PackageCodecError(format!(
                "{SECTION} {section:?}: expected {expected}: {cause}"
            ))
        })
    }

    /// Store the curves with hidden points, or remove the section when each curve shows them.
    pub(crate) fn with_hidden_blend_points(
        mut self,
        hidden: &BTreeSet<u64>,
    ) -> Result<Self, PackageCodecError> {
        if hidden.is_empty() {
            self.root_mut().remove(SECTION);
            return Ok(self);
        }
        let value = serde_yaml_ng::to_value(hidden)
            .map_err(|cause| PackageCodecError(format!("{SECTION} {hidden:?}: {cause}")))?;
        self.root_mut().insert(SECTION.into(), value);
        Ok(self)
    }
}
