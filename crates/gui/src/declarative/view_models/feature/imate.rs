// SPDX-License-Identifier: GPL-2.0-only
//! GUI view-model DTOs for Part Create/Edit iMate dialogs (#4308).

/// Top-level constraint category exposed by Create/Edit iMate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IMateCategory {
    #[default]
    Assembly,
    Motion,
}

impl IMateCategory {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Assembly => "Assembly",
            Self::Motion => "Motion",
        }
    }
}

/// The four Assembly constraint types in Create/Edit iMate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IMateAssemblyType {
    #[default]
    Mate,
    Angle,
    Tangent,
    Insert,
}

impl IMateAssemblyType {
    pub const ALL: [Self; 4] = [Self::Mate, Self::Angle, Self::Tangent, Self::Insert];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Mate => "Mate",
            Self::Angle => "Angle",
            Self::Tangent => "Tangent",
            Self::Insert => "Insert",
        }
    }

    pub const fn requires_reselection(self) -> bool {
        matches!(self, Self::Tangent | Self::Insert)
    }
}

/// The two Motion constraint types in Create/Edit iMate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IMateMotionType {
    #[default]
    Rotation,
    RotationTranslation,
}

impl IMateMotionType {
    pub const ALL: [Self; 2] = [Self::Rotation, Self::RotationTranslation];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Rotation => "Rotation",
            Self::RotationTranslation => "Rotation-Translation",
        }
    }
}

/// Solution orientation choices for Assembly and Motion iMate types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IMateSolution {
    #[default]
    Mate,
    Flush,
    DirectedAngle,
    UndirectedAngle,
    ExplicitReferenceVector,
    Inside,
    Outside,
    Opposed,
    Aligned,
    Forward,
    Reverse,
}

impl IMateSolution {
    pub const fn for_assembly(kind: IMateAssemblyType) -> &'static [Self] {
        match kind {
            IMateAssemblyType::Mate => &[Self::Mate, Self::Flush],
            IMateAssemblyType::Angle => &[
                Self::DirectedAngle,
                Self::UndirectedAngle,
                Self::ExplicitReferenceVector,
            ],
            IMateAssemblyType::Tangent => &[Self::Inside, Self::Outside],
            IMateAssemblyType::Insert => &[Self::Opposed, Self::Aligned],
        }
    }

    pub const fn for_motion() -> &'static [Self] {
        &[Self::Forward, Self::Reverse]
    }

    pub const fn default_for_assembly(kind: IMateAssemblyType) -> Self {
        match kind {
            IMateAssemblyType::Mate => Self::Mate,
            IMateAssemblyType::Angle => Self::DirectedAngle,
            IMateAssemblyType::Tangent => Self::Inside,
            IMateAssemblyType::Insert => Self::Opposed,
        }
    }

    pub const fn default_for_motion() -> Self {
        Self::Forward
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Mate => "Mate",
            Self::Flush => "Flush",
            Self::DirectedAngle => "Directed Angle",
            Self::UndirectedAngle => "Undirected Angle",
            Self::ExplicitReferenceVector => "Explicit Reference Vector",
            Self::Inside => "Inside",
            Self::Outside => "Outside",
            Self::Opposed => "Opposed",
            Self::Aligned => "Aligned",
            Self::Forward => "Forward",
            Self::Reverse => "Reverse",
        }
    }
}
