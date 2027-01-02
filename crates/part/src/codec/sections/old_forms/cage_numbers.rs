// SPDX-License-Identifier: GPL-2.0-only
//! Where the vertices of the cage of an old form are in the present cage (#4405).
//!
//! The old cage of a cylinder had only the rings at its two ends, and no cap. The old cage of a form
//! with a thickness was the sheet without the thickness. All other cages are the same.
use crate::{
    document::FreeformCageEdits,
    feature::{
        freeform::{FreeformDefinition, FreeformPrimitive},
        surfacing_feature::layer_sizes,
        work_plane::WorkPlaneOrigin,
    },
    sketch::SketchPlane,
};
use std::ops::Range;

/// The place of each primitive in the two cages.
pub(super) struct CageNumbers {
    parts: Vec<PartNumbers>,
}

struct PartNumbers {
    old: Range<usize>,
    /// The first present vertex.
    start: usize,
    /// The number of present vertices on each side of the thickness.
    layer: usize,
    layers: usize,
    /// The faces around and along a cylinder.
    rings: Option<[usize; 2]>,
    has_caps: bool,
}

impl CageNumbers {
    /// # Example
    /// ```ignore
    /// let numbers = CageNumbers::of(&form)?;
    /// ```
    pub(super) fn of(form: &FreeformDefinition) -> Result<Self, String> {
        // The position of a form does not change the numbers of its vertices.
        let plane = SketchPlane::from_origin(WorkPlaneOrigin::XY);
        let resolved = form.resolve(|_| Ok(plane), |_| Ok([0.0, 0.0, 1.0]))?;
        let mut numbers = Self { parts: Vec::new() };
        for (index, layer) in layer_sizes(&resolved)?.into_iter().enumerate() {
            let is_thick = form.thickens().iter().any(|it| it.body_index == index);
            let primitive = &form.primitives()[index];
            numbers.add(primitive, layer, 1 + usize::from(is_thick));
        }
        Ok(numbers)
    }

    fn add(&mut self, primitive: &FreeformPrimitive, layer: usize, layers: usize) {
        let before = self.parts.last();
        let [old, start] = before.map_or([0, 0], |part| {
            [part.old.end, part.start + part.layer * part.layers]
        });
        let (rings, has_caps) = rings_of(primitive, layer);
        let count = rings.map_or(layer, |[around, _]| 2 * around);
        self.parts.push(PartNumbers {
            old: old..old + count,
            start,
            layer,
            layers,
            rings,
            has_caps,
        });
    }

    /// Whether a face or an edge with the same number can be at another place.
    pub(super) fn has_changed(&self) -> bool {
        self.parts.iter().any(|part| {
            let has_rings = part.rings.is_some_and(|[_, along]| along != 1);
            has_rings || part.has_caps || part.layers > 1
        })
    }

    /// The same changes in the present cage.
    ///
    /// # Example
    /// ```ignore
    /// let edits = numbers.moved(&edits);
    /// ```
    pub(super) fn moved(&self, edits: &FreeformCageEdits) -> FreeformCageEdits {
        let mut moved = FreeformCageEdits {
            level: edits.level,
            ..Default::default()
        };
        for part in &self.parts {
            let offsets = edits.vertex_offsets.range(part.old.clone());
            for (vertex, offset) in offsets {
                let places = part.places(vertex - part.old.start);
                moved.vertex_offsets.extend(places.map(|at| (at, *offset)));
            }
            for (edge, sharpness) in &edits.edge_creases {
                let edges = part.edges(*edge).into_iter();
                moved.edge_creases.extend(edges.map(|it| (it, *sharpness)));
            }
        }
        moved
    }
}

/// The faces around and along a cylinder with `vertices` vertices, and whether it has caps.
fn rings_of(primitive: &FreeformPrimitive, vertices: usize) -> (Option<[usize; 2]>, bool) {
    let FreeformPrimitive::Cylinder(can) = primitive else {
        return (None, false);
    };
    let along = can.height_faces as usize;
    (Some([vertices / (along + 1), along]), can.capped)
}

impl PartNumbers {
    /// The present numbers of a vertex, one on each side of the thickness.
    fn places(&self, local: usize) -> impl Iterator<Item = usize> {
        let (start, layer) = (self.start, self.layer);
        (0..self.layers).map(move |side| start + side * layer + local)
    }

    /// The present edges of an old edge. An edge along a cylinder now goes through all rings.
    fn edges(&self, edge: [usize; 2]) -> Vec<[usize; 2]> {
        if !edge.iter().all(|end| self.old.contains(end)) {
            return Vec::new();
        }
        let [low, high] = edge.map(|end| end - self.old.start);
        let chain = self.chain(low.min(high), low.max(high));
        let pairs = chain.windows(2).flat_map(|pair| {
            let ends = self.places(pair[0]).zip(self.places(pair[1]));
            ends.map(|(a, b)| [a.min(b), a.max(b)])
        });
        pairs.collect()
    }

    /// The vertices from `low` to `high`. The rings between the ends have the last numbers.
    fn chain(&self, low: usize, high: usize) -> Vec<usize> {
        let between = match self.rings {
            Some([around, along]) if high == low + around => {
                (2..=along).map(|ring| ring * around + low).collect()
            }
            _ => Vec::new(),
        };
        [vec![low], between, vec![high]].concat()
    }
}

#[cfg(test)]
#[path = "cage_numbers_tests.rs"]
mod tests;
