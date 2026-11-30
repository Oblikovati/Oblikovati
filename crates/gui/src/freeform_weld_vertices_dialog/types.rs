// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and mode types for Freeform Weld Vertices (#3918).

/// Weld mode selected in the Freeform Weld Vertices task dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformWeldMode {
    #[default]
    VertexToVertex,
    VertexToMidpoint,
    WeldToTolerance,
}

impl GuiFreeformWeldMode {
    /// All selectable modes in presentation order.
    pub const ALL: [Self; 3] = [
        Self::VertexToVertex,
        Self::VertexToMidpoint,
        Self::WeldToTolerance,
    ];

    /// Display label for the mode selector.
    pub fn label(self) -> &'static str {
        match self {
            Self::VertexToVertex => "Vertex to Vertex",
            Self::VertexToMidpoint => "Vertex to Midpoint",
            Self::WeldToTolerance => "Weld to Tolerance",
        }
    }

    /// Whether the Tolerance input field is editable in this mode.
    pub fn tolerance_editable(self) -> bool {
        matches!(self, Self::WeldToTolerance)
    }

    /// Status-bar prompt while picking vertices in this mode.
    pub fn status_prompt(self) -> &'static str {
        match self {
            Self::VertexToVertex => "Select two freeform vertices to weld vertex to vertex",
            Self::VertexToMidpoint => "Select two freeform vertices to weld to their midpoint",
            Self::WeldToTolerance => "Select freeform vertices to weld within tolerance",
        }
    }
}

/// Live Freeform Weld Vertices selection and accepted-weld summary from `DesktopOwner`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiFreeformWeldState {
    pub mode: Option<GuiFreeformWeldMode>,
    pub selected_vertex_count: usize,
    pub welded_pair_count: usize,
    pub tolerance_mm: f64,
}
