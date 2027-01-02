// SPDX-License-Identifier: GPL-2.0-only
//! Rolled edges: a fillet that leaves a panel along a curve, and a flange that continues it (#4405).
//!
//! Fillet Flange, Tube Flange, and Panel Gap are three uses of this one engine. They differ only in
//! the place of the ball. A tube gives the contact line on the panel. A fillet flange gives a wall
//! through the curve, and the ball touches the wall and the panel. A panel gap has two walls at the
//! two sides of the gap. The ball solver, the section functions, and the section along a rail are
//! those of the surface fillet (ADR-0051).
mod ball_place;
mod panel_ends;
mod panel_trim;
mod roll_rail;
mod roll_section;
mod roll_sizes;
mod roll_surfaces;
mod rules;
mod wall;

pub(crate) use roll_sizes::NewSize;
pub use roll_sizes::RollLaw;
pub use roll_surfaces::build_rolled_edge;
pub(crate) use rules::RollSize;

use super::surface_fillet::{FilletTrimType, SurfaceFilletMode};
use crate::{
    feature::non_parametric_base::BrepBodyModel,
    surfacing::{NurbsCurve3D, primary_surfaces::NurbsSurfacePatch},
};
use serde::{Deserialize, Serialize};

/// Which surface of a rolled edge an operation makes. Each one is a body of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RollPiece {
    /// The fillet or the tube of the side with this number.
    #[default]
    FirstRoll,
    FirstFlange,
    SecondRoll,
    SecondFlange,
    /// The ruled surface between the ends of the two flanges.
    Closeout,
    /// The temporary wall of a fillet flange.
    Wall,
    /// The panel of the first side without the part that the roll replaces.
    FirstPanel,
    SecondPanel,
}

/// Where the ball of a roll is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RollStart {
    /// The ball touches the panel at the curve.
    Contact,
    /// The ball touches the panel and a wall through the curve.
    Wall(RollWall),
}

/// The reference direction of a wall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WallDirection {
    /// The normal of the panel at each place of the curve.
    #[default]
    Normal,
    /// One direction, for example the direction of a die.
    Draft([f64; 3]),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RollWall {
    pub direction: WallDirection,
    /// The turn of the wall about the curve in degrees, positive to the outside of the boundary.
    pub angle: RollLaw,
    /// The wall goes to the other side of the panel.
    pub flip: bool,
}

/// What the size of a section measures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RollMeasure {
    /// The radius of the ball.
    #[default]
    Radius,
    /// The radius of curvature in the middle of the section.
    CenterRadius,
    /// The distance from the contact line to the place where the two section tangents meet.
    TangentOffset,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RollSection {
    pub mode: SurfaceFilletMode,
    pub measure: RollMeasure,
    /// The size in cm along the curve.
    pub size: RollLaw,
    pub form_factor: f64,
    /// A tube goes to the other side of the panel. A fillet with a wall goes to the other side of
    /// the wall.
    pub flip: bool,
}

/// Where the arc of a roll ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RollEnd {
    /// After the turn that the angle gives.
    #[default]
    Sweep,
    /// At the wall.
    Tangent,
    /// Where the flange has the angle to this pull direction.
    Draft([f64; 3]),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RollFlange {
    pub create: bool,
    pub end: RollEnd,
    /// Degrees along the curve.
    pub angle: RollLaw,
    /// The length in cm along the curve.
    pub length: RollLaw,
    /// The roll turns back across the curve.
    pub flip: bool,
}

/// One roll with its flange, along curves on one panel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RollSide {
    pub panel: NurbsSurfacePatch,
    /// The trimmed panel. A panel without an effective trim has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panel_body: Option<Box<BrepBodyModel>>,
    pub curves: Vec<NurbsCurve3D>,
    pub start: RollStart,
    pub section: RollSection,
    pub flange: RollFlange,
    /// The part of the curves that has a roll, as fractions of their length.
    pub range: [f64; 2],
}

/// The gap between the two sides of a panel gap.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RollGap {
    /// The distance in cm between the two walls.
    pub distance: RollLaw,
    /// The curve is in the middle of the gap, and not at the edge of it.
    pub is_centered: bool,
    /// The secondary side has the offset, and not the primary side.
    pub flip: bool,
    /// Add a surface between the ends of the two flanges.
    pub closeout: bool,
}

/// The law that the station fields of the panel edit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RollVariable {
    #[default]
    Radius,
    Length,
    Angle,
    WallAngle,
}

/// A rolled edge with one side, or a panel gap with two sides.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RolledEdgeSpec {
    /// The sides; the two sides of a divided panel have the same panel and the same curves.
    pub sides: Vec<RollSide>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<RollGap>,
    pub trim: FilletTrimType,
    #[serde(default)]
    pub show_wall: bool,
    #[serde(default)]
    pub variable: RollVariable,
    /// The selection also takes the curves that continue the selected ones.
    #[serde(default)]
    pub chain: bool,
    #[serde(default)]
    pub piece: RollPiece,
}

impl RolledEdgeSpec {
    /// The surfaces that the rolled edge has besides its first roll, in a constant order.
    ///
    /// Example: `let has_flange = spec.other_pieces().contains(&RollPiece::FirstFlange);`
    pub fn other_pieces(&self) -> Vec<RollPiece> {
        use RollPiece::*;
        let flange = |side: usize| self.sides.get(side).is_some_and(|it| it.flange.create);
        let trims = self.trim == FilletTrimType::Automatic;
        let closes = self.gap.as_ref().is_some_and(|gap| gap.closeout);
        let all = [
            (FirstFlange, flange(0)),
            (SecondRoll, self.sides.len() > 1),
            (SecondFlange, flange(1)),
            (Closeout, closes),
            (Wall, self.show_wall),
            (FirstPanel, trims),
            (SecondPanel, trims && self.has_two_panels()),
        ];
        let used = all.into_iter().filter(|(_, is_used)| *is_used);
        used.map(|(piece, _)| piece).collect()
    }

    /// The same rolled edge as the operation that makes `piece`.
    ///
    /// Example: `let flange = spec.with_piece(RollPiece::FirstFlange);`
    pub fn with_piece(&self, piece: RollPiece) -> Self {
        Self {
            piece,
            ..self.clone()
        }
    }

    /// The two sides of a gap are on two panels that meet, and not on one panel that it divides.
    /// Two parts of one trimmed surface are also two panels.
    pub(crate) fn has_two_panels(&self) -> bool {
        let [first, second] = &self.sides[..] else {
            return false;
        };
        first.panel != second.panel
            || first.panel_body != second.panel_body
            || first.curves != second.curves
    }
}

#[cfg(test)]
#[path = "edge_roll_tests.rs"]
mod tests;
