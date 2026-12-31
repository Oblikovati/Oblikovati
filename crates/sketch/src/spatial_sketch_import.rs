// SPDX-License-Identifier: GPL-2.0-only
//! Points, lines, splines, and flat curves that an import adds to a 3D sketch (#4430).

use super::{
    SpatialSketch, SpatialSketchArc, SpatialSketchCircle, SpatialSketchControlVertexSpline,
    SpatialSketchLine, SpatialSketchPoint, SpatialSketchRecipe, SpatialSplineKind,
};
use crate::{
    DocumentSketches, SketchError,
    sketch::{Sketch2D, SketchArc2D, SketchEntityId},
};
use oblikovati_foundation::RecipeIdAllocator;
use std::collections::BTreeMap;

/// The 3D sketch makes no curve of fewer points.
const LEAST_SPLINE: usize = 3;

impl DocumentSketches {
    /// Add one point for each position to the edited 3D sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let mut ids = oblikovati_foundation::RecipeIdAllocator::default();
    /// let refused = DocumentSketches::default().add_spatial_points(&[[0.0; 3]], &mut ids);
    /// assert!(refused.is_err(), "no 3D sketch is open");
    /// ```
    pub fn add_spatial_points(
        &mut self,
        places: &[[f64; 3]],
        ids: &mut RecipeIdAllocator,
    ) -> Result<(), SketchError> {
        self.import_spatial(|recipe| push_points(recipe, places, ids).map(drop))
    }

    /// Add one line from each position to the next one. Two lines in sequence share a point.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let mut ids = oblikovati_foundation::RecipeIdAllocator::default();
    /// let refused = DocumentSketches::default().add_spatial_polyline(&[[0.0; 3]], &mut ids);
    /// assert!(refused.is_err(), "no 3D sketch is open");
    /// ```
    pub fn add_spatial_polyline(
        &mut self,
        places: &[[f64; 3]],
        ids: &mut RecipeIdAllocator,
    ) -> Result<(), SketchError> {
        self.import_spatial(|recipe| {
            require_count("lines", 2, places.len())?;
            let points = push_points(recipe, places, ids)?;
            points
                .array_windows()
                .try_for_each(|ends| push_line(recipe, *ends, ids))
        })
    }

    /// Add one spline through all positions.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let mut ids = oblikovati_foundation::RecipeIdAllocator::default();
    /// let refused = DocumentSketches::default().add_spatial_spline(&[[0.0; 3]], &mut ids);
    /// assert!(refused.is_err(), "no 3D sketch is open");
    /// ```
    pub fn add_spatial_spline(
        &mut self,
        places: &[[f64; 3]],
        ids: &mut RecipeIdAllocator,
    ) -> Result<(), SketchError> {
        self.import_spatial(|recipe| {
            require_count("a spline", LEAST_SPLINE, places.len())?;
            let control_vertices = push_points(recipe, places, ids)?;
            recipe.splines.push(SpatialSketchControlVertexSpline {
                id: next(ids)?,
                control_vertices,
                construction: false,
                polygon_visible: true,
                kind: SpatialSplineKind::Interpolation,
            });
            Ok(())
        })
    }

    /// Add the points, lines, circles, and arcs of `flat` on the XY plane. Curves that share a
    /// point also share it in the 3D sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketches, Sketch2D};
    /// let mut ids = oblikovati_foundation::RecipeIdAllocator::default();
    /// let refused = DocumentSketches::default().add_flat_curves(&Sketch2D::default(), &mut ids);
    /// assert!(refused.is_err(), "no 3D sketch is open");
    /// ```
    pub fn add_flat_curves(
        &mut self,
        flat: &Sketch2D,
        ids: &mut RecipeIdAllocator,
    ) -> Result<(), SketchError> {
        self.import_spatial(|recipe| {
            FlatImport::new(flat, &FlatPlacement::xy(), recipe, ids)?.add_curves()
        })
    }

    fn import_spatial(
        &mut self,
        add: impl FnOnce(&mut SpatialSketchRecipe) -> Result<(), String>,
    ) -> Result<(), SketchError> {
        let open = self.spatial_sketches().iter().find(|it| it.editing());
        let open = open.ok_or_else(|| {
            SketchError::Definition("import: expected an open 3D sketch, found none".into())
        })?;
        let mut recipe = open.recipe();
        add(&mut recipe).map_err(SketchError::Definition)?;
        let updated = SpatialSketch::from_recipe(&recipe).map_err(SketchError::Definition)?;
        self.replace_spatial(updated).map(drop)
    }
}

fn next(ids: &mut RecipeIdAllocator) -> Result<SketchEntityId, String> {
    let id = ids.allocate().map(SketchEntityId);
    id.map_err(|cause| cause.to_string())
}

fn require_count(what: &str, least: usize, count: usize) -> Result<(), String> {
    if count < least {
        return Err(format!(
            "import of {what}: expected {least} positions or more, got {count}"
        ));
    }
    Ok(())
}

fn push_points(
    recipe: &mut SpatialSketchRecipe,
    places: &[[f64; 3]],
    ids: &mut RecipeIdAllocator,
) -> Result<Vec<SketchEntityId>, String> {
    let points = places.iter().map(|&position| {
        let id = next(ids)?;
        recipe.points.push(SpatialSketchPoint { id, position });
        Ok(id)
    });
    points.collect()
}

