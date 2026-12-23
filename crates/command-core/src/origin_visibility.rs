// SPDX-License-Identifier: GPL-2.0-only
//! Document-owned visibility for the seven built-in origin items.

/// A built-in origin item whose visibility belongs to one document.
#[derive(
    Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
pub enum OriginItem {
    YzPlane,
    XzPlane,
    XyPlane,
    XAxis,
    YAxis,
    ZAxis,
    CenterPoint,
}

impl OriginItem {
    /// All origin items in model-browser order; example: `OriginItem::ALL[0]`.
    pub const ALL: [Self; 7] = [
        Self::YzPlane,
        Self::XzPlane,
        Self::XyPlane,
        Self::XAxis,
        Self::YAxis,
        Self::ZAxis,
        Self::CenterPoint,
    ];

    /// Return the model-browser label; example: `OriginItem::XAxis.label()` is `"X Axis"`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::YzPlane => "YZ Plane",
            Self::XzPlane => "XZ Plane",
            Self::XyPlane => "XY Plane",
            Self::XAxis => "X Axis",
            Self::YAxis => "Y Axis",
            Self::ZAxis => "Z Axis",
            Self::CenterPoint => "Center Point",
        }
    }
}

/// Visibility overrides for built-in origin items; defaults are all hidden.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OriginVisibility(std::collections::BTreeSet<OriginItem>);

impl OriginVisibility {
    /// Read one item's state; example: `visibility.is_visible(OriginItem::XyPlane)`.
    pub fn is_visible(&self, item: OriginItem) -> bool {
        self.0.contains(&item)
    }

    /// Change one item and return whether it changed; example: `visibility.set(OriginItem::XAxis, true)`.
    pub fn set(&mut self, item: OriginItem, visible: bool) -> bool {
        if visible {
            self.0.insert(item)
        } else {
            self.0.remove(&item)
        }
    }
}

#[cfg(test)]
#[path = "origin_visibility_tests.rs"]
mod tests;
