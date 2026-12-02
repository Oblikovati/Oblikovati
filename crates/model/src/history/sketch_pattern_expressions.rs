// SPDX-License-Identifier: GPL-2.0-only
use super::{DocumentSnapshot, RecipeReservations};
use crate::{
    document_sketch::DocumentSketchId,
    quantity::Dimension,
    sketch::{
        SketchCircularPattern, SketchCircularPatternDefinition, SketchCopyError, SketchEntityId,
        SketchError, SketchPatternBoundary, SketchRectangularPattern,
        SketchRectangularPatternDefinition, SketchRectangularPatternLayout,
        SketchRectangularPatternMember, SketchRectangularPatternOptions, compute_boundary_excluded,
    },
};
use std::collections::BTreeSet;

/// Circular pattern inputs before its angle expression is evaluated.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchCircularPatternRequest {
    pub seed: Vec<SketchEntityId>,
    pub center: [f64; 2],
    pub count: u32,
    pub count_value: Option<f64>,
    pub angle: String,
    pub fitted: bool,
    pub reverse: bool,
    pub symmetric: bool,
    pub associative: bool,
    pub boundary: Option<SketchPatternBoundary>,
    pub suppressed: BTreeSet<u32>,
}

/// Rectangular pattern inputs before their spacing expressions receive owned parameter IDs.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchRectangularPatternRequest {
    pub seed: Vec<SketchEntityId>,
    pub counts: [u32; 2],
    pub directions: [[f64; 2]; 2],
    pub spacing: [String; 2],
    pub fitted: bool,
    pub suppressed: BTreeSet<[u32; 2]>,
    pub associative: bool,
    pub options: SketchRectangularPatternOptions,
}
impl DocumentSnapshot {
    /// Edit a recorded pattern and its owned spacing expressions atomically.
    /// Example: `snapshot.edit_pattern_from_expressions(sketch, pattern, request, reservations)?;`.
    pub fn edit_pattern_from_expressions(
        &mut self,
        sketch: DocumentSketchId,
        pattern: SketchEntityId,
        request: SketchRectangularPatternRequest,
        reservations: &mut RecipeReservations<'_>,
    ) -> Result<crate::sketch::SketchRectangularPatternEdit, SketchCopyError> {
        self.edit_pattern_from_expressions_inner(sketch, pattern, request, reservations, false)
    }
    /// Preview an edit of a recorded pattern, applying fractional fitted spacing in preview.
    pub fn preview_edit_pattern_from_expressions(
        &mut self,
        sketch: DocumentSketchId,
        pattern: SketchEntityId,
        request: SketchRectangularPatternRequest,
        reservations: &mut RecipeReservations<'_>,
    ) -> Result<crate::sketch::SketchRectangularPatternEdit, SketchCopyError> {
        self.edit_pattern_from_expressions_inner(sketch, pattern, request, reservations, true)
    }
    fn edit_pattern_from_expressions_inner(
        &mut self,
        sketch: DocumentSketchId,
        pattern: SketchEntityId,
        request: SketchRectangularPatternRequest,
        reservations: &mut RecipeReservations<'_>,
        preview_fractional: bool,
    ) -> Result<crate::sketch::SketchRectangularPatternEdit, SketchCopyError> {
        let geometry = self
            .sketches
            .get(sketch)
            .map_err(SketchCopyError::Sketch)?
            .geometry();
        let old = geometry
            .rectangular_patterns()
            .iter()
            .find(|row| row.id == pattern)
            .ok_or_else(|| {
                SketchCopyError::Sketch(SketchError::Definition(format!(
                    "pattern {pattern:?}: expected a recorded rectangular pattern"
                )))
            })?;
        let spacing = old.definition.spacing;
        if spacing[0] == spacing[1] && request.spacing[0] != request.spacing[1] {
            return Err(SketchCopyError::Sketch(SketchError::Definition(format!(
                "pattern {pattern:?} shared spacing parameter {}: expected matching expressions",
                spacing[0]
            ))));
        }
        let mut candidate = self.clone();
        for (id, source) in spacing.into_iter().zip(&request.spacing) {
            candidate.update_pattern_spacing(id, source)?;
        }
        let mut options = request.options.clone();
        let spacing_values = candidate.resolve_pattern_spacing_values(spacing)?;
        options.boundary_excluded = candidate.compute_request_boundary_excluded(
            sketch,
            &request,
            spacing_values,
            preview_fractional,
        )?;
        let definition = SketchRectangularPatternDefinition {
            seed: request.seed.clone(),
            counts: request.counts,
            directions: request.directions,
            spacing,
            fitted: request.fitted,
            suppressed: request.suppressed.clone(),
            options,
        };
        let edit = if preview_fractional {
            candidate.preview_edit_rectangular_pattern_fractional(
                sketch,
                pattern,
                definition,
                reservations,
            )?
        } else {
            candidate.edit_rectangular_pattern(sketch, pattern, definition, reservations)?
        };
        if !request.associative && !preview_fractional {
            let mut geom = candidate
                .sketches
                .get(sketch)
                .map_err(SketchCopyError::Sketch)?
                .geometry()
                .clone();
            geom.detach_rectangular_pattern(pattern)
                .map_err(SketchCopyError::Sketch)?;
            candidate
                .sketches
                .replace_geometry(sketch, geom)
                .map_err(SketchCopyError::Sketch)?;
        }
        *self = candidate;
        Ok(edit)
    }
    fn update_pattern_spacing(&mut self, id: u64, source: &str) -> Result<(), SketchCopyError> {
        let old = self.parameters.get(id).ok_or_else(|| {
            SketchCopyError::Sketch(SketchError::Definition(format!(
                "pattern spacing parameter {id}: expected an existing source"
            )))
        })?;
        if old.source == source {
            return Ok(());
        }
        self.parameters.set_scalar_expression(id, source, Dimension::Length)
            .map_err(|cause| SketchCopyError::Sketch(SketchError::Definition(format!("pattern spacing parameter {id} expression {source:?}: expected an editable Model length: {cause}"))))
    }
    /// Create a pattern and its spacing expressions atomically.
    /// Example: `snapshot.create_pattern_from_expressions(sketch, request, reservations)?;`.
    pub fn create_pattern_from_expressions(
        &mut self,
        sketch: DocumentSketchId,
        request: SketchRectangularPatternRequest,
        reservations: &mut RecipeReservations<'_>,
    ) -> Result<SketchRectangularPattern, SketchCopyError> {
        self.create_pattern_from_expressions_inner(sketch, request, reservations, false)
    }
    /// Preview creating a pattern, applying fractional fitted spacing in preview.
    pub fn preview_create_pattern_from_expressions(
        &mut self,
        sketch: DocumentSketchId,
        request: SketchRectangularPatternRequest,
        reservations: &mut RecipeReservations<'_>,
    ) -> Result<SketchRectangularPattern, SketchCopyError> {
        self.create_pattern_from_expressions_inner(sketch, request, reservations, true)
    }
    fn create_pattern_from_expressions_inner(
        &mut self,
        sketch: DocumentSketchId,
        request: SketchRectangularPatternRequest,
        reservations: &mut RecipeReservations<'_>,
        preview_fractional: bool,
    ) -> Result<SketchRectangularPattern, SketchCopyError> {
        self.sketches.get(sketch).map_err(SketchCopyError::Sketch)?;
        let mut candidate = self.clone();
        if !request.associative {
            let pattern = candidate.create_nonassociative_pattern(
                sketch,
                request,
                reservations,
                preview_fractional,
            )?;
            *self = candidate;
            return Ok(pattern);
        }
        let spacing = [
            candidate.insert_pattern_spacing(sketch, &request.spacing[0], reservations)?,
            candidate.insert_pattern_spacing(sketch, &request.spacing[1], reservations)?,
        ];
        let spacing_values = candidate.resolve_pattern_spacing_values(spacing)?;
        let mut options = request.options.clone();
        options.boundary_excluded = candidate.compute_request_boundary_excluded(
            sketch,
            &request,
            spacing_values,
            preview_fractional,
        )?;
        let definition = SketchRectangularPatternDefinition {
            seed: request.seed,
            counts: request.counts,
            directions: request.directions,
            spacing,
            fitted: request.fitted,
            suppressed: request.suppressed,
            options,
        };
        let pattern = if preview_fractional {
            candidate.preview_create_rectangular_pattern_fractional(
                sketch,
                definition,
                reservations,
            )?
        } else {
            candidate.create_rectangular_pattern(sketch, definition, reservations)?
        };
        *self = candidate;
        Ok(pattern)
    }
    fn create_nonassociative_pattern(
        &mut self,
        sketch: DocumentSketchId,
        request: SketchRectangularPatternRequest,
        reservations: &mut RecipeReservations<'_>,
        preview_fractional: bool,
    ) -> Result<SketchRectangularPattern, SketchCopyError> {
        let spacing_values = [
            self.evaluate_positive_length(&request.spacing[0])?,
            self.evaluate_positive_length(&request.spacing[1])?,
        ];
        let mut options = request.options.clone();
        options.boundary_excluded = self.compute_request_boundary_excluded(
            sketch,
            &request,
            spacing_values,
            preview_fractional,
        )?;
        let vectors = [
            request.directions[0].map(|v| v * spacing_values[0]),
            request.directions[1].map(|v| v * spacing_values[1]),
        ];
        let layout = SketchRectangularPatternLayout {
            counts: request.counts,
            vectors,
            fitted: request.fitted,
            symmetric: options.symmetric,
            suppressed: request.suppressed.clone(),
            boundary_excluded: options.boundary_excluded.clone(),
            preview_counts: if preview_fractional {
                options.count_values
            } else {
                None
            },
        };
        let occurrences = layout.occurrences().map_err(SketchCopyError::Sketch)?;
        let ops: Vec<_> = occurrences.iter().map(|item| item.operation).collect();
        let reports =
            self.copy_selected_sketch_entities_batch(sketch, &request.seed, &ops, reservations)?;
        let members = occurrences
            .into_iter()
            .zip(reports)
            .map(|(item, report)| SketchRectangularPatternMember {
                index: item.index,
                entities: report.copies,
            })
            .collect();
        Ok(SketchRectangularPattern {
            id: SketchEntityId(0),
            definition: SketchRectangularPatternDefinition {
                seed: request.seed,
                counts: request.counts,
                directions: request.directions,
                spacing: [0, 0],
                fitted: request.fitted,
                suppressed: request.suppressed,
                options,
            },
            members,
        })
    }
    fn resolve_pattern_spacing_values(
        &self,
        spacing: [u64; 2],
    ) -> Result<[f64; 2], SketchCopyError> {
        let mut values = [0.0; 2];
        for (axis, id) in spacing.into_iter().enumerate() {
            let value = self
                .parameters
                .get(id)
                .and_then(|state| state.current_value())
                .ok_or_else(|| {
                    SketchCopyError::Sketch(SketchError::Definition(format!(
                        "pattern spacing parameter {id}: expected an existing evaluated parameter"
                    )))
                })?
                .value;
            if !value.is_finite() || value <= 0.0 {
                return Err(SketchCopyError::Sketch(SketchError::Definition(format!(
                    "pattern spacing parameter {id} value {value}: expected a positive length"
                ))));
            }
            values[axis] = value;
        }
        Ok(values)
    }
    fn evaluate_positive_length(&self, source: &str) -> Result<f64, SketchCopyError> {
        let quantity = self
            .parameters
            .evaluate_expression(source)
            .map_err(|cause| {
                SketchCopyError::Sketch(SketchError::Definition(format!(
                    "pattern spacing {source:?}: expected a valid length expression: {cause}"
                )))
            })?;
        if quantity.dimension != Dimension::Length
            || !quantity.value.is_finite()
            || quantity.value <= 0.0
        {
            return Err(SketchCopyError::Sketch(SketchError::Definition(format!(
                "pattern spacing {source:?}: expected a positive length"
            ))));
        }
        Ok(quantity.value)
    }
    fn compute_request_boundary_excluded(
        &self,
        sketch: DocumentSketchId,
        request: &SketchRectangularPatternRequest,
        spacing_values: [f64; 2],
        preview_fractional: bool,
    ) -> Result<BTreeSet<[u32; 2]>, SketchCopyError> {
        let Some(boundary) = &request.options.boundary else {
            return Ok(BTreeSet::new());
        };
        if boundary.regions.is_empty() {
            return Ok(BTreeSet::new());
        }
        let vectors = [
            request.directions[0].map(|v| v * spacing_values[0]),
            request.directions[1].map(|v| v * spacing_values[1]),
        ];
        let layout = SketchRectangularPatternLayout {
            counts: request.counts,
            vectors,
            fitted: request.fitted,
            symmetric: request.options.symmetric,
            suppressed: request.suppressed.clone(),
            boundary_excluded: BTreeSet::new(),
            preview_counts: if preview_fractional {
                request.options.count_values
            } else {
                None
            },
        };
        let offsets = layout.all_grid_offsets().map_err(SketchCopyError::Sketch)?;
        let geometry = self
            .sketches
            .get(sketch)
            .map_err(SketchCopyError::Sketch)?
            .geometry();
        Ok(compute_boundary_excluded(
            geometry,
            &request.seed,
            boundary,
            &offsets,
        ))
    }
    fn insert_pattern_spacing(
        &mut self,
        sketch: DocumentSketchId,
        source: &str,
        reservations: &mut RecipeReservations<'_>,
    ) -> Result<u64, SketchCopyError> {
        let name = reservations
            .allocate_dimension_name(sketch, &self.parameters)
            .map_err(SketchCopyError::Identity)?;
        let id = reservations.allocate().map_err(SketchCopyError::Identity)?;
        self.parameters
            .insert_scalar_expression(id, &name, source, Dimension::Length)
            .map_err(|cause| {
                SketchCopyError::Sketch(SketchError::Definition(format!(
                    "pattern spacing {source:?}: expected a valid length expression: {cause}"
                )))
            })?;
        Ok(id)
    }
    fn mutate_circular_pattern<T>(
        &mut self,
        sketch: DocumentSketchId,
        request: &SketchCircularPatternRequest,
        apply: impl FnOnce(
            &mut crate::sketch::Sketch2D,
            crate::sketch::SketchCircularPatternDefinition,
        ) -> Result<T, SketchCopyError>,
    ) -> Result<T, SketchCopyError> {
        let definition = self.resolve_circular_pattern_definition(sketch, request)?;
        let mut candidate = self.clone();
        let mut geometry = candidate
            .sketches
            .get(sketch)
            .map_err(SketchCopyError::Sketch)?
            .geometry()
            .clone();
        let output = apply(&mut geometry, definition)?;
        candidate
            .sketches
            .replace_geometry(sketch, geometry)
            .map_err(SketchCopyError::Sketch)?;
        *self = candidate;
        Ok(output)
    }

