// SPDX-License-Identifier: GPL-2.0-only
//! The work of one assembly feature on one placed part.

use crate::eval::{EvaluatedOccurrence, compose_placements};
use oblikovati_part::EvaluatedPart;
use std::{collections::BTreeSet, sync::Arc};

/// A feature can have a subassembly with many parts as its tool; each part has its own number.
const TOOL_NUMBER_BITS: u32 = 16;

/// A tool in the frame of the assembly, or in the frame of the component that it machines.
#[derive(Clone)]
pub(super) struct PlacedTool {
    pub(super) part: Arc<EvaluatedPart>,
    pub(super) pose: [f64; 16],
}

impl PlacedTool {
    fn is_same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.part, &other.part) && self.pose == other.pose
    }
}

/// The sizes are in cm. The vector is in the frame of the assembly, or in the frame of the part.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum DressUp {
    Fillet { radius: f64 },
    Chamfer { distance: f64 },
    MoveFaces { translation: [f64; 3] },
}

/// What a feature does to each of its components.
#[derive(Clone)]
pub(super) enum Work {
    Tools {
        operation: String,
        tools: Vec<PlacedTool>,
    },
    DressUp {
        change: DressUp,
        references: Vec<String>,
    },
}

impl Work {
    /// The edges or the faces that the feature changes.
    pub(super) fn references(&self) -> &[String] {
        match self {
            Self::Tools { .. } => &[],
            Self::DressUp { references, .. } => references,
        }
    }

    /// The same work in the frame of a component with this placement.
    fn in_part(&self, world: &[f64; 16]) -> Self {
        match self {
            Self::Tools { operation, tools } => {
                let into_part = inverse(world);
                let tools = tools.iter().map(|tool| PlacedTool {
                    part: Arc::clone(&tool.part),
                    pose: compose_placements(&into_part, &tool.pose),
                });
                Self::Tools {
                    operation: operation.clone(),
                    tools: tools.collect(),
                }
            }
            Self::DressUp { change, references } => Self::DressUp {
                change: change.in_part(world),
                references: references.clone(),
            },
        }
    }

    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Tools {
                    operation: o1,
                    tools: t1,
                },
                Self::Tools {
                    operation: o2,
                    tools: t2,
                },
            ) => o1 == o2 && same_tools(t1, t2),
            (Self::DressUp { .. }, Self::DressUp { .. }) => same_dress_up(self, other),
            _ => false,
        }
    }
}

fn same_dress_up(a: &Work, b: &Work) -> bool {
    let Work::DressUp {
        change: c1,
        references: r1,
    } = a
    else {
        return false;
    };
    let Work::DressUp {
        change: c2,
        references: r2,
    } = b
    else {
        return false;
    };
    c1 == c2 && r1 == r2
}

fn same_tools(a: &[PlacedTool], b: &[PlacedTool]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.is_same(y))
}

impl Work {}

impl DressUp {
    fn in_part(self, world: &[f64; 16]) -> Self {
        let Self::MoveFaces { translation } = self else {
            return self;
        };
        // A vector has no place, thus only the rotation of the inverse counts.
        let turned = |row: usize| (0..3).map(|i| world[4 * i + row] * translation[i]).sum();
        Self::MoveFaces {
            translation: std::array::from_fn(turned),
        }
    }
}

/// The changed part, and the positions of the references that it had.
pub(super) type Outcome = Result<(Arc<EvaluatedPart>, BTreeSet<usize>), String>;

/// What one feature does to one component.
pub(super) struct Step {
    input: Arc<EvaluatedPart>,
    work: Work,
}

impl Step {
    pub(super) fn new(occurrence: &EvaluatedOccurrence, work: &Work) -> Self {
        Self {
            input: Arc::clone(&occurrence.part),
            work: work.in_part(&occurrence.world_transform),
        }
    }

    pub(super) fn is_same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.input, &other.input) && self.work.is_same(&other.work)
    }

    pub(super) fn run(&self, feature: u64) -> Outcome {
        match &self.work {
            Work::Tools { operation, tools } => self.cut(feature, operation, tools),
            Work::DressUp { change, references } => self.dress(feature, *change, references),
        }
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn cut(&self, feature: u64, operation: &str, tools: &[PlacedTool]) -> Outcome {
        let mut part = Arc::clone(&self.input);
        for (index, tool) in (0..).zip(tools) {
            let number = (feature << TOOL_NUMBER_BITS) | index;
            let machined = part.machined(number, operation, &tool.part, &tool.pose);
            part = Arc::new(machined.map_err(|cause| cause.to_string())?);
        }
        Ok((part, BTreeSet::new()))
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn dress(&self, feature: u64, change: DressUp, references: &[String]) -> Outcome {
        let number = feature << TOOL_NUMBER_BITS;
        let changed = match change {
            DressUp::Fillet { radius } => self.input.filleted(number, radius, references),
            DressUp::Chamfer { distance } => self.input.chamfered(number, distance, references),
            DressUp::MoveFaces { translation } => {
                self.input.with_moved_faces(number, translation, references)
            }
        };
        let (part, found) = changed.map_err(|cause| cause.to_string())?;
        // The same part keeps the results of the next features and the picture of it.
        match found.is_empty() {
            true => Ok((Arc::clone(&self.input), found)),
            false => Ok((Arc::new(part), found)),
        }
    }
}

/// The inverse of a rotation, with or without a mirror image, and a translation. The part refuses
/// a placement with a scale, thus the inverse needs no division.
fn inverse(m: &[f64; 16]) -> [f64; 16] {
    let mut out = [0.0; 16];
    out[15] = 1.0;
    for row in 0..3 {
        for column in 0..3 {
            out[4 * row + column] = m[4 * column + row];
        }
        out[4 * row + 3] = -(0..3).map(|i| m[4 * i + row] * m[4 * i + 3]).sum::<f64>();
    }
    out
}
