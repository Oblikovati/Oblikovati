// SPDX-License-Identifier: GPL-2.0-only
//! The subdivision tools, which read the cages of one or more bodies as one cage (#4405).
use crate::surfacing::subd::{
    BridgePath, CageSmoothing, EdgeBevel, EdgeInsertion, EdgePlane, HoleFill, SubdCage, SubdError,
    ThickenBorder, VertexWeld,
};
use serde::{Deserialize, Serialize};

/// The number of a source body, and the number of a part of its cage. An edge has the number of its
/// first use in the order of the faces.
pub type CagePick = [usize; 2];

/// The operation of a subdivision tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "operation",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CageTool {
    Bevel {
        edges: Vec<CagePick>,
        bevel: EdgeBevel,
    },
    BridgeEdges {
        sides: [Vec<CagePick>; 2],
        rows: usize,
    },
    BridgeFaces {
        sides: [Vec<CagePick>; 2],
        rows: usize,
    },
    Crease {
        edges: Vec<CagePick>,
        sharpness: f64,
    },
    Delete {
        faces: Vec<CagePick>,
    },
    Extract {
        faces: Vec<CagePick>,
    },
    Extrude {
        faces: Vec<CagePick>,
        distance_cm: f64,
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
    /// let made = tool.changed(&[cage])?;
    /// ```
    pub(crate) fn changed(&self, cages: &[SubdCage]) -> Result<SubdCage, SubdError> {
        let picked = PickedCages::new(cages);
        let made = self.complete(&picked)?;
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

    fn complete(&self, picked: &PickedCages<'_>) -> Result<SubdCage, SubdError> {
        let Some(picks) = self.tool.picked_edges() else {
            return changed_parts(&self.tool, picked);
        };
        let cage = &picked.cage;
        let edges = match self.picks_loops {
            true => cage.with_edge_loops(&picked.edges(picks)?),
            false => picked.edges(picks)?,
        };
        match &self.tool {
            CageTool::Bevel { bevel, .. } => cage.beveled(&edges, *bevel),
            CageTool::FillHole { fill, .. } => cage.with_filled_holes(&edges, *fill),
            CageTool::Planarize { plane, .. } => cage.planarized(&edges, *plane),
            CageTool::InsertEdge { insertion, .. } => cage.with_inserted_edges(&edges, *insertion),
            CageTool::Crease { sharpness, .. } => cage.creased(&edges, *sharpness),
            _ => cage.unwelded(&edges),
        }
    }
}

/// The tools that do not select edges, and those that connect two sides.
fn changed_parts(tool: &CageTool, picked: &PickedCages<'_>) -> Result<SubdCage, SubdError> {
    let cage = &picked.cage;
    match tool {
        CageTool::Delete { faces } => cage.without_faces(&picked.faces(faces)?),
        CageTool::Extract { faces } => cage.only_faces(&picked.faces(faces)?),
        CageTool::Extrude { faces, distance_cm } => {
            cage.extruded_faces(&picked.faces(faces)?, *distance_cm)
        }
        CageTool::Smooth {
            vertices,
            mode,
            strength,
        } => cage.smoothed(&picked.vertices(vertices)?, *mode, *strength),
        CageTool::Thicken {
            thickness_cm,
            has_creases,
        } => cage.thickened(*thickness_cm, None, border_of(*has_creases)),
        other => connected_sides(other, picked),
    }
}

const fn border_of(has_creases: bool) -> ThickenBorder {
    match has_creases {
        true => ThickenBorder::Sharp,
        false => ThickenBorder::Soft,
    }
}

fn connected_sides(tool: &CageTool, picked: &PickedCages<'_>) -> Result<SubdCage, SubdError> {
    let cage = &picked.cage;
    match tool {
        CageTool::BridgeFaces {
            sides: [first, second],
            rows,
        } => {
            let sides = [picked.faces(first)?, picked.faces(second)?];
            cage.bridged(&sides, straight_path(*rows))
        }
        CageTool::BridgeEdges {
            sides: [first, second],
            rows,
        } => cage.bridged_borders([&picked.edges(first)?, &picked.edges(second)?], *rows),
        CageTool::Weld { sides, weld } => welded_sides(picked, sides, *weld),
        other => Err(SubdError::InvalidCage(format!(
            "{other:?}, expected a tool that connects two sides"
        ))),
    }
}

const fn straight_path(rows: usize) -> BridgePath {
    BridgePath { rows, twists: 0.0 }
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

/// The cages of the sources as one cage, in which each part has another number.
struct PickedCages<'a> {
    sources: &'a [SubdCage],
    cage: SubdCage,
}

impl<'a> PickedCages<'a> {
    fn new(sources: &'a [SubdCage]) -> Self {
        Self {
            sources,
            cage: SubdCage::joined(sources),
        }
    }

    fn source(&self, body: usize) -> Result<&'a SubdCage, SubdError> {
        self.sources.get(body).ok_or_else(|| {
            let count = self.sources.len();
            SubdError::InvalidCage(format!("body {body}, expected less than {count}"))
        })
    }

    /// The numbers of `count` parts of each source after the parts of the sources before it.
    fn numbers(
        &self,
        picks: &[CagePick],
        count: impl Fn(&SubdCage) -> usize,
    ) -> Result<Vec<usize>, SubdError> {
        let number = |[body, part]: &CagePick| {
            let own = count(self.source(*body)?);
            if *part >= own {
                let reason = format!("part {part} of body {body}, expected less than {own}");
                return Err(SubdError::InvalidCage(reason));
            }
            Ok(part + self.sources[..*body].iter().map(&count).sum::<usize>())
        };
        picks.iter().map(number).collect()
    }

    fn faces(&self, picks: &[CagePick]) -> Result<Vec<usize>, SubdError> {
        self.numbers(picks, |cage| cage.faces.len())
    }

    fn vertices(&self, picks: &[CagePick]) -> Result<Vec<usize>, SubdError> {
        self.numbers(picks, |cage| cage.vertices.len())
    }

    fn edges(&self, picks: &[CagePick]) -> Result<Vec<[usize; 2]>, SubdError> {
        let edge = |[body, number]: &CagePick| {
            let edge = self.source(*body)?.edges_numbered(&[*number])?[0];
            let before = self.sources[..*body].iter().map(|cage| cage.vertices.len());
            let first: usize = before.sum();
            Ok(edge.map(|vertex| vertex + first))
        };
        picks.iter().map(edge).collect()
    }
}

#[cfg(test)]
#[path = "cage_tool_tests.rs"]
mod tests;
