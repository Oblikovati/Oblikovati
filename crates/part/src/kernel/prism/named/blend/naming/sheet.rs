// SPDX-License-Identifier: GPL-2.0-only
//! Integrate a named open surface body as a sheet of uniform thickness.
use super::*;

impl BlendNamedTopology {
    /// Example: `named.sheet_properties(&history, document, &body_key, 0.2)?` for a 2 mm sheet.
    pub(in crate::kernel::prism::named) fn sheet_properties(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
        thickness: f64,
    ) -> Result<crate::kernel::AnalyticBodyProperties, String> {
        let body = self.bindings.bind(history, document, key, 4)?;
        crate::kernel::analytic_body::integrate_sheet(body, thickness)
    }

    pub(in crate::kernel::prism::named) fn open_surface_properties(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<crate::kernel::AnalyticBodyProperties, String> {
        let body = self.bindings.bind(history, document, key, 4)?;
        crate::kernel::analytic_body::integrate_open_surface(body)
    }
}
