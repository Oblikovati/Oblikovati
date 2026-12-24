// SPDX-License-Identifier: GPL-2.0-only
//! Projected drawing view directions and third-/first-angle orientation lookup.
use oblikovati_api::types::{
    BASE_VIEW_BACK, BASE_VIEW_BOTTOM, BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_LEFT,
    BASE_VIEW_RIGHT, BASE_VIEW_TOP, BaseViewOrientation, DRAFTING_ANSI, DraftingStandard,
};

/// Orthographic or isometric projection direction relative to a parent base view on the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectedDirection {
    Above,
    Below,
    Left,
    Right,
    Diagonal,
}

impl ProjectedDirection {
    /// Parse a direction name; the API says "up" and "down" for above and below.
    /// Example: `ProjectedDirection::parse("below")`.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "above" | "up" => Self::Above,
            "below" | "down" => Self::Below,
            "left" => Self::Left,
            "right" => Self::Right,
            "iso" | "diagonal" => Self::Diagonal,
            _ => return None,
        })
    }

    /// The name that `parse` reads and that the drawing keeps.
    /// Example: `ProjectedDirection::Above.name()`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Above => "above",
            Self::Below => "below",
            Self::Left => "left",
            Self::Right => "right",
            Self::Diagonal => "iso",
        }
    }

    /// Infer the dominant projection direction from a base center to a child center in sheet mm.
    pub fn from_offset(base: [f64; 2], child: [f64; 2]) -> Self {
        let [dx, dy] = [child[0] - base[0], child[1] - base[1]];
        let [ax, ay] = [dx.abs(), dy.abs()];
        if ax.min(ay) > 0.45 * ax.max(ay) && ax.max(ay) > 1. {
            return Self::Diagonal;
        }
        if ay >= ax {
            if dy < 0. { Self::Below } else { Self::Above }
        } else if dx < 0. {
            Self::Left
        } else {
            Self::Right
        }
    }
}

/// Compute the orthographic orientation of a projected child view from its base view.
pub fn projected_orientation(
    base: BaseViewOrientation,
    direction: ProjectedDirection,
    standard: DraftingStandard,
) -> BaseViewOrientation {
    if direction == ProjectedDirection::Diagonal {
        return BASE_VIEW_ISO;
    }
    let third_angle = standard == DRAFTING_ANSI;
    let effective = if third_angle {
        direction
    } else {
        match direction {
            ProjectedDirection::Above => ProjectedDirection::Below,
            ProjectedDirection::Below => ProjectedDirection::Above,
            ProjectedDirection::Left => ProjectedDirection::Right,
            ProjectedDirection::Right => ProjectedDirection::Left,
            ProjectedDirection::Diagonal => ProjectedDirection::Diagonal,
        }
    };
    match (base, effective) {
        (BASE_VIEW_FRONT, ProjectedDirection::Above) => BASE_VIEW_TOP,
        (BASE_VIEW_FRONT, ProjectedDirection::Below) => BASE_VIEW_BOTTOM,
        (BASE_VIEW_FRONT, ProjectedDirection::Left) => BASE_VIEW_LEFT,
        (BASE_VIEW_FRONT, ProjectedDirection::Right) => BASE_VIEW_RIGHT,
        (BASE_VIEW_BACK, ProjectedDirection::Above) => BASE_VIEW_TOP,
        (BASE_VIEW_BACK, ProjectedDirection::Below) => BASE_VIEW_BOTTOM,
        (BASE_VIEW_BACK, ProjectedDirection::Left) => BASE_VIEW_RIGHT,
        (BASE_VIEW_BACK, ProjectedDirection::Right) => BASE_VIEW_LEFT,
        (BASE_VIEW_TOP, ProjectedDirection::Above) => BASE_VIEW_BACK,
        (BASE_VIEW_TOP, ProjectedDirection::Below) => BASE_VIEW_FRONT,
        (BASE_VIEW_TOP, ProjectedDirection::Left) => BASE_VIEW_LEFT,
        (BASE_VIEW_TOP, ProjectedDirection::Right) => BASE_VIEW_RIGHT,
        (BASE_VIEW_BOTTOM, ProjectedDirection::Above) => BASE_VIEW_FRONT,
        (BASE_VIEW_BOTTOM, ProjectedDirection::Below) => BASE_VIEW_BACK,
        (BASE_VIEW_BOTTOM, ProjectedDirection::Left) => BASE_VIEW_LEFT,
        (BASE_VIEW_BOTTOM, ProjectedDirection::Right) => BASE_VIEW_RIGHT,
        (BASE_VIEW_RIGHT, ProjectedDirection::Above) => BASE_VIEW_TOP,
        (BASE_VIEW_RIGHT, ProjectedDirection::Below) => BASE_VIEW_BOTTOM,
        (BASE_VIEW_RIGHT, ProjectedDirection::Left) => BASE_VIEW_FRONT,
        (BASE_VIEW_RIGHT, ProjectedDirection::Right) => BASE_VIEW_BACK,
        (BASE_VIEW_LEFT, ProjectedDirection::Above) => BASE_VIEW_TOP,
        (BASE_VIEW_LEFT, ProjectedDirection::Below) => BASE_VIEW_BOTTOM,
        (BASE_VIEW_LEFT, ProjectedDirection::Left) => BASE_VIEW_BACK,
        (BASE_VIEW_LEFT, ProjectedDirection::Right) => BASE_VIEW_FRONT,
        _ => BASE_VIEW_ISO,
    }
}
