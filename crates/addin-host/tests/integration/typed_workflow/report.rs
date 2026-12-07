// SPDX-License-Identifier: GPL-2.0-only
#[derive(serde::Deserialize)]
pub(crate) struct WorkflowReport {
    pub(crate) created: u64,
    pub(crate) reopened: u64,
    #[serde(rename = "radiusBits")]
    pub(crate) radius_bits: u64,
    pub(crate) parameter: String,
}
