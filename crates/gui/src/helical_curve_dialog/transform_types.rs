// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state types for interactive 3D Sketch `3D Transform`.

/// Active handle mode in the 3D Transform in-canvas toolbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialTransformMode {
    #[default]
    All,
    Translation,
    Rotation,
}

impl GuiSpatialTransformMode {
    /// Human-readable label shown in the Mode dropdown.
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Translation => "Translation",
            Self::Rotation => "Rotation",
        }
    }

    /// All modes offered by the Mode dropdown in display order.
    pub const ALL: [Self; 3] = [Self::All, Self::Translation, Self::Rotation];
}

/// Active coordinate space in the 3D Transform in-canvas toolbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialTransformSpace {
    #[default]
    World,
    View,
    Local,
}

impl GuiSpatialTransformSpace {
    /// Human-readable label shown in the Space dropdown.
    pub const fn label(self) -> &'static str {
        match self {
            Self::World => "World",
            Self::View => "View",
            Self::Local => "Local",
        }
    }

    /// All spaces offered by the Space dropdown in display order.
    pub const ALL: [Self; 3] = [Self::World, Self::View, Self::Local];
}

/// Reference picker sub-mode inside 3D Transform.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialTransformPickMode {
    #[default]
    None,
    Locate,
    Orient,
}

/// Active inline numeric fields shown next to the 3D Transform gizmo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialTransformInlineInput {
    #[default]
    None,
    SingleX {
        value: String,
    },
    RotationY {
        value: String,
    },
    PlaneXY {
        x: String,
        y: String,
    },
}

/// Live UI state published by DesktopOwner for 3D Sketch `3D Transform`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSpatialTransformState {
    pub active: bool,
    pub mode: GuiSpatialTransformMode,
    pub space: GuiSpatialTransformSpace,
    pub pick_mode: GuiSpatialTransformPickMode,
    pub has_selection: bool,
    pub gizmo_visible: bool,
    pub triad_origin: [f64; 3],
    pub triad_axes: [[f64; 3]; 3],
    pub drag_tooltip: Option<String>,
    pub inline_input: GuiSpatialTransformInlineInput,
    pub inline_pixel: [i32; 2],
}

impl Default for GuiSpatialTransformState {
    fn default() -> Self {
        Self {
            active: false,
            mode: GuiSpatialTransformMode::All,
            space: GuiSpatialTransformSpace::World,
            pick_mode: GuiSpatialTransformPickMode::None,
            has_selection: false,
            gizmo_visible: false,
            triad_origin: [0.0, 0.0, 0.0],
            triad_axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            drag_tooltip: None,
            inline_input: GuiSpatialTransformInlineInput::None,
            inline_pixel: [0, 0],
        }
    }
}
