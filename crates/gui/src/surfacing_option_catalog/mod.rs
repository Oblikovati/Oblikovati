// SPDX-License-Identifier: GPL-2.0-only
//! Unified Class-A surfacing option-window, toolbox, and direct-start catalog owned by
//! `oblikovati_gui` (M49, #4248–#4261).
//!
//! Each entry binds an Alias-parity tool name to its real GUI option-window metadata
//! (title, modal/floating/direct-start mode, prompt, buttons, controls) and, when backed
//! by an interactive `GuiSurfacingToolKind` dialog, its `(GuiAdvancedSurfacingAction, GuiSurfacingToolKind)`.

mod curves;
mod curves_ext;
mod eval;
mod mesh;
mod nav_pick;
mod subd;
mod surfaces;
mod transform;

use crate::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};

/// Declarative GUI contract for a Class-A surfacing option window, floating toolbox,
/// palette entry, or direct-start tool.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfacingOptionWindowSpec {
    /// Canonical tool name as invoked from the ribbon, palette, or option-window menu.
    pub tool_name: &'static str,
    /// Window title shown when the option dialog or floating toolbox opens (`None` for direct-start/flyout-only).
    pub title: Option<&'static str>,
    /// `true` when the option window opens as a modal dialog; `false` for floating toolboxes or direct-start tools.
    pub modal: bool,
    /// `true` when double-clicking the tool icon starts directly without opening an option window.
    pub direct_start: bool,
    /// `true` for floating toolboxes (e.g., deformation rig toolboxes) that stay open across tool switches.
    pub stays_floating: bool,
    /// Live `DesktopOwner` action and `GuiSurfacingToolKind` when backed by `surfacing_tool_dialog`.
    pub gui_tool: Option<(GuiAdvancedSurfacingAction, GuiSurfacingToolKind)>,
    /// Prompt line displayed when the tool or option window is active.
    pub prompt: Option<&'static str>,
    /// Footer or toolbox action buttons.
    pub buttons: &'static [&'static str],
    /// Subset of buttons enabled before a rig exists (for deformation rig toolboxes).
    pub enabled_before_rig: &'static [&'static str],
    /// Documented controls, defaults, and settings exposed by the option window or palette entry.
    pub controls: &'static [&'static str],
}

/// All catalog tables grouped by Class-A surfacing domain.
const CATALOG_GROUPS: &[&[SurfacingOptionWindowSpec]] = &[
    nav_pick::SPECS,
    curves::SPECS,
    curves_ext::SPECS,
    surfaces::SPECS,
    transform::SPECS,
    subd::SPECS,
    mesh::SPECS,
    eval::SPECS,
];

/// Look up a Class-A surfacing option window, palette entry, or direct-start tool by name
/// (exact match first, then ASCII case-insensitive).
pub fn surfacing_option_window(tool_name: &str) -> Option<&'static SurfacingOptionWindowSpec> {
    let trimmed = tool_name.trim();
    for group in CATALOG_GROUPS {
        if let Some(spec) = group.iter().find(|s| s.tool_name == trimmed) {
            return Some(spec);
        }
    }
    for group in CATALOG_GROUPS {
        if let Some(spec) = group
            .iter()
            .find(|s| s.tool_name.eq_ignore_ascii_case(trimmed))
        {
            return Some(spec);
        }
    }
    None
}

/// Iterate over every Class-A surfacing option-window spec in the GUI catalog.
pub fn surfacing_option_catalog() -> impl Iterator<Item = &'static SurfacingOptionWindowSpec> {
    CATALOG_GROUPS.iter().flat_map(|group| group.iter())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        BendRigToolbox, surfacing_tool_command_prompt, surfacing_tool_window_title,
        tool_option_schema,
    };
    use std::collections::HashSet;

    #[test]
    fn catalog_has_unique_tool_names_and_valid_gui_tool_bindings() {
        let mut seen = HashSet::new();
        let mut count = 0usize;
        for spec in surfacing_option_catalog() {
            count += 1;
            let key = spec.tool_name.to_ascii_lowercase();
            assert!(
                seen.insert(key),
                "duplicate tool_name in surfacing_option_catalog: {}",
                spec.tool_name
            );
            if !spec.direct_start {
                assert!(
                    !spec.controls.is_empty(),
                    "non-direct-start tool '{}' must declare controls",
                    spec.tool_name
                );
            }
            if let Some((_, kind)) = spec.gui_tool {
                assert!(!surfacing_tool_window_title(kind).is_empty());
                assert!(!surfacing_tool_command_prompt(kind).is_empty());
                assert!(!tool_option_schema(kind).is_empty());
            }
            if !spec.enabled_before_rig.is_empty() {
                assert!(spec.stays_floating);
                assert!(BendRigToolbox::open_default().stays_open_floating);
            }
        }
        assert!(count >= 120, "expected full surfacing catalog, got {count}");
    }
}
