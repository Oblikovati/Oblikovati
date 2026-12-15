// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model enums and geometry helpers for 3D Spatial Sketch dialogs (#4308).

use oblikovati_foundation::Vec3;

const AXIS_DIRECTION_MIN_LEN: f64 = 1e-12;

/// Principal coordinate axis or plane for a 3D sketch axis/plane-alignment command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSpatialAxis {
    X,
    Y,
    Z,
    Xy,
    Yz,
    Xz,
}

impl GuiSpatialAxis {
    /// Short display label (`X`, `Y`, `Z`, `XY`, `YZ`, `XZ`).
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
            Self::Xy => "XY",
            Self::Yz => "YZ",
            Self::Xz => "XZ",
        }
    }
}

/// Direction choice for 3D Sketch Project To Surface along a principal origin axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSpatialProjectDirection {
    OriginX,
    OriginY,
    OriginZ,
}

impl GuiSpatialProjectDirection {
    /// Display label in the dialog and browser.
    pub fn label(self) -> &'static str {
        match self {
            Self::OriginX => "X Axis",
            Self::OriginY => "Y Axis",
            Self::OriginZ => "Z Axis",
        }
    }
}

/// Geometry creation choice for 3D Sketch Insert -> Points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialPointImportMode {
    #[default]
    CreatePoints,
    CreateLines,
    CreateSpline,
}

impl GuiSpatialPointImportMode {
    /// Ordered radio choices displayed in File Open Options -> Import Options.
    pub const ALL: [Self; 3] = [Self::CreatePoints, Self::CreateLines, Self::CreateSpline];

    /// User-facing radio label for this import mode.
    pub fn label(self) -> &'static str {
        match self {
            Self::CreatePoints => "Create points",
            Self::CreateLines => "Create lines",
            Self::CreateSpline => "Create spline",
        }
    }
}

/// Coordinate system selector for 3D Sketch Equation Curve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialEquationCoordinateSystem {
    #[default]
    Cartesian,
    Cylindrical,
    Spherical,
}

impl GuiSpatialEquationCoordinateSystem {
    /// Ordered selector items for the coordinate-system combo box.
    pub const ALL: [Self; 3] = [Self::Cartesian, Self::Cylindrical, Self::Spherical];

    /// Display label in the coordinate-system selector.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Cartesian => "Cartesian",
            Self::Cylindrical => "Cylindrical",
            Self::Spherical => "Spherical",
        }
    }

    /// Labels for the three parametric equation input fields.
    pub const fn field_labels(self) -> [&'static str; 3] {
        match self {
            Self::Cartesian => ["x(t)", "y(t)", "z(t)"],
            Self::Cylindrical => ["r(t)", "θ(t)", "z(t)"],
            Self::Spherical => ["r(t)", "φ(t)", "θ(t)"],
        }
    }
}

/// Compute a deterministic default helix start point perpendicular to `[axis_start, axis_end]`.
///
/// Example: `default_helix_start_point([0.0, 0.0, 0.0], [0.0, 0.0, 10.0], 2.0)`
pub fn default_helix_start_point(
    axis_start: [f64; 3],
    axis_end: [f64; 3],
    diameter: f64,
) -> Option<[f64; 3]> {
    let axis_vec = Vec3::sub(axis_end, axis_start);
    let axis_len = Vec3::norm(axis_vec);
    if !axis_len.is_finite()
        || axis_len <= AXIS_DIRECTION_MIN_LEN
        || !diameter.is_finite()
        || diameter <= 0.0
    {
        return None;
    }
    let axis = Vec3::scale(axis_vec, 1.0 / axis_len);
    let ref_vec = if axis[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let radial = Vec3::cross(axis, ref_vec);
    let radial_len = Vec3::norm(radial);
    if !radial_len.is_finite() || radial_len <= AXIS_DIRECTION_MIN_LEN {
        return None;
    }
    Some(Vec3::add(
        axis_start,
        Vec3::scale(radial, (diameter * 0.5) / radial_len),
    ))
}
