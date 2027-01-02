// SPDX-License-Identifier: GPL-2.0-only
//! The planes, the axes, and the center that each user coordinate system has (#4432).
use super::{ucs::ResolvedUcs, work_axis::WorkAxisLine};
use crate::sketch::SketchPlane;

/// A plane of a coordinate system.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum UcsPlane {
    Yz,
    Xz,
    Xy,
}

/// An axis of a coordinate system.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum UcsAxis {
    X,
    Y,
    Z,
}

/// One item of a coordinate system that a feature or a sketch can use.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UcsMember {
    Plane(UcsPlane),
    Axis(UcsAxis),
    Center,
}

impl UcsMember {
    /// Each item with the end of its reference and its name in the browser.
    pub(crate) const ALL: [(Self, &'static str, &'static str); 7] = [
        (Self::Plane(UcsPlane::Yz), "plane/yz", "YZ Plane"),
        (Self::Plane(UcsPlane::Xz), "plane/xz", "XZ Plane"),
        (Self::Plane(UcsPlane::Xy), "plane/xy", "XY Plane"),
        (Self::Axis(UcsAxis::X), "axis/x", "X Axis"),
        (Self::Axis(UcsAxis::Y), "axis/y", "Y Axis"),
        (Self::Axis(UcsAxis::Z), "axis/z", "Z Axis"),
        (Self::Center, "point/center", "Center Point"),
    ];

    /// The item that `name` tells; a relationship writes a plane as `xy`.
    /// Example: `UcsMember::parse("plane/xy")` is the XY plane.
    pub fn parse(name: &str) -> Option<Self> {
        let is_named = |full: &str| full == name || full.strip_prefix("plane/") == Some(name);
        let mut all = Self::ALL.into_iter();
        all.find_map(|(member, full, _)| is_named(full).then_some(member))
    }

    pub(crate) fn label(self) -> &'static str {
        let mut all = Self::ALL.into_iter();
        let label = all.find_map(|(member, _, label)| (member == self).then_some(label));
        label.unwrap_or_default()
    }
}

impl ResolvedUcs {
    /// The current frame of one of the planes; example: `ucs.plane(UcsPlane::Xy)?`.
    pub fn plane(&self, plane: UcsPlane) -> Result<SketchPlane, String> {
        match plane {
            UcsPlane::Yz => self.yz_plane(),
            UcsPlane::Xz => self.xz_plane(),
            UcsPlane::Xy => self.xy_plane(),
        }
    }

    /// The current line of one of the axes; example: `ucs.axis(UcsAxis::X)?`.
    pub fn axis(&self, axis: UcsAxis) -> Result<WorkAxisLine, String> {
        match axis {
            UcsAxis::X => self.x_axis(),
            UcsAxis::Y => self.y_axis(),
            UcsAxis::Z => self.z_axis(),
        }
    }
}
