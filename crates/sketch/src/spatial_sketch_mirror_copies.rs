// SPDX-License-Identifier: GPL-2.0-only
//! The copy of each kind of 3D sketch curve (#4430).

use super::{CopyPlace, Ids, equation};
use crate::{
    SketchError,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchIncludedCurve, SpatialSketchPoint, SpatialSketchRecipe,
    },
};
use oblikovati_foundation::RecipeIdAllocator;
use std::collections::BTreeMap;

/// The recipe that gets the copies, and the copy of each source point.
struct Copies<'a> {
    source: &'a SpatialSketch,
    selected: &'a Ids,
    place: CopyPlace,
    ids: &'a mut RecipeIdAllocator,
    recipe: SpatialSketchRecipe,
    points: BTreeMap<SketchEntityId, SketchEntityId>,
    created: Vec<u64>,
}

/// The recipe of `source` with the copies, and the identities of the copies.
pub(super) fn copied(
    source: &SpatialSketch,
    selected: &Ids,
    place: CopyPlace,
    ids: &mut RecipeIdAllocator,
) -> Result<(SpatialSketchRecipe, Vec<u64>), SketchError> {
    let mut copies = Copies {
        source,
        selected,
        place,
        ids,
        recipe: source.recipe(),
        points: BTreeMap::new(),
        created: Vec::new(),
    };
    copies.copy_each_kind()?;
    Ok((copies.recipe, copies.created))
}

