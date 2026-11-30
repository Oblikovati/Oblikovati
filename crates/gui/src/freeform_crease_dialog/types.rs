// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and mode types for Freeform Crease Edges and Uncrease Edges (#3918).

/// Active mode for the Freeform Crease / Uncrease Edges task dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiFreeformCreaseMode {
    Crease,
    Uncrease,
}

impl GuiFreeformCreaseMode {
    /// Window title for the dockable Properties dialog.
    pub fn title(self) -> &'static str {
        match self {
            Self::Crease => "Crease",
            Self::Uncrease => "Uncrease",
        }
    }

    /// Selection collector label displayed in the task dialog.
    pub fn collector_label(self) -> &'static str {
        match self {
            Self::Crease => "Edges",
            Self::Uncrease => "Creased Edges",
        }
    }

    /// Status-bar prompt while picking edges for this mode.
    pub fn status_prompt(self) -> &'static str {
        match self {
            Self::Crease => "Select freeform edges to crease (double-click for loop)",
            Self::Uncrease => "Select creased edges to uncrease",
        }
    }
}

/// Live Freeform Crease / Uncrease selection and accepted-crease summary from `DesktopOwner`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiFreeformCreaseState {
    pub mode: Option<GuiFreeformCreaseMode>,
    pub selected_edge_count: usize,
    pub loop_selected: bool,
    pub creased_edge_count: usize,
}
