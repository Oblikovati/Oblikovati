// SPDX-License-Identifier: GPL-2.0-only
//! A new placed sketch, and its identity, name, and geometry.
use super::{DocumentSketchId, PlacedSketch, SketchDrafting, SketchLineStyle, SketchPlacement};
use crate::sketch::{Sketch2D, SketchError};
use oblikovati_parameters::ParameterCollection;
use oblikovati_solve::diagnostics::ConstraintStructure;

type NewPlacedParts = (DocumentSketchId, String, SketchPlacement, Sketch2D);

impl PlacedSketch {
    pub(super) fn new(
        id: DocumentSketchId,
        name: &str,
        placement: SketchPlacement,
        geometry: Sketch2D,
    ) -> Self {
        Self::from_parts((id, name.into(), placement, geometry))
    }

    fn from_parts((id, name, placement, geometry): NewPlacedParts) -> Self {
        Self {
            id,
            name,
            visible: true,
            glyph_display: Default::default(),
            line_style: SketchLineStyle::default(),
            placement,
            orientation: None,
            frame_edit: None,
            point_projections: Vec::new(),
            geometry_projections: Vec::new(),
            block_instances: Vec::new(),
            images: Vec::new(),
            drafting: SketchDrafting::default(),
            geometry,
            evaluation: None,
        }
    }
    /// Inspect the saved local sketch ID; example: `sketch.id()`.
    pub fn id(&self) -> DocumentSketchId {
        self.id
    }
    /// Inspect the authored name; example: `sketch.name()`.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Inspect the immutable geometry owner; example: `sketch.geometry().points()`.
    pub fn geometry(&self) -> &Sketch2D {
        &self.geometry
    }
    /// Count the free directions of `geometry` with the references of this sketch: a projected
    /// point, such as the origin, belongs to its source and cannot move.
    pub(crate) fn structure_of(
        &self,
        geometry: &Sketch2D,
        parameters: &ParameterCollection<u64>,
        rank_tolerance: f64,
    ) -> Result<ConstraintStructure, SketchError> {
        let anchors = self
            .unconstrained_anchor_ids()
            .into_iter()
            .map(|id| geometry.point(id).copied())
            .collect::<Result<Vec<_>, _>>()?;
        geometry.analyze_with_grounded_points(parameters, &anchors, rank_tolerance)
    }

    fn unconstrained_anchor_ids(&self) -> Vec<crate::sketch::SketchEntityId> {
        let mut ids: Vec<_> = self
            .point_projections
            .iter()
            .map(|projection| projection.anchor)
            .chain(
                self.geometry_projections
                    .iter()
                    .filter(|proj| proj.ground_constraint.is_none())
                    .flat_map(|proj| proj.points.iter().copied()),
            )
            .collect();
        ids.sort_by_key(|id| id.0);
        ids.dedup();
        ids
    }
    /// A copy with other geometry, for a preview that the document does not keep.
    pub(crate) fn with_geometry(&self, geometry: Sketch2D) -> Self {
        Self {
            geometry,
            ..self.clone()
        }
    }
}
