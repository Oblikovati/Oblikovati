// SPDX-License-Identifier: GPL-2.0-only
//! A boundary patch that must be planar stays so when its curves change (#4405).
use super::{SquareBoundaryOptions, SurfacingFeatureDefinition, SurfacingOperation};
use crate::surfacing::advanced_ops::require_planar;

/// Refuse the curves of a patch that must be planar and are not.
pub(super) fn check_planar(
    operation: &SurfacingOperation,
    options: &SquareBoundaryOptions,
) -> Result<(), String> {
    if !options.require_planar {
        return Ok(());
    }
    let curves = match operation {
        SurfacingOperation::Square { c0, c1, d0, d1, .. } => {
            Some([c0, c1, d0, d1].map(Clone::clone).to_vec())
        }
        other => other.planar_loops(),
    };
    curves.map_or(Ok(()), |curves| require_planar(&curves))
}

impl SurfacingFeatureDefinition {
    /// The accepted shape is planar, thus it must not hide a boundary that no longer is.
    pub(super) fn must_be_planar(&self) -> bool {
        let options = self.boundary_options();
        options.is_some_and(|options| options.require_planar)
    }

    /// The patch that permits only a planar boundary, or the reason why its boundary is not planar.
    ///
    /// Example: `let flat = patch.with_planar_boundary()?;`
    pub(crate) fn with_planar_boundary(self) -> Result<Self, String> {
        let options = SquareBoundaryOptions {
            require_planar: true,
            ..self.boundary_options().cloned().unwrap_or_default()
        };
        check_planar(self.operation(), &options)?;
        Ok(self.with_change(|recipe| recipe.boundary_options = Some(options)))
    }
}
