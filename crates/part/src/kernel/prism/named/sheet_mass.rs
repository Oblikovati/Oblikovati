// SPDX-License-Identifier: GPL-2.0-only
//! Mass integrals of a named body that can be a solid or an open surface.
use super::*;
use crate::kernel::AnalyticBodyProperties;

impl NamedSolid {
    /// Integrate this body; an open surface becomes a sheet of `shell_thickness` (cm).
    /// Example: `body.mass_integrals(&history, document, 0.2)?` for a 2 mm sheet.
    pub fn mass_integrals(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        shell_thickness: f64,
    ) -> Result<AnalyticBodyProperties, String> {
        let key = self.body_reference_key(history, document)?;
        match self {
            Self::Derived(body) if body.is_surface() => {
                body.sheet_properties(history, document, key, shell_thickness)
            }
            _ => self.physical_properties(history, document, key),
        }
    }

    /// The integrals of this body in an assembly: a surface body without a volume has an area only.
    /// Example: `body.assembly_integrals(scope, document, key)?`.
    pub fn assembly_integrals(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<AnalyticBodyProperties, String> {
        let enclosed = self.physical_properties(history, document, key);
        match self {
            Self::Derived(body) if enclosed.is_err() && body.is_surface() => {
                body.open_surface_properties(history, document, key)
            }
            _ => enclosed,
        }
    }
}
