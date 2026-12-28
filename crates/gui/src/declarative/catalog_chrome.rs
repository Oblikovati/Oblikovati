// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Quick Access Toolbar view models and deterministic KeyTip helpers
//! driven directly from `CommandCatalog`.

/// Compute the deterministic sequential KeyTip for QAT slot `index` (`1`..`9`, `0A`..`0Z`).
pub fn qat_key_tip_for_index(index: usize) -> String {
    if index < 9 {
        return (index + 1).to_string();
    }
    let offset = index - 9;
    let letter = (b'A' + (offset % 26) as u8) as char;
    let prefix = offset / 26;
    if prefix == 0 {
        format!("0{letter}")
    } else {
        format!("0{prefix}{letter}")
    }
}

/// One resolved Quick Access Toolbar slot generated directly from `CommandCatalog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QatEntry {
    pub command_id: String,
    pub display_name: String,
    pub icon_key: String,
    pub key_tip: String,
    pub enabled: bool,
}