    /// Create a circular sketch pattern atomically.
    pub fn create_circular_pattern_from_expressions(
        &mut self,
        sketch: DocumentSketchId,
        request: SketchCircularPatternRequest,
        reservations: &mut RecipeReservations<'_>,
    ) -> Result<SketchCircularPattern, SketchCopyError> {
        let associative = request.associative;
        self.mutate_circular_pattern(sketch, &request, |geometry, definition| {
            let pattern_id = reservations
                .allocate_sketch_entity()
                .map_err(SketchCopyError::Identity)?;
            if associative {
                geometry.add_circular_pattern(pattern_id, definition, &mut || {
                    reservations.allocate_sketch_entity()
                })
            } else {
                let members = geometry
                    .add_circular_pattern_nonassociative(&definition, &mut || {
                        reservations.allocate_sketch_entity()
                    })?;
                Ok(SketchCircularPattern {
                    id: pattern_id,
                    definition,
                    members,
                })
            }
        })
    }

    /// Edit a recorded circular sketch pattern atomically (or convert to nonassociative copies).
    pub fn edit_circular_pattern_from_expressions(
        &mut self,
        sketch: DocumentSketchId,
        pattern: SketchEntityId,
        request: SketchCircularPatternRequest,
        reservations: &mut RecipeReservations<'_>,
    ) -> Result<Option<SketchCircularPattern>, SketchCopyError> {
        let associative = request.associative;
        self.mutate_circular_pattern(sketch, &request, |geometry, definition| {
            geometry.edit_circular_pattern(pattern, definition, associative, &mut || {
                reservations.allocate_sketch_entity()
            })
        })
    }

    fn resolve_circular_pattern_definition(
        &self,
        sketch: DocumentSketchId,
        request: &SketchCircularPatternRequest,
    ) -> Result<SketchCircularPatternDefinition, SketchCopyError> {
        self.sketches.get(sketch).map_err(SketchCopyError::Sketch)?;
        let angle = self
            .parameters
            .evaluate_expression(&request.angle)
            .map_err(|cause| {
                SketchCopyError::Sketch(SketchError::Definition(format!(
                    "circular pattern angle {:?}: expected a valid angle expression: {cause}",
                    request.angle
                )))
            })?;
        if angle.dimension != Dimension::Angle {
            return Err(SketchCopyError::Sketch(SketchError::Definition(format!(
                "circular pattern angle {:?}: expected an angle expression",
                request.angle
            ))));
        }
        Ok(SketchCircularPatternDefinition {
            seed: request.seed.clone(),
            center: request.center,
            count: request.count,
            sweep_radians: angle.value,
            suppressed: request.suppressed.clone(),
            count_value: request.count_value,
            fitted: request.fitted,
            reverse: request.reverse,
            symmetric: request.symmetric,
            boundary: request.boundary.clone(),
        })
    }
}
