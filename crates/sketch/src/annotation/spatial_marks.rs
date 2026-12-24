// SPDX-License-Identifier: GPL-2.0-only
//! The marks of the relations of the open 3D sketch, in model space (#4431).
//!
//! The document does not store which marks the user shows, thus each row comes as not shown.

use crate::document_sketch::DocumentSketches;
use crate::sketch::SketchEntityId;
use crate::spatial_sketch::{SpatialAxis, SpatialSketch, shared_ends::curves_at};
use oblikovati_command_core::SketchAnnotation;
use std::collections::BTreeMap;

/// The marks of more than one relation on a curve stand at different parts of it.
const PARTS: [f64; 5] = [0.5, 0.3, 0.7, 0.2, 0.8];

struct Relation {
    id: SketchEntityId,
    text: &'static str,
    /// The items that have a mark each.
    marked: Vec<SketchEntityId>,
    related: Vec<SketchEntityId>,
}

impl DocumentSketches {
    pub(super) fn spatial_marks(&self) -> Vec<SketchAnnotation> {
        let open = self.spatial_sketches().iter().find(|it| it.editing());
        open.map_or_else(Vec::new, marks_of)
    }
}

fn marks_of(sketch: &SpatialSketch) -> Vec<SketchAnnotation> {
    let relations = relations_of(sketch);
    if relations.is_empty() {
        return Vec::new();
    }
    let paths = sketch.curve_paths();
    let mut used = BTreeMap::new();
    let mut marks = Vec::new();
    for relation in relations {
        for item in &relation.marked {
            let count = used.entry(item.0).or_insert(0_usize);
            let part = PARTS[*count % PARTS.len()];
            *count += 1;
            let point = sketch.point(*item).map(|point| point.position);
            let on_curve = || part_of(paths.get(&item.0)?, part);
            marks.extend(
                point
                    .or_else(on_curve)
                    .map(|at| SketchAnnotation::Relation {
                        sketch: sketch.id().0,
                        constraint: relation.id.0,
                        at,
                        text: relation.text,
                        related: relation.related.iter().map(|id| id.0).collect(),
                        shown: false,
                    }),
            );
        }
    }
    marks
}

fn relations_of(sketch: &SpatialSketch) -> Vec<Relation> {
    let mut relations = point_relations(sketch);
    relations.extend(shared_end_relations(sketch));
    let axes = sketch.axis_constraints().iter();
    relations.extend(axes.map(|it| on_items(it.id, axis_text(it.axis), &[it.line])));
    let pairs = sketch.colinear_constraints().iter();
    relations.extend(pairs.map(|it| on_items(it.id, "Col", &[it.first_line, it.second_line])));
    let pairs = sketch.equal_constraints().iter();
    relations.extend(pairs.map(|it| on_items(it.id, "=", &[it.first_entity, it.second_entity])));
    let pairs = sketch.parallel_constraints().iter();
    relations.extend(pairs.map(|it| on_items(it.id, "//", &[it.first_line, it.second_line])));
    let pairs = sketch.perpendicular_constraints().iter();
    relations.extend(pairs.map(|it| on_items(it.id, "Perp", &[it.first_line, it.second_line])));
    let pairs = sketch.tangent_constraints().iter();
    relations.extend(pairs.map(|it| on_items(it.id, "T", &[it.spline, it.connected_curve])));
    let pairs = sketch.smooth_constraints().iter();
    relations.extend(pairs.map(|it| on_items(it.id, "G2", &[it.spline, it.connected_curve])));
    relations
}

fn point_relations(sketch: &SpatialSketch) -> Vec<Relation> {
    let coincident = sketch.constraints().iter().map(|it| Relation {
        id: it.id,
        text: "C",
        marked: vec![it.point],
        related: vec![it.point, it.curve],
    });
    let fixed = sketch.fix_constraints().iter();
    let fixed = fixed.map(|it| on_items(it.id, "Fix", &[it.entity]));
    let on_face = sketch.on_face_constraints().iter();
    let on_face = on_face.map(|it| on_items(it.id, "Face", &[it.point]));
    coincident.chain(fixed).chain(on_face).collect()
}

/// A point that two or more curves share is a Coincident relation, and it has no row of its own.
fn shared_end_relations(sketch: &SpatialSketch) -> impl Iterator<Item = Relation> {
    sketch.points().iter().filter_map(|point| {
        let curves = curves_at(sketch.lines(), sketch.arcs(), point.id);
        (curves.len() > 1).then(|| Relation {
            id: point.id,
            text: "C",
            marked: vec![point.id],
            related: [vec![point.id], curves].concat(),
        })
    })
}

fn on_items(id: SketchEntityId, text: &'static str, items: &[SketchEntityId]) -> Relation {
    Relation {
        id,
        text,
        marked: items.to_vec(),
        related: items.to_vec(),
    }
}

fn axis_text(axis: SpatialAxis) -> &'static str {
    match axis {
        SpatialAxis::X => "X",
        SpatialAxis::Y => "Y",
        SpatialAxis::Z => "Z",
        SpatialAxis::Xy => "XY",
        SpatialAxis::Yz => "YZ",
        SpatialAxis::Xz => "XZ",
    }
}

/// The position at `part` of the length of a path.
fn part_of(path: &[[f64; 3]], part: f64) -> Option<[f64; 3]> {
    let length = |pair: &[[f64; 3]]| {
        let side = |axis: usize| pair[1][axis] - pair[0][axis];
        side(0).hypot(side(1)).hypot(side(2))
    };
    let mut left = part * path.windows(2).map(length).sum::<f64>();
    for pair in path.windows(2) {
        let step = length(pair);
        if left <= step && step > 0.0 {
            let ratio = left / step;
            let at = |axis: usize| pair[0][axis] + ratio * (pair[1][axis] - pair[0][axis]);
            return Some(std::array::from_fn(at));
        }
        left -= step;
    }
    path.last().copied()
}

#[cfg(test)]
#[path = "spatial_mark_tests.rs"]
mod tests;
