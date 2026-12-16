// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model enums for Assembly browser rows and Copy Components status (#4308).

/// Supported assembly relationship kinds displayed in the model browser and constraint dialogs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiAssemblyRelationshipKind {
    Mate,
    #[default]
    Flush,
    Angle,
    Tangent,
    Insert,
    Symmetry,
    Rotation,
    RotationTranslation,
    Transitional,
    Rigid,
    Rotational,
    Slider,
    Cylindrical,
    Planar,
    Ball,
}

impl GuiAssemblyRelationshipKind {
    /// Whether this relationship kind represents an Assembly Joint.
    pub fn is_joint(self) -> bool {
        matches!(
            self,
            Self::Rigid
                | Self::Rotational
                | Self::Slider
                | Self::Cylindrical
                | Self::Planar
                | Self::Ball
        )
    }

    /// Short browser/dialog display name.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Mate => "Mate",
            Self::Flush => "Flush",
            Self::Angle => "Angle",
            Self::Tangent => "Tangent",
            Self::Insert => "Insert",
            Self::Symmetry => "Symmetry",
            Self::Rotation => "Rotation",
            Self::RotationTranslation => "Rotation-Translation",
            Self::Transitional => "Transitional",
            Self::Rigid => "Rigid",
            Self::Rotational => "Rotational",
            Self::Slider => "Slider",
            Self::Cylindrical => "Cylindrical",
            Self::Planar => "Planar",
            Self::Ball => "Ball",
        }
    }
}

/// Per-occurrence action chosen on the Copy Components Status stage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCopyComponentStatus {
    /// Blue: create a new component file and place a copy.
    #[default]
    Copy,
    /// Yellow: reuse the existing component file and place another occurrence.
    Reuse,
    /// Gray: exclude this occurrence from the copy operation.
    Exclude,
}

/// All selectable joint types in canonical dropdown order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiAssemblyJointType {
    #[default]
    Automatic,
    Rigid,
    Rotational,
    Slider,
    Cylindrical,
    Planar,
    Ball,
}

impl GuiAssemblyJointType {
    /// Canonical list of all joint types shown in the Place/Edit Joint Type dropdown.
    pub const ALL: [Self; 7] = [
        Self::Automatic,
        Self::Rigid,
        Self::Rotational,
        Self::Slider,
        Self::Cylindrical,
        Self::Planar,
        Self::Ball,
    ];

    /// Display label in the Type dropdown.
    pub fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Rigid => "Rigid",
            Self::Rotational => "Rotational",
            Self::Slider => "Slider",
            Self::Cylindrical => "Cylindrical",
            Self::Planar => "Planar",
            Self::Ball => "Ball",
        }
    }

    /// Small associated icon identifier for the Type dropdown entry.
    pub fn icon_name(self) -> &'static str {
        match self {
            Self::Automatic => "joint-automatic",
            Self::Rigid => "joint-rigid",
            Self::Rotational => "joint-rotational",
            Self::Slider => "joint-slider",
            Self::Cylindrical => "joint-cylindrical",
            Self::Planar => "joint-planar",
            Self::Ball => "joint-ball",
        }
    }

    /// Convert from a GUI relationship kind.
    pub fn from_kind(kind: GuiAssemblyRelationshipKind) -> Option<Self> {
        match kind {
            GuiAssemblyRelationshipKind::Rigid => Some(Self::Rigid),
            GuiAssemblyRelationshipKind::Rotational => Some(Self::Rotational),
            GuiAssemblyRelationshipKind::Slider => Some(Self::Slider),
            GuiAssemblyRelationshipKind::Cylindrical => Some(Self::Cylindrical),
            GuiAssemblyRelationshipKind::Planar => Some(Self::Planar),
            GuiAssemblyRelationshipKind::Ball => Some(Self::Ball),
            _ => None,
        }
    }

    pub fn supports_gap(self) -> bool {
        !matches!(self, Self::Ball)
    }

    pub fn supports_angular_limits(self) -> bool {
        matches!(self, Self::Rotational | Self::Cylindrical)
    }

    pub fn supports_linear_limits(self) -> bool {
        matches!(self, Self::Slider | Self::Cylindrical)
    }

    pub fn supports_drive(self) -> bool {
        matches!(self, Self::Rotational | Self::Slider | Self::Cylindrical)
    }

    pub fn supports_modify(self) -> bool {
        !matches!(self, Self::Ball | Self::Automatic)
    }

    pub fn supports_lock_protect(self) -> bool {
        !matches!(self, Self::Rigid | Self::Automatic)
    }
}

/// Active tab inside the Place/Edit Joint property window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiJointDialogTab {
    #[default]
    Joint,
    Limits,
}

/// Drivable degree-of-freedom parameter for a Joint Drive session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiJointDriveParameter {
    #[default]
    Angular,
    Linear,
}

impl GuiJointDriveParameter {
    pub fn label(self) -> &'static str {
        match self {
            Self::Angular => "Angular",
            Self::Linear => "Linear",
        }
    }
}

/// Selected origin point and local frame on a component occurrence.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiJointOriginRef {
    pub occurrence: String,
    pub label: String,
    pub local_point: [f64; 3],
    pub normal: [f64; 3],
    pub x_axis: [f64; 3],
}

impl GuiJointOriginRef {
    /// Construct a default Z-normal corner origin reference on `occurrence`.
    ///
    /// Example: `GuiJointOriginRef::corner("Part:1", [0.0, 0.0, 8.0])`
    pub fn corner(occurrence: impl Into<String>, local_point: [f64; 3]) -> Self {
        Self {
            occurrence: occurrence.into(),
            label: "Corner".into(),
            local_point,
            normal: [0.0, 0.0, 1.0],
            x_axis: [1.0, 0.0, 0.0],
        }
    }
}
