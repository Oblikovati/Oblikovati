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
        let shared: Vec<_> = self
            .selected_curve_points(&selected)
            .into_iter()
            .filter(|point| unselected.contains(point))
            .collect();
        if shared.is_empty() {
            return Ok(Vec::new());
        }
        let (remap, created) = self.clone_shared_points(&shared, reserve_id)?;
        self.rewrite_selected_curve_points(&selected, &remap);
        Ok(created)
    }

    fn clone_shared_points(
        &mut self,
        shared: &[SketchEntityId],
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<
        (
            BTreeMap<SketchEntityId, SketchEntityId>,
            Vec<SketchEntityId>,
        ),
        SketchError,
    > {
        let (mut remap, mut created) = (BTreeMap::new(), Vec::with_capacity(shared.len()));
        for &old_id in shared {
            let new_id = self.clone_one_shared_point(old_id, reserve_id)?;
            remap.insert(old_id, new_id);
            created.push(new_id);
        }
        Ok((remap, created))
    }

    fn clone_one_shared_point(
        &mut self,
        old_id: SketchEntityId,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchError> {
        let position = self.point(old_id)?.position;
        let new_id = reserve_id().map_err(|cause| {
            SketchError::Definition(format!(
                "detach shared point {old_id:?}: failed to allocate entity id ({cause})"
            ))
        })?;
        self.add_defining_point(new_id, position)?;
        Ok(new_id)
    }

    fn unselected_referenced_points(
        &self,
        selected: &BTreeSet<SketchEntityId>,
    ) -> BTreeSet<SketchEntityId> {
        let mut points: BTreeSet<_> = self
            .points
            .iter()
            .filter(|p| !self.defining_points.contains(&p.id) && !selected.contains(&p.id))
            .map(|p| p.id)
            .collect();
        self.collect_curve_points(|id| !selected.contains(&id), true, &mut points);
        points
    }

    fn selected_curve_points(
        &self,
        selected: &BTreeSet<SketchEntityId>,
    ) -> BTreeSet<SketchEntityId> {
        let mut points = BTreeSet::new();
        self.collect_curve_points(|id| selected.contains(&id), false, &mut points);
        points
    }

    pub(super) fn collect_curve_points(
        &self,
        include: impl Fn(SketchEntityId) -> bool,
        include_splines: bool,
        points: &mut BTreeSet<SketchEntityId>,
    ) {
        self.collect_basic_curve_points(&include, points);
        self.ellipses
            .iter()
            .filter(|e| include(e.id()))
            .for_each(|e| {
                points.insert(e.center());
            });
        if include_splines {
            self.splines
                .iter()
                .filter(|s| include(s.id()))
                .for_each(|s| points.extend(s.points()));
        }
    }

    fn collect_basic_curve_points(
        &self,
        include: &impl Fn(SketchEntityId) -> bool,
        points: &mut BTreeSet<SketchEntityId>,
    ) {
        self.lines
            .iter()
            .filter(|l| include(l.id))
            .for_each(|l| points.extend(l.endpoints));
        self.circles.iter().filter(|c| include(c.id)).for_each(|c| {
            points.insert(c.center);
        });
        self.arcs
            .iter()
            .filter(|a| include(a.id))
            .for_each(|a| points.extend([a.center, a.start, a.end]));
    }

    fn rewrite_selected_curve_points(
        &mut self,
        selected: &BTreeSet<SketchEntityId>,
        remap: &BTreeMap<SketchEntityId, SketchEntityId>,
    ) {
        rewrite_lines_and_circles(&mut self.lines, &mut self.circles, selected, remap);
        rewrite_arcs_and_ellipses(&mut self.arcs, &mut self.ellipses, selected, remap);
    }
}

fn rewrite_lines_and_circles(
    lines: &mut [super::SketchLine2D],
    circles: &mut [super::SketchCircle2D],
    selected: &BTreeSet<SketchEntityId>,
    remap: &BTreeMap<SketchEntityId, SketchEntityId>,
) {
    for line in lines.iter_mut().filter(|l| selected.contains(&l.id)) {
        for pt in &mut line.endpoints {
            if let Some(&next) = remap.get(pt) {
                *pt = next;
            }
        }
    }
    for circle in circles.iter_mut().filter(|c| selected.contains(&c.id)) {
        if let Some(&next) = remap.get(&circle.center) {
            circle.center = next;
        }
    }
}

fn rewrite_arcs_and_ellipses(
    arcs: &mut [super::SketchArc2D],
    ellipses: &mut [super::SketchEllipse2D],
    selected: &BTreeSet<SketchEntityId>,
    remap: &BTreeMap<SketchEntityId, SketchEntityId>,
) {
    for arc in arcs.iter_mut().filter(|a| selected.contains(&a.id)) {
        for pt in [&mut arc.center, &mut arc.start, &mut arc.end] {
            if let Some(&next) = remap.get(pt) {
                *pt = next;
            }
        }
    }
    rewrite_ellipses(ellipses, selected, remap);
}

fn rewrite_ellipses(
    ellipses: &mut [super::SketchEllipse2D],
    selected: &BTreeSet<SketchEntityId>,
    remap: &BTreeMap<SketchEntityId, SketchEntityId>,
) {
    for e in ellipses.iter_mut().filter(|e| selected.contains(&e.id())) {
        if let Some(&next) = remap.get(&e.center())
            && let Ok(updated) =
                super::SketchEllipse2D::new(e.id(), next, e.major_axis(), e.radii())
        {
            *e = updated;
        }
    }
}

#[cfg(test)]
#[path = "detach_tests.rs"]
mod tests;
