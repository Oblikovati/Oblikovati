// SPDX-License-Identifier: GPL-2.0-only
//! The relation that the list offers at a corner of the open sketch (viewport-entity-interaction).
//!
//! The curves of a drawn corner have one common point, thus no Coincident relation is there. The
//! list must also give a relation at such a corner, because its marks can be hidden.

use super::{
    DesktopRuntime,
    sketch_pick_cue::{MARK_RADIUS_PIXELS, NearEntities, is_point},
};
use oblikovati_api::types::SketchEntityKind;
use oblikovati_command_core::SketchAnnotation;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The relation of the curves of the corner below `pixel` whose mark is the nearest one.
    pub(super) fn relation_of_corner(
        &self,
        pixel: [i32; 2],
        entities: &NearEntities,
    ) -> Option<u64> {
        let curves = self.curves_of_corner(entities)?;
        self.nearest_relation(pixel, &curves).map(|(_, id)| id)
    }

    /// The relation of the clicked curve whose mark is at `pixel`, also when the mark is hidden. The
    /// click selects the curve, thus the relation comes after it in the list (#4405).
    pub(super) fn relation_on_curve(
        &self,
        pixel: [i32; 2],
        entities: &NearEntities,
    ) -> Option<u64> {
        let (curve, _) = entities.first().filter(|(_, kind)| !is_point(kind))?;
        let (distance, relation) = self.nearest_relation(pixel, &[*curve])?;
        is_in_reach(distance).then_some(relation)
    }

    /// The squared distance in pixels to the nearest mark of `curves`, and its relation.
    fn nearest_relation(&self, pixel: [i32; 2], curves: &[u64]) -> Option<(i64, u64)> {
        let open = self.active_sketch()?;
        let marks = self.frame.annotations.iter();
        let marks = marks.filter_map(|row| mark_of_curves(row, open.0, curves));
        let near = marks.filter_map(|(id, at)| Some((self.squared_distance(at, pixel)?, id)));
        near.min()
    }

    /// The curves of `entities`, the nearest one first. All curves of a clicked corner are equally
    /// near, thus a part of a pixel must not change their order: the newest one is first, as in a 3D
    /// sketch.
    pub(super) fn curves_in_list_order(
        &self,
        entities: &NearEntities,
    ) -> Vec<(u64, SketchEntityKind)> {
        let curves = entities.iter().skip_while(|(_, kind)| is_point(kind));
        let mut curves: Vec<_> = curves.cloned().collect();
        let corner = self.curves_of_corner(entities).unwrap_or_default();
        if !self.takes_only_entities() && curves.iter().all(|(id, _)| corner.contains(id)) {
            curves.sort_by_key(|(id, _)| std::cmp::Reverse(*id));
        }
        curves
    }

    /// The lines and the arcs that end at the clicked point, when there are two or more.
    fn curves_of_corner(&self, entities: &NearEntities) -> Option<Vec<u64>> {
        let part = self.workspace.active_document()?.as_part()?;
        let sketch = part.document().sketches().get(self.active_sketch()?).ok()?;
        let (lines, arcs) = (sketch.geometry().lines(), sketch.geometry().arcs());
        let lines = lines.iter().map(|line| (line.id.0, line.endpoints));
        let arcs = arcs.iter().map(|arc| (arc.id.0, [arc.start, arc.end]));
        let curves: Vec<_> = lines.chain(arcs).collect();
        let ending_at = |point: u64| {
            let ending = curves.iter();
            let ending = ending.filter(|(_, ends)| ends.iter().any(|end| end.0 == point));
            ending.map(|(id, _)| *id).collect::<Vec<u64>>()
        };
        let corners = entities.iter().map(|(id, _)| ending_at(*id));
        corners.into_iter().find(|curves| curves.len() > 1)
    }

    fn squared_distance(&self, place: [f64; 3], pixel: [i32; 2]) -> Option<i64> {
        let extent = self.frame.pick.extent?;
        let mark = self.current_camera.model_pixel(place, extent).ok()??;
        let [x, y] = [0, 1].map(|axis| i64::from(mark[axis]) - i64::from(pixel[axis]));
        Some(x * x + y * y)
    }
}

fn is_in_reach(squared_distance: i64) -> bool {
    (squared_distance as f64).sqrt() <= MARK_RADIUS_PIXELS
}

/// The relation and the place of its mark, when it relates one of `curves` in the sketch `open`.
fn mark_of_curves(row: &SketchAnnotation, open: u64, curves: &[u64]) -> Option<(u64, [f64; 3])> {
    let SketchAnnotation::Relation {
        sketch,
        constraint,
        at,
        related,
        ..
    } = row
    else {
        return None;
    };
    let is_of_curves = *sketch == open && related.iter().any(|id| curves.contains(id));
    is_of_curves.then_some((*constraint, *at))
}
