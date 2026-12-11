// SPDX-License-Identifier: GPL-2.0-only
//! GUI view-model DTOs for the Part Direct Edit toolbar (#4308).

/// Coordinate frame choice for Direct Edit Rotate operations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DirectEditCoordinateMode {
    #[default]
    Local,
    World,
}

impl DirectEditCoordinateMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Local => "Local",
            Self::World => "World",
        }
    }
}

/// Active manipulation mode in the floating Direct Edit toolbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DirectEditMode {
    #[default]
    Move,
    Size,
    Scale,
    Rotate,
    Delete,
}

impl DirectEditMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Move => "Move",
            Self::Size => "Size",
            Self::Scale => "Scale",
            Self::Rotate => "Rotate",
            Self::Delete => "Delete",
        }
    }
}

/// Scaling mode for Direct Edit Scale operations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DirectEditScaleMode {
    #[default]
    Uniform,
    NonUniform,
}

impl DirectEditScaleMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Uniform => "Uniform",
            Self::NonUniform => "Non Uniform",
        }
    }
}

/// Entity selection filter offered by the Direct Edit toolbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DirectEditSelectionFilter {
    #[default]
    Faces,
    Solids,
}

impl DirectEditSelectionFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::Faces => "Faces",
            Self::Solids => "Solids",
        }
    }
}

/// One typed Direct Edit sub-operation payload.
#[derive(Clone, Debug, PartialEq)]
pub enum DirectEditOperationKind {
    Move {
        filter: DirectEditSelectionFilter,
        faces: Vec<Vec<u8>>,
        translation: [f64; 3],
    },
    Size {
        faces: Vec<Vec<u8>>,
        offset: f64,
    },
    Scale {
        mode: DirectEditScaleMode,
        uniform: f64,
        factors: [f64; 3],
    },
    Rotate {
        filter: DirectEditSelectionFilter,
        faces: Vec<Vec<u8>>,
        coordinate: DirectEditCoordinateMode,
        origin: [f64; 3],
        axis: [f64; 3],
        angle_deg: f64,
    },
    Delete {
        faces: Vec<Vec<u8>>,
    },
}

impl DirectEditOperationKind {
    pub fn mode(&self) -> DirectEditMode {
        match self {
            Self::Move { .. } => DirectEditMode::Move,
            Self::Size { .. } => DirectEditMode::Size,
            Self::Scale { .. } => DirectEditMode::Scale,
            Self::Rotate { .. } => DirectEditMode::Rotate,
            Self::Delete { .. } => DirectEditMode::Delete,
        }
    }
}

/// One named sub-operation stored inside a Direct Edit session.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectEditOperation {
    pub name: String,
    pub kind: DirectEditOperationKind,
}
