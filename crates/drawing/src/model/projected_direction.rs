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
    let eff = match (direction, standard == DRAFTING_ANSI) {
        (ProjectedDirection::Diagonal, _) => return BASE_VIEW_ISO,
        (dir, true) => dir,
        (dir, false) => opposite_direction(dir),
    };
    let Some([above, below, left, right]) = ortho_neighbors(base) else {
        return BASE_VIEW_ISO;
    };
    match eff {
        ProjectedDirection::Above => above,
        ProjectedDirection::Below => below,
        ProjectedDirection::Left => left,
        _ => right,
    }
}

const ORTHO_NEIGHBORS: [(BaseViewOrientation, [BaseViewOrientation; 4]); 6] = [
    (
        BASE_VIEW_FRONT,
        [
            BASE_VIEW_TOP,
            BASE_VIEW_BOTTOM,
            BASE_VIEW_LEFT,
            BASE_VIEW_RIGHT,
        ],
    ),
    (
        BASE_VIEW_BACK,
        [
            BASE_VIEW_TOP,
            BASE_VIEW_BOTTOM,
            BASE_VIEW_RIGHT,
            BASE_VIEW_LEFT,
        ],
    ),
    (
        BASE_VIEW_TOP,
        [
            BASE_VIEW_BACK,
            BASE_VIEW_FRONT,
            BASE_VIEW_LEFT,
            BASE_VIEW_RIGHT,
        ],
    ),
    (
        BASE_VIEW_BOTTOM,
        [
            BASE_VIEW_FRONT,
            BASE_VIEW_BACK,
            BASE_VIEW_LEFT,
            BASE_VIEW_RIGHT,
        ],
    ),
    (
        BASE_VIEW_RIGHT,
        [
            BASE_VIEW_TOP,
            BASE_VIEW_BOTTOM,
            BASE_VIEW_FRONT,
            BASE_VIEW_BACK,
        ],
    ),
    (
        BASE_VIEW_LEFT,
        [
            BASE_VIEW_TOP,
            BASE_VIEW_BOTTOM,
            BASE_VIEW_BACK,
            BASE_VIEW_FRONT,
        ],
    ),
];

fn ortho_neighbors(base: BaseViewOrientation) -> Option<[BaseViewOrientation; 4]> {
    ORTHO_NEIGHBORS
        .iter()
        .find(|(k, _)| *k == base)
        .map(|(_, v)| *v)
}

fn opposite_direction(direction: ProjectedDirection) -> ProjectedDirection {
    match direction {
        ProjectedDirection::Above => ProjectedDirection::Below,
        ProjectedDirection::Below => ProjectedDirection::Above,
        ProjectedDirection::Left => ProjectedDirection::Right,
        ProjectedDirection::Right => ProjectedDirection::Left,
        ProjectedDirection::Diagonal => ProjectedDirection::Diagonal,
    }
}
