// SPDX-License-Identifier: GPL-2.0-only
//! The marks of the relations of the open 3D sketch, in model space (#4431).
//!
//! The document does not store which marks the user shows, thus each row comes as not shown.

use crate::document_sketch::DocumentSketches;
use crate::sketch::SketchEntityId;
use crate::spatial_sketch::{
    SpatialAxis, SpatialSketch, SpatialSketchHelix, SpatialSketchRadiusAnnotation,
    shared_ends::curves_at,
};
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use std::collections::BTreeMap;

mod dimensions;

/// Synthetic constraint tag for helical curve diameter annotations.
const HELIX_DIAMETER_TAG: u64 = 1 << 59;

/// The marks of more than one relation on a curve stand at different parts of it.
const PARTS: [f64; 5] = [0.5, 0.3, 0.7, 0.2, 0.8];

struct Relation {
    id: SketchEntityId,
    text: &'static str,
    /// The items that have a mark each.
    marked: Vec<SketchEntityId>,
    related: Vec<SketchEntityId>,
}

impl Relation {
    fn mark(&self, sketch: &SpatialSketch, at: [f64; 3]) -> SketchAnnotation {
        SketchAnnotation::Relation {
            sketch: sketch.id().0,
            constraint: self.id.0,
            at,
            text: self.text,
            related: self.related.iter().map(|id| id.0).collect(),
            shown: false,
        }
    }
}

impl DocumentSketches {
    pub(super) fn spatial_marks(&self) -> Vec<SketchAnnotation> {
        let Some(open) = self.spatial_sketches().iter().find(|it| it.editing()) else {
            return Vec::new();
        };
        let mut out = marks_of(open);
        out.extend(dimension_labels_of(open));
        out
    }
}

fn dimension_labels_of(sketch: &SpatialSketch) -> Vec<SketchAnnotation> {
    let radii = sketch
        .radius_annotations()
        .iter()
        .map(|ann| radius_dimension_label(sketch, ann));
    let helices = sketch
        .helices()
        .iter()
        .map(|helix| helix_diameter_label(sketch, helix));
    let sizes = dimensions::dimension_labels(sketch).into_iter();
    radii.chain(helices).chain(sizes).collect()
}

fn radius_dimension_label(
    sketch: &SpatialSketch,
    ann: &SpatialSketchRadiusAnnotation,
) -> SketchAnnotation {
    let anchor = bend_arc_center(sketch, ann.arc).unwrap_or(ann.text_position);
    let text = ann.display_label();
    SketchAnnotation::Dimension(Box::new(SketchDimensionLabel {
        sketch: sketch.id().0,
        constraint: ann.id.0,
        at: ann.text_position,
        line: Some([anchor, ann.text_position]),
        text: text.clone(),
        expression: text,
        ..Default::default()
    }))
}

fn bend_arc_center(sketch: &SpatialSketch, arc_id: SketchEntityId) -> Option<[f64; 3]> {
    let arc = sketch.arcs().iter().find(|a| a.id == arc_id)?;
    sketch.arc_points(arc).map(|(center, _, _)| center)
}

fn helix_diameter_label(sketch: &SpatialSketch, helix: &SpatialSketchHelix) -> SketchAnnotation {
    let at = std::array::from_fn(|i| 0.5 * (helix.axis_start[i] + helix.start_point[i]));
    let mm = helix.diameter * 10.0;
    let text = format!("\u{2300}{:.0}", mm.round());
    SketchAnnotation::Dimension(Box::new(SketchDimensionLabel {
        sketch: sketch.id().0,
        constraint: helix.id.0 | HELIX_DIAMETER_TAG,
        at,
        line: Some([helix.axis_start, helix.start_point]),
        text: text.clone(),
        expression: text,
        ..Default::default()
    }))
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
            let at = mark_position(sketch, &paths, *item, part);
            marks.extend(at.map(|at| relation.mark(sketch, at)));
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

fn mark_position(
    sketch: &SpatialSketch,
    paths: &BTreeMap<u64, Vec<[f64; 3]>>,
    item: SketchEntityId,
    part: f64,
) -> Option<[f64; 3]> {
    sketch
        .point(item)
        .map(|p| p.position)
        .or_else(|| paths.get(&item.0).and_then(|p| part_of(p, part)))
        .or_else(|| handle_mark_position(sketch, item))
}

fn handle_mark_position(sketch: &SpatialSketch, id: SketchEntityId) -> Option<[f64; 3]> {
    let handle = sketch.spline_handles().iter().find(|h| h.id == id)?;
    let spline = sketch.splines().iter().find(|s| s.id == handle.spline)?;
    let positions = sketch.spline_control_positions(spline)?;
    let origin = *positions.get(handle.fit_point_index)?;
    let offset = 0.5 * handle.weight.max(1.0);
    Some(std::array::from_fn(|i| {
        origin[i] + handle.tangent[i] * offset
    }))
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
