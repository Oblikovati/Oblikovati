// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state, side selector, and action types for Freeform Bridge (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};

/// Active selection collector inside the Freeform Bridge task dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformBridgeSide {
    #[default]
    Side1,
    Side2,
}

impl GuiFreeformBridgeSide {
    /// Status-bar prompt while picking connected faces or edges for this side.
    pub fn status_prompt(self) -> &'static str {
        match self {
            Self::Side1 => "Select connected faces or edges for Side 1",
            Self::Side2 => "Select connected faces or edges for Side 2",
        }
    }
}

/// Live Freeform Bridge selection, preview, and committed-bridge summary from `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformBridgeState {
    pub active: bool,
    pub active_side: GuiFreeformBridgeSide,
    pub side1_count: usize,
    pub side2_count: usize,
    pub faces: u32,
    pub twists: f64,
    pub preview_valid: bool,
    pub committed_bridge_count: usize,
}

impl Default for GuiFreeformBridgeState {
    fn default() -> Self {
        Self {
            active: false,
            active_side: GuiFreeformBridgeSide::Side1,
            side1_count: 0,
            side2_count: 0,
            faces: 2,
            twists: 0.0,
            preview_valid: false,
            committed_bridge_count: 0,
        }
    }
}

/// Typed GUI actions for the Freeform Bridge command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformBridgeAction {
    Begin,
    SetActiveSide(GuiFreeformBridgeSide),
    SetFaces(u32),
    SetTwists(f64),
    Commit,
    Cancel,
}

impl GuiFreeformBridgeAction {
    /// Whether this Freeform Bridge action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let doc_ready = state.document.is_some()
            && !state.transaction_open
            && state.certified_part_feature_available
            && state.authoring == GuiAuthoringContext::Freeform;
        match self {
            Self::Begin | Self::SetActiveSide(_) | Self::SetFaces(_) | Self::SetTwists(_) => {
                doc_ready
            }
            Self::Commit => {
                doc_ready
                    && state
                        .freeform_bridge
                        .as_ref()
                        .is_some_and(|b| b.active && b.preview_valid)
            }
            Self::Cancel => true,
        }
    }
}

/// Format a twists numeric value using the canonical comma-decimal notation (`0,00`).
pub fn format_twists(value: f64) -> String {
    format!("{value:.2}").replace('.', ",")
}

/// Parse a twists text input accepting either comma or period decimal separators.
pub fn parse_twists(raw: &str) -> Option<f64> {
    let normalized = raw.trim().replace(',', ".");
    let parsed = normalized.parse::<f64>().ok()?;
    parsed.is_finite().then_some(parsed)
}