fn push_line(
    recipe: &mut SpatialSketchRecipe,
    endpoints: [SketchEntityId; 2],
    ids: &mut RecipeIdAllocator,
) -> Result<(), String> {
    recipe.lines.push(SpatialSketchLine {
        id: next(ids)?,
        endpoints,
        construction: false,
    });
    Ok(())
}

/// Where the flat curves go: the place of each position, and the axis of a counterclockwise turn.
pub(super) struct FlatPlacement<'a> {
    pub(super) place: &'a dyn Fn([f64; 2]) -> Result<[f64; 3], String>,
    pub(super) normal: [f64; 3],
    /// Points that stay behind, such as the projected origin of the sketch.
    pub(super) without: &'a [SketchEntityId],
}

impl FlatPlacement<'_> {
    fn xy() -> Self {
        Self {
            place: &|[x, y]| Ok([x, y, 0.0]),
            normal: [0.0, 0.0, 1.0],
            without: &[],
        }
    }
}

/// The work of one import of flat curves: each point has one copy in the 3D sketch.
pub(super) struct FlatImport<'a> {
    flat: &'a Sketch2D,
    placement: &'a FlatPlacement<'a>,
    recipe: &'a mut SpatialSketchRecipe,
    ids: &'a mut RecipeIdAllocator,
    copies: BTreeMap<SketchEntityId, (SketchEntityId, [f64; 3])>,
}

impl<'a> FlatImport<'a> {
    /// The center of a circle is a position in a 3D sketch, thus it gets no point of its own.
    pub(super) fn new(
        flat: &'a Sketch2D,
        placement: &'a FlatPlacement<'a>,
        recipe: &'a mut SpatialSketchRecipe,
        ids: &'a mut RecipeIdAllocator,
    ) -> Result<Self, String> {
        let mut import = Self {
            flat,
            placement,
            recipe,
            ids,
            copies: BTreeMap::new(),
        };
        import.add_points()?;
        Ok(import)
    }

    fn add_points(&mut self) -> Result<(), String> {
        let flat = self.flat;
        let points = flat.points().iter();
        let without = self.placement.without;
        for point in points.filter(|it| !is_only_center(flat, it.id) && !without.contains(&it.id)) {
            let place = (self.placement.place)(point.position)?;
            let id = push_points(self.recipe, &[place], self.ids)?[0];
            self.copies.insert(point.id, (id, place));
        }
        Ok(())
    }

    pub(super) fn add_curves(mut self) -> Result<(), String> {
        for line in self.flat.lines() {
            let [(start, _), (end, _)] =
                [self.copy(line.endpoints[0])?, self.copy(line.endpoints[1])?];
            push_line(self.recipe, [start, end], self.ids)?;
        }
        for arc in self.flat.arcs() {
            self.add_arc(arc)?;
        }
        self.add_circles()
    }

    fn copy(&self, id: SketchEntityId) -> Result<(SketchEntityId, [f64; 3]), String> {
        let copy = self.copies.get(&id).copied();
        copy.ok_or_else(|| {
            format!(
                "import: expected a point of the drawing, got entity {}",
                id.0
            )
        })
    }

    /// A clockwise turn about the normal is a counterclockwise turn about the opposite axis.
    fn add_arc(&mut self, arc: &SketchArc2D) -> Result<(), String> {
        let [(center, c), (start, s), (end, e)] = [
            self.copy(arc.center)?,
            self.copy(arc.start)?,
            self.copy(arc.end)?,
        ];
        let id = next(self.ids)?;
        let (arc, _) = SpatialSketchArc::from_center_start_end(
            id,
            center,
            start,
            end,
            c,
            s,
            e,
            self.turn_axis(arc),
        )?;
        self.recipe.arcs.push(arc);
        Ok(())
    }

    fn turn_axis(&self, arc: &SketchArc2D) -> [f64; 3] {
        let side = if arc.counter_clockwise { 1.0 } else { -1.0 };
        self.placement.normal.map(|part| side * part)
    }

    fn add_circles(&mut self) -> Result<(), String> {
        for circle in self.flat.circles() {
            let center = self
                .flat
                .point(circle.center)
                .map_err(|cause| cause.to_string())?;
            let place = (self.placement.place)(center.position)?;
            let made = SpatialSketchCircle::from_center_normal_x_axis_radius(
                next(self.ids)?,
                place,
                self.placement.normal,
                None,
                circle.radius,
                false,
            )?;
            self.recipe.circles.push(made);
        }
        Ok(())
    }
}

fn is_only_center(flat: &Sketch2D, id: SketchEntityId) -> bool {
    let is_center = flat.circles().iter().any(|circle| circle.center == id);
    is_center && !is_part_of_curve(flat, id)
}

/// True for the end of a line, and for each point of an arc.
pub(super) fn is_part_of_curve(flat: &Sketch2D, id: SketchEntityId) -> bool {
    let ends_line = flat.lines().iter().any(|line| line.endpoints.contains(&id));
    let is_in_arc = |arc: &SketchArc2D| [arc.center, arc.start, arc.end].contains(&id);
    ends_line || flat.arcs().iter().any(is_in_arc)
}

#[cfg(test)]
#[path = "spatial_sketch_import_tests.rs"]
mod tests;