impl Copies<'_> {
    /// The points come first, because the curves refer to them.
    fn copy_each_kind(&mut self) -> Result<(), SketchError> {
        self.copy_points()?;
        self.copy_lines_and_arcs()?;
        self.copy_splines()?;
        self.copy_circles()?;
        self.copy_helices()?;
        self.copy_equation_curves()?;
        self.copy_curves_with_ends()?;
        self.copy_curves_on_faces()?;
        self.copy_curves_without_ends()
    }

    fn new_id(&mut self) -> Result<SketchEntityId, SketchError> {
        let id = self.ids.allocate();
        id.map(SketchEntityId)
            .map_err(|cause| SketchError::Definition(cause.to_string()))
    }

    /// The identity of a new curve, which the reply lists.
    fn curve_id(&mut self) -> Result<SketchEntityId, SketchError> {
        let id = self.new_id()?;
        self.created.push(id.0);
        Ok(id)
    }

    fn add_point(&mut self, position: [f64; 3]) -> Result<SketchEntityId, SketchError> {
        let id = self.new_id()?;
        let position = self.place.point(position);
        self.recipe.points.push(SpatialSketchPoint { id, position });
        Ok(id)
    }

    /// The copy of a point; two curves with one source point get one copy.
    fn point(&mut self, source: SketchEntityId) -> Result<SketchEntityId, SketchError> {
        if let Some(copy) = self.points.get(&source) {
            return Ok(*copy);
        }
        let row = self.source.point(source).ok_or_else(|| {
            SketchError::Definition(format!(
                "copy: expected point {} in the 3D sketch",
                source.0
            ))
        })?;
        let copy = self.add_point(row.position)?;
        if self.recipe.center_points.contains(&source) {
            self.recipe.center_points.push(copy);
        }
        self.points.insert(source, copy);
        Ok(copy)
    }

    fn copy_points(&mut self) -> Result<(), SketchError> {
        for row in self.source.points() {
            if self.selected.contains(&row.id) {
                let copy = self.point(row.id)?;
                self.created.push(copy.0);
            }
        }
        Ok(())
    }

    fn copy_lines_and_arcs(&mut self) -> Result<(), SketchError> {
        for mut line in self.source.lines().iter().copied() {
            if self.selected.contains(&line.id) {
                let [start, end] = line.endpoints;
                line.endpoints = [self.point(start)?, self.point(end)?];
                line.id = self.curve_id()?;
                self.recipe.lines.push(line);
            }
        }
        for mut arc in self.source.arcs().iter().copied() {
            if self.selected.contains(&arc.id) {
                arc.center = self.point(arc.center)?;
                (arc.start, arc.end) = (self.point(arc.start)?, self.point(arc.end)?);
                arc.normal = self.place.turn_axis(arc.normal);
                arc.id = self.curve_id()?;
                self.recipe.arcs.push(arc);
            }
        }
        Ok(())
    }

    fn copy_splines(&mut self) -> Result<(), SketchError> {
        for source in self.source.splines() {
            if !self.selected.contains(&source.id) {
                continue;
            }
            let mut spline = source.clone();
            for vertex in &mut spline.control_vertices {
                *vertex = self.point(*vertex)?;
            }
            spline.id = self.curve_id()?;
            self.copy_handles(source.id, spline.id)?;
            self.recipe.splines.push(spline);
        }
        Ok(())
    }

    fn copy_handles(
        &mut self,
        source: SketchEntityId,
        copy: SketchEntityId,
    ) -> Result<(), SketchError> {
        let handles = self.source.recipe().spline_handles;
        for mut handle in handles.into_iter().filter(|it| it.spline == source) {
            handle.id = self.new_id()?;
            handle.spline = copy;
            handle.tangent = self.place.direction(handle.tangent);
            self.recipe.spline_handles.push(handle);
        }
        Ok(())
    }

    fn copy_circles(&mut self) -> Result<(), SketchError> {
        for mut circle in self.source.circles().iter().copied() {
            if self.selected.contains(&circle.id) {
                circle.center = self.place.point(circle.center);
                circle.normal = self.place.turn_axis(circle.normal);
                circle.x_axis = self.place.direction(circle.x_axis);
                circle.id = self.curve_id()?;
                self.recipe.circles.push(circle);
            }
        }
        Ok(())
    }

    fn copy_helices(&mut self) -> Result<(), SketchError> {
        for mut helix in self.source.helices().iter().cloned() {
            if self.selected.contains(&helix.id) {
                helix.axis_start = self.place.point(helix.axis_start);
                helix.axis_end = self.place.point(helix.axis_end);
                helix.start_point = self.place.point(helix.start_point);
                if self.place.changes_hand() {
                    // The axis keeps its way, thus the winding and the start angle change.
                    helix.clockwise = !helix.clockwise;
                    helix.start_angle_radians = -helix.start_angle_radians;
                }
                if let Some([start, end]) = helix.endpoints {
                    helix.endpoints = Some([self.point(start)?, self.point(end)?]);
                }
                helix.id = self.curve_id()?;
                self.recipe.helices.push(helix);
            }
        }
        Ok(())
    }

    fn copy_equation_curves(&mut self) -> Result<(), SketchError> {
        for source in self.source.equation_curves() {
            if self.selected.contains(&source.id) {
                let mut curve = equation::copied(source, self.place);
                curve.start_point = self.point(source.start_point)?;
                curve.end_point = self.point(source.end_point)?;
                curve.id = self.curve_id()?;
                self.recipe.equation_curves.push(curve);
            }
        }
        Ok(())
    }

    /// The curves of the model that have end points in the sketch.
    fn copy_curves_with_ends(&mut self) -> Result<(), SketchError> {
        let source = self.source;
        for curve in source.included_curves() {
            if self.selected.contains(&curve.id) {
                let path = source.included_curve_samples(curve);
                self.copy_path_between(curve.endpoints, path, curve.construction)?;
            }
        }
        for curve in source.intersection_curves() {
            if self.selected.contains(&curve.id) {
                let path = source.intersection_path(curve);
                self.copy_path_between(curve.endpoints, path, curve.construction)?;
            }
        }
        Ok(())
    }

    fn copy_curves_on_faces(&mut self) -> Result<(), SketchError> {
        let source = self.source;
        for curve in source.curves_on_face() {
            if !self.selected.contains(&curve.id) {
                continue;
            }
            let path = source.curve_on_face_samples(curve);
            match curve.fit_points.as_slice() {
                [start, .., end] if !curve.closed && start != end => {
                    self.copy_path_between([*start, *end], path, curve.construction)?;
                }
                _ => self.copy_path(path.unwrap_or_default(), curve.construction)?,
            }
        }
        Ok(())
    }

    fn copy_curves_without_ends(&mut self) -> Result<(), SketchError> {
        let source = self.source;
        for curve in source.projected_curves() {
            if self.selected.contains(&curve.id) {
                self.copy_path(curve.projected_points.clone(), false)?;
            }
        }
        for curve in source.silhouette_curves() {
            if self.selected.contains(&curve.id) {
                for path in curve.paths() {
                    self.copy_path(path, curve.construction)?;
                }
            }
        }
        Ok(())
    }

    fn copy_path(&mut self, path: Vec<[f64; 3]>, construction: bool) -> Result<(), SketchError> {
        let (Some(first), Some(last)) = (path.first(), path.last()) else {
            return Err(SketchError::Definition(
                "copy of a curve with 0 points: expected a curve with a path".into(),
            ));
        };
        let ends = [self.add_point(*first)?, self.add_point(*last)?];
        self.push_path(ends, path, construction)
    }

    fn copy_path_between(
        &mut self,
        [start, end]: [SketchEntityId; 2],
        path: Option<Vec<[f64; 3]>>,
        construction: bool,
    ) -> Result<(), SketchError> {
        let ends = [self.point(start)?, self.point(end)?];
        self.push_path(ends, path.unwrap_or_default(), construction)
    }

    /// The copy is a free curve through the copied path, without a link to the model.
    fn push_path(
        &mut self,
        endpoints: [SketchEntityId; 2],
        path: Vec<[f64; 3]>,
        construction: bool,
    ) -> Result<(), SketchError> {
        let id = self.curve_id()?;
        let samples = path.into_iter().map(|at| self.place.point(at)).collect();
        self.recipe
            .included_curves
            .push(SpatialSketchIncludedCurve {
                id,
                endpoints,
                samples,
                source_edge_key: Vec::new(),
                link_broken: true,
                construction,
            });
        Ok(())
    }
}
