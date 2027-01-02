// SPDX-License-Identifier: GPL-2.0-only
//! The subdivision tools, which read the cages of one or more bodies as one cage (#4405).
use super::{CageTargets, picked_cages::PickedCages};
use crate::surfacing::subd::{
    BorderStrip, BridgePath, BridgeShape, CageExtrusion, CageSmoothing, CurveAlignment, EdgeBevel,
    EdgeInsertion, EdgePlane, HoleFill, SubdCage, SubdError, SurfaceAlignment, ThickenBorder,
    VertexWeld,
};
use serde::{Deserialize, Serialize};

/// The number of a source body, and the number of a part of its cage. An edge has the number of its
/// first use in the order of the faces.
pub type CagePick = [usize; 2];

/// A place on an edge of a source cage, from 0 at its first vertex to 1 at its second vertex.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CageCutPoint {
    pub edge: CagePick,
    pub at: f64,
}

/// How a bridge goes from its first side to its second side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BridgeProfile {
    #[default]
    Linear,
    /// Tangent to the faces beside the two sides.
    Blend,
    /// Along the curve of the feature.
    Path,
}

/// The form of a bridge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BridgeForm {
    pub profile: BridgeProfile,
    pub rotation_deg: f64,
    /// The sides that start at their other end.
    pub flips: [bool; 2],
}

impl BridgeForm {
    /// The form of the bridges between faces that were made before they had a profile.
    const fn blend() -> Self {
        Self {
            profile: BridgeProfile::Blend,
            rotation_deg: 0.0,
            flips: [false; 2],
        }
    }

    /// The rotation of a bridge between faces. Their holes always look at each other, thus a side
    /// has no other direction.
    fn checked_rotation(self) -> Result<f64, SubdError> {
        let Self {
            rotation_deg,
            flips,
            ..
        } = self;
        if flips == [false; 2] && (-180.0..=180.0).contains(&rotation_deg) {
            return Ok(rotation_deg);
        }
        Err(SubdError::InvalidCage(format!(
            "bridge between faces with the flips {flips:?} and the rotation {rotation_deg} deg, \
             expected no flip and -180 to 180 deg"
        )))
    }

    fn strip(self, rows: usize, targets: &CageTargets) -> Result<BorderStrip<'_>, SubdError> {
        Ok(BorderStrip {
            rows,
            rotation_deg: self.rotation_deg,
            flips: self.flips,
            shape: self.shape(targets)?,
        })
    }

    fn shape(self, targets: &CageTargets) -> Result<BridgeShape<'_>, SubdError> {
        Ok(match self.profile {
            BridgeProfile::Linear => BridgeShape::Straight,
            BridgeProfile::Blend => BridgeShape::Blend,
            BridgeProfile::Path => BridgeShape::Along(targets.curve()?),
        })
    }
}

/// The operation of a subdivision tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "operation",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CageTool {
    AlignToCurve {
        vertices: Vec<CagePick>,
        alignment: CurveAlignment,
    },
    AlignToSurface {
        vertices: Vec<CagePick>,
        alignment: SurfaceAlignment,
    },
    Bevel {
        edges: Vec<CagePick>,
        bevel: EdgeBevel,
    },
    BridgeEdges {
        sides: [Vec<CagePick>; 2],
        rows: usize,
        #[serde(default)]
        form: BridgeForm,
    },
    BridgeFaces {
        sides: [Vec<CagePick>; 2],
        rows: usize,
        #[serde(default = "BridgeForm::blend")]
        form: BridgeForm,
    },
    Crease {
        edges: Vec<CagePick>,
        sharpness: f64,
    },
    Cut {
        path: Vec<CageCutPoint>,
    },
    Delete {
        faces: Vec<CagePick>,
    },
    Extract {
        faces: Vec<CagePick>,
    },
    Extrude {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        faces: Vec<CagePick>,
        /// Edges of the border, each of which makes a new face.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        edges: Vec<CagePick>,
        #[serde(flatten)]
        extrusion: CageExtrusion,
        /// The new faces are a body of their own.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_new_body: bool,
    },
    FillHole {
        edges: Vec<CagePick>,
        fill: HoleFill,
    },
    InsertEdge {
        edges: Vec<CagePick>,
        insertion: EdgeInsertion,
    },
    Planarize {
        edges: Vec<CagePick>,
        plane: EdgePlane,
    },
    Smooth {
        vertices: Vec<CagePick>,
        mode: CageSmoothing,
        strength: f64,
    },
    /// Put the vertices near the symmetry plane on it, for a surface without a bend there.
    SymmetryAlign {
        tolerance_cm: f64,
    },
    Thicken {
        thickness_cm: f64,
        has_creases: bool,
    },
    Unweld {
        edges: Vec<CagePick>,
    },
    Weld {
        sides: [Vec<CagePick>; 2],
        weld: VertexWeld,
    },
}

