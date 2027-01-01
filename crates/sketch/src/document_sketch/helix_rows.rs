// SPDX-License-Identifier: GPL-2.0-only
//! The version of a file that has a helix with rows or flat ends (#4405).
use super::*;

pub(super) const HELIX_ROWS_RECIPE_VERSION: u32 = 25;

impl DocumentSketches {
    /// An earlier program would show a constant helix, thus it must refuse the file.
    pub(super) fn has_varied_helix(&self) -> bool {
        let mut helices = self.spatial_sketches.iter().flat_map(|it| it.helices());
        helices.any(|helix| !helix.variation.is_constant())
    }

    pub(super) fn check_helix_version(&self, version: u32) -> Result<(), SketchError> {
        if version >= HELIX_ROWS_RECIPE_VERSION || !self.has_varied_helix() {
            return Ok(());
        }
        Err(SketchError::Definition(format!(
            "helix rows in recipe version {version}: expected version {HELIX_ROWS_RECIPE_VERSION}"
        )))
    }
}

#[cfg(test)]
#[path = "helix_rows_tests.rs"]
mod tests;
