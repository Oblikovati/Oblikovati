// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary command enums and validation types re-exported from `commands`.

/// The selection categories supported by the viewport's current pickers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GuiSelectionMode {
    #[default]
    All,
    Faces,
    Components,
    Custom,
}