impl CageTool {
    /// The selected edges of a tool that takes one group of edges.
    fn picked_edges(&self) -> Option<&[CagePick]> {
        match self {
            Self::Bevel { edges, .. }
            | Self::Crease { edges, .. }
            | Self::FillHole { edges, .. }
            | Self::InsertEdge { edges, .. }
            | Self::Planarize { edges, .. }
            | Self::Unweld { edges } => Some(edges),
            _ => None,
        }
    }
}

/// A subdivision tool, and which part of its result the feature has.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CageToolUse {
    pub tool: CageTool,
    /// Also the edges that go on from the selected edges.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub picks_loops: bool,
    /// One separate piece of the result. Without it, the feature has all pieces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piece: Option<usize>,
}

impl CageToolUse {
    /// The cage that the tool makes from the cages of its source bodies.
    ///
    /// # Example
    /// ```ignore
    /// let made = tool.changed(&[cage], &CageTargets::default())?;
    /// ```
    pub(crate) fn changed(
        &self,
        cages: &[SubdCage],
        targets: &CageTargets,
    ) -> Result<SubdCage, SubdError> {
        let picked = PickedCages::new(cages);
        let made = self.complete(&picked, targets)?;
        let Some(number) = self.piece else {
            return Ok(made);
        };
        let pieces = made.pieces();
        let piece = pieces.get(number).ok_or_else(|| {
            let count = pieces.len();
            SubdError::InvalidCage(format!("piece {number}, expected less than {count}"))
        })?;
        made.only_faces(piece)
    }

    fn complete(
        &self,
        picked: &PickedCages<'_>,
        targets: &CageTargets,
    ) -> Result<SubdCage, SubdError> {
        let Some(picks) = self.tool.picked_edges() else {
            return changed_parts(&self.tool, picked, targets);
        };
        let cage = &picked.cage;
        let edges = match self.picks_loops {
            true => cage.with_edge_loops(&picked.edges(picks)?),
            false => picked.edges(picks)?,
        };
        changed_edges(&self.tool, cage, &edges)
    }
}

/// The tools that select one group of edges.
fn changed_edges(
    tool: &CageTool,
    cage: &SubdCage,
    edges: &[[usize; 2]],
) -> Result<SubdCage, SubdError> {
    match tool {
        CageTool::Bevel { bevel, .. } => cage.beveled(edges, *bevel),
        CageTool::FillHole { fill, .. } => cage.with_filled_holes(edges, *fill),
        CageTool::Planarize { plane, .. } => cage.planarized(edges, *plane),
        CageTool::InsertEdge { insertion, .. } => cage.with_inserted_edges(edges, *insertion),
        CageTool::Crease { sharpness, .. } => cage.creased(edges, *sharpness),
        _ => cage.unwelded(edges),
    }
}

type Changed = Result<SubdCage, SubdError>;

/// The tools that do not select edges, and those that connect two sides.
fn changed_parts(
    tool: &CageTool,
    picked: &PickedCages<'_>,
    targets: &CageTargets,
) -> Result<SubdCage, SubdError> {
    let cage = &picked.cage;
    match tool {
        CageTool::Delete { faces } => cage.without_faces(&picked.faces(faces)?),
        CageTool::Extract { faces } => cage.only_faces(&picked.faces(faces)?),
        CageTool::Extrude { .. } => extruded(tool, picked),
        CageTool::Cut { path } => cage.cut_along(&picked.places(path)?),
        CageTool::Smooth { .. } | CageTool::Thicken { .. } => changed_form(tool, picked),
        CageTool::BridgeFaces { .. } | CageTool::BridgeEdges { .. } => {
            bridged_sides(tool, picked, targets)
        }
        CageTool::Weld { sides, weld } => welded_sides(picked, sides, *weld),
        other => placed_on_target(other, picked, targets),
    }
}

/// The reason for a tool that came to a function for other tools.
fn wrong_tool<T>(tool: &CageTool, expected: &str) -> Result<T, SubdError> {
    Err(SubdError::InvalidCage(format!(
        "{tool:?}, expected {expected}"
    )))
}

