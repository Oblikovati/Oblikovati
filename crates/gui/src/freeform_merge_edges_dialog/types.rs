// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI mode and edge-set selector types for Freeform Merge Edges (#3918).

/// Merge mode inside the Freeform Merge Edge task dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformMergeMode {
    #[default]
    ToMiddle,
    ToEdge,
}

impl GuiFreeformMergeMode {
    /// Human-readable label for the merge mode; example: `GuiFreeformMergeMode::ToMiddle.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::ToMiddle => "To Middle",
            Self::ToEdge => "To Edge",
        }
    }
}

/// Active edge-set collector inside the Freeform Merge Edge task dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformMergeSet {
    #[default]
    Set1,
    Set2,
}

impl GuiFreeformMergeSet {
    /// Human-readable selector label; example: `GuiFreeformMergeSet::Set2.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Set1 => "Set 1",
            Self::Set2 => "Set 2",
        }
    }

    /// Status-bar prompt displayed while this edge set is active.
    pub const fn status_prompt(self) -> &'static str {
        match self {
            Self::Set1 => "Select edges for Set 1",
            Self::Set2 => "Select edges for Set 2",
        }
    }
}
