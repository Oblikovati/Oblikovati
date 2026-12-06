// SPDX-License-Identifier: GPL-2.0-only
//! Detach defining points shared between selected and unselected sketch curves.
use super::{Sketch2D, SketchEntityId, SketchError};
use crate::identity::RecipeIdError;
use std::collections::{BTreeMap, BTreeSet};

impl Sketch2D {
    /// Return true when any selected curve shares a defining point with unselected geometry.
    /// Example: `let shared = sketch.has_shared_points_with_unselected(&[line]);`.
    pub fn has_shared_points_with_unselected(&self, entities: &[SketchEntityId]) -> bool {
        let selected: BTreeSet<SketchEntityId> = entities.iter().copied().collect();
        let unselected = self.unselected_referenced_points(&selected);
        self.selected_curve_points(&selected)
            .into_iter()
            .any(|point| unselected.contains(&point))
    }

    /// Duplicate defining points shared with unselected geometry so selected curves detach cleanly.
    /// Example: `sketch.detach_shared_points(&[line], &mut || ids.allocate_sketch_entity())?;`.
    pub fn detach_shared_points(
        &mut self,
        entities: &[SketchEntityId],
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        let selected: BTreeSet<SketchEntityId> = entities.iter().copied().collect();
        let unselected = self.unselected_referenced_points(&selected);
        let shared: Vec<SketchEntityId> = self
            .selected_curve_points(&selected)
            .into_iter()
            .filter(|point| unselected.contains(point))
            .collect();
        if shared.is_empty() {
            return Ok(Vec::new());
        }
        let mut remap = BTreeMap::new();
        let mut created = Vec::with_capacity(shared.len());
        for old_id in shared {
            let position = self.point(old_id)?.position;
            let new_id = reserve_id().map_err(|cause| {
                SketchError::Definition(format!(
                    "detach shared point {old_id:?}: failed to allocate entity id ({cause})"
                ))
            })?;
            self.add_defining_point(new_id, position)?;
            remap.insert(old_id, new_id);
            created.push(new_id);
        }
        self.rewrite_selected_curve_points(&selected, &remap);
        Ok(created)
    }

    fn unselected_referenced_points(
        &self,
        selected: &BTreeSet<SketchEntityId>,
    ) -> BTreeSet<SketchEntityId> {
        let mut points = BTreeSet::new();
        for point in &self.points {
            if !self.defining_points.contains(&point.id) && !selected.contains(&point.id) {
                points.insert(point.id);
            }
        }
        for line in &self.lines {
            if !selected.contains(&line.id) {
                points.extend(line.endpoints);
            }
        }
        for circle in &self.circles {
            if !selected.contains(&circle.id) {
                points.insert(circle.center);
            }
        }
        for arc in &self.arcs {
            if !selected.contains(&arc.id) {
                points.extend([arc.center, arc.start, arc.end]);
            }
        }
        for ellipse in &self.ellipses {
            if !selected.contains(&ellipse.id()) {
                points.insert(ellipse.center());
            }
        }
        for spline in &self.splines {
            if !selected.contains(&spline.id()) {
                points.extend(spline.points());
            }
        }
        points
    }

    fn selected_curve_points(
        &self,
        selected: &BTreeSet<SketchEntityId>,
    ) -> BTreeSet<SketchEntityId> {
        let mut points = BTreeSet::new();
        for line in &self.lines {
            if selected.contains(&line.id) {
                points.extend(line.endpoints);
            }
        }
        for circle in &self.circles {
            if selected.contains(&circle.id) {
                points.insert(circle.center);
            }
        }
        for arc in &self.arcs {
            if selected.contains(&arc.id) {
                points.extend([arc.center, arc.start, arc.end]);
            }
        }
        for ellipse in &self.ellipses {
            if selected.contains(&ellipse.id()) {
                points.insert(ellipse.center());
            }
        }
        points
    }

    fn rewrite_selected_curve_points(
        &mut self,
        selected: &BTreeSet<SketchEntityId>,
        remap: &BTreeMap<SketchEntityId, SketchEntityId>,
    ) {
        for line in &mut self.lines {
            if !selected.contains(&line.id) {
                continue;
            }
            for endpoint in &mut line.endpoints {
                if let Some(&replacement) = remap.get(endpoint) {
                    *endpoint = replacement;
                }
            }
        }
        for circle in &mut self.circles {
            if selected.contains(&circle.id)
                && let Some(&replacement) = remap.get(&circle.center)
            {
                circle.center = replacement;
            }
        }
        for arc in &mut self.arcs {
            if !selected.contains(&arc.id) {
                continue;
            }
            for pt in [&mut arc.center, &mut arc.start, &mut arc.end] {
                if let Some(&replacement) = remap.get(pt) {
                    *pt = replacement;
                }
            }
        }
        for ellipse in &mut self.ellipses {
            if selected.contains(&ellipse.id())
                && let Some(&replacement) = remap.get(&ellipse.center())
            {
                let updated = super::SketchEllipse2D::new(
                    ellipse.id(),
                    replacement,
                    ellipse.major_axis(),
                    ellipse.radii(),
                );
                if let Ok(next) = updated {
                    *ellipse = next;
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "detach_tests.rs"]
mod tests;