fn changed_form(tool: &CageTool, picked: &PickedCages<'_>) -> Result<SubdCage, SubdError> {
    let cage = &picked.cage;
    match tool {
        CageTool::Smooth {
            vertices,
            mode,
            strength,
        } => cage.smoothed(&picked.vertices(vertices)?, *mode, *strength),
        CageTool::Thicken {
            thickness_cm,
            has_creases,
        } => cage.thickened(*thickness_cm, None, border_of(*has_creases)),
        other => wrong_tool(other, "a tool that changes the form"),
    }
}

fn extruded(tool: &CageTool, picked: &PickedCages<'_>) -> Result<SubdCage, SubdError> {
    let CageTool::Extrude {
        faces,
        edges,
        extrusion,
        is_new_body,
    } = tool
    else {
        return wrong_tool(tool, "an extrusion");
    };
    if *is_new_body && !faces.is_empty() {
        let reason = format!("{} faces as a new body, expected only edges", faces.len());
        return Err(SubdError::InvalidCage(reason));
    }
    extruded_parts(picked, [faces, edges], (*extrusion, *is_new_body))
}

fn extruded_parts(
    picked: &PickedCages<'_>,
    [faces, edges]: [&[CagePick]; 2],
    (extrusion, is_new_body): (CageExtrusion, bool),
) -> Result<SubdCage, SubdError> {
    if edges.is_empty() {
        return picked.cage.extruded_faces(&picked.faces(faces)?, extrusion);
    }
    let edges = picked.edges(edges)?;
    let made = picked.cage.extruded_edges(&edges, extrusion, is_new_body)?;
    // The new faces of the edges do not change the numbers of the other parts.
    match faces.is_empty() {
        true => Ok(made),
        false => made.extruded_faces(&picked.faces(faces)?, extrusion),
    }
}

/// The tools that move parts of a cage to other geometry.
fn placed_on_target(tool: &CageTool, picked: &PickedCages<'_>, targets: &CageTargets) -> Changed {
    let cage = &picked.cage;
    match tool {
        CageTool::AlignToCurve {
            vertices,
            alignment,
        } => cage.aligned_to_curve(&picked.vertices(vertices)?, targets.curve()?, *alignment),
        CageTool::AlignToSurface {
            vertices,
            alignment,
        } => cage.aligned_to_surface(&picked.vertices(vertices)?, targets.surface()?, *alignment),
        CageTool::SymmetryAlign { tolerance_cm } => {
            cage.aligned_to_plane(targets.plane()?, *tolerance_cm)
        }
        other => wrong_tool(other, "a tool with a target"),
    }
}

const fn border_of(has_creases: bool) -> ThickenBorder {
    match has_creases {
        true => ThickenBorder::Sharp,
        false => ThickenBorder::Soft,
    }
}

fn bridged_sides(tool: &CageTool, picked: &PickedCages<'_>, targets: &CageTargets) -> Changed {
    match tool {
        CageTool::BridgeFaces { sides, rows, form } => {
            let [first, second] = sides;
            let sides = [picked.faces(first)?, picked.faces(second)?];
            let rotation = form.checked_rotation()?;
            let path = BridgePath {
                rows: *rows,
                twists: picked.cage.nearest_twists(&sides[0], rotation)?,
            };
            picked.cage.bridged(&sides, path, form.shape(targets)?)
        }
        CageTool::BridgeEdges { sides, rows, form } => {
            let sides = [picked.edges(&sides[0])?, picked.edges(&sides[1])?];
            let strip = form.strip(*rows, targets)?;
            picked.cage.bridged_borders([&sides[0], &sides[1]], strip)
        }
        other => wrong_tool(other, "a bridge"),
    }
}

/// A weld with a tolerance finds the edges itself.
fn welded_sides(
    picked: &PickedCages<'_>,
    [first, second]: &[Vec<CagePick>; 2],
    weld: VertexWeld,
) -> Result<SubdCage, SubdError> {
    if let VertexWeld::Within { tolerance_cm } = weld {
        return picked.cage.with_near_borders_welded(tolerance_cm);
    }
    let sides = [&picked.edges(first)?, &picked.edges(second)?];
    picked
        .cage
        .welded_borders(sides.map(|side| &side[..]), weld)
}

#[cfg(test)]
#[path = "cage_tool_tests.rs"]
mod tests;
