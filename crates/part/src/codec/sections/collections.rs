// SPDX-License-Identifier: GPL-2.0-only
//! Optional top-level `collections` document package section (#4405).

use super::*;
use oblikovati_api::wire::BodyCollectionInfo;

const SECTION: &str = "collections";

impl DocumentPackage {
    /// Restore persisted Model Browser body collections / studio layers.
    pub(crate) fn restore_collections(&self) -> Result<Vec<BodyCollectionInfo>, PackageCodecError> {
        let Some(section) = self.root().get(SECTION).filter(|v| !v.is_null()) else {
            return Ok(Vec::new());
        };
        serde_yaml_ng::from_value(section.clone()).map_err(|cause| {
            PackageCodecError(format!(
                "{SECTION} {section:?}: expected a list of body collections: {cause}"
            ))
        })
    }

    /// Store or remove the `collections` section on a part document package.
    pub(crate) fn with_collections(
        &self,
        collections: &[BodyCollectionInfo],
    ) -> Result<Self, PackageCodecError> {
        if self.restore_collections()? == collections {
            return Ok(self.clone());
        }
        let mut candidate = self.clone();
        if collections.is_empty() {
            candidate.root_mut().remove(SECTION);
            return Ok(candidate);
        }
        let value = serde_yaml_ng::to_value(collections).map_err(|cause| {
            PackageCodecError(format!(
                "{SECTION}: failed to serialize body collections: {cause}"
            ))
        })?;
        candidate.root_mut().insert(SECTION.into(), value);
        Ok(candidate)
    }
}

/// Compute the next collection ID counter from restored collections (`c1`, `c2`, ...).
pub(crate) fn next_collection_id_from(collections: &[BodyCollectionInfo]) -> u64 {
    let max_numeric = collections
        .iter()
        .filter_map(|c| c.id.strip_prefix('c')?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    max_numeric.max(collections.len() as u64)
}

#[cfg(test)]
#[path = "collections_tests.rs"]
mod tests;
