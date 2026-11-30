// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI types for Freeform Symmetry face selection and compatibility (#3918).

/// Active face selector inside the Freeform Symmetry dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformSymmetryTarget {
    #[default]
    Face1,
    Face2,
}

/// Box side identity for a picked freeform face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiFreeformBoxSide {
    Top,
    Bottom,
    Front,
    Back,
    Left,
    Right,
}

impl GuiFreeformBoxSide {
    /// Human-readable label for the picked freeform side.
    pub fn label(self) -> &'static str {
        match self {
            Self::Top => "Top Face",
            Self::Bottom => "Bottom Face",
            Self::Front => "Front Face",
            Self::Back => "Back Face",
            Self::Left => "Left Face",
            Self::Right => "Right Face",
        }
    }

    /// True when `other` is the opposing parallel side across a box midplane.
    pub fn is_opposite(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Top, Self::Bottom)
                | (Self::Bottom, Self::Top)
                | (Self::Front, Self::Back)
                | (Self::Back, Self::Front)
                | (Self::Left, Self::Right)
                | (Self::Right, Self::Left)
        )
    }
}

/// Identified freeform face picked in the viewport for Symmetry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFreeformSymmetryFace {
    pub primitive_index: usize,
    pub side: GuiFreeformBoxSide,
    pub cell: (u32, u32),
}

impl GuiFreeformSymmetryFace {
    /// Label displayed in the Face1/Face2 selector button.
    pub fn label(&self) -> &'static str {
        self.side.label()
    }

    /// Whether this face and `other` form a valid opposite-side symmetry pair.
    pub fn supports_symmetry_with(&self, other: &Self) -> bool {
        self.primitive_index == other.primitive_index && self.side.is_opposite(other.side)
    }
}

/// Viewport face pick routed from `DesktopOwner` to `FreeformSymmetryDialog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFreeformSymmetryPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub face: GuiFreeformSymmetryFace,
}
