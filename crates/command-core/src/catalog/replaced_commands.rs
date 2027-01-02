// SPDX-License-Identifier: GPL-2.0-only
//! Commands that another command replaced. Add-ins and saved settings still have the old names.
use super::CommandCatalog;

/// (old name, command that does its work now). Loft and Skin are one command since #4405.
const REPLACED: &[(&str, &str)] = &[("Surface.Skin", "Create.Loft")];

impl CommandCatalog {
    /// The command that does the work of `id` in this version, or `id` itself.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::CommandCatalog;
    /// assert_eq!(CommandCatalog::current_id("Surface.Skin"), "Create.Loft");
    /// assert_eq!(CommandCatalog::current_id("Create.Loft"), "Create.Loft");
    /// ```
    #[must_use]
    pub fn current_id(id: &str) -> &str {
        let entry = REPLACED.iter().find(|(old, _)| *old == id);
        entry.map_or(id, |(_, current)| current)
    }
}
