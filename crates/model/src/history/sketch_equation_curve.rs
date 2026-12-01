// SPDX-License-Identifier: GPL-2.0-only
//! Document history operations for creating and editing 2D Sketch Equation Curves.
use super::{DocumentSnapshot, RecipeReservations, SketchPrimitiveCreationError};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{
        SketchEntityId, SketchEquationCurve2D, SketchEquationCurveInput, SketchError,
        evaluate_sketch_equation_curve,
    },
};

impl DocumentSnapshot {
    /// Add a 2D equation curve (and its open endpoints, if any) in one undoable candidate.
    pub fn create_sketch_equation_curve(
        &mut self,
        sketch: DocumentSketchId,
        input: SketchEquationCurveInput,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<SketchEntityId, SketchPrimitiveCreationError> {
        use SketchPrimitiveCreationError::Sketch;
        let eval = evaluate_sketch_equation_curve(&input, &self.parameters);
        if !eval.can_accept || eval.samples.len() < 2 {
            return Err(Sketch(SketchError::Definition(
                "equation curve definition: expected a valid non-degenerate curve".to_owned(),
            )));
        }
        let mut geometry = self
            .sketches
            .get(sketch)
            .map_err(Sketch)?
            .geometry()
            .clone();
        let id = ids
            .allocate_sketch_entity()
            .map_err(SketchPrimitiveCreationError::Identity)?;
        let ordinal = geometry.next_equation_curve_ordinal();
        let endpoints = if eval.closed {
            None
        } else {
            let start_id = ids
                .allocate_sketch_entity()
                .map_err(SketchPrimitiveCreationError::Identity)?;
            let end_id = ids
                .allocate_sketch_entity()
                .map_err(SketchPrimitiveCreationError::Identity)?;
            let first = eval.samples.first().copied().ok_or_else(|| {
                Sketch(SketchError::Definition("missing start sample".to_owned()))
            })?;
            let last =
                eval.samples.last().copied().ok_or_else(|| {
                    Sketch(SketchError::Definition("missing end sample".to_owned()))
                })?;
            geometry
                .add_defining_point(start_id, first)
                .map_err(Sketch)?;
            geometry.add_defining_point(end_id, last).map_err(Sketch)?;
            Some([start_id, end_id])
        };
        geometry
            .add_equation_curve(SketchEquationCurve2D {
                id,
                ordinal,
                representation: input.representation,
                coordinate_system: input.coordinate_system,
                expr_a: input.expr_a,
                expr_b: input.expr_b,
                min_expr: input.min_expr,
                max_expr: input.max_expr,
                offset: input.offset,
                rotation_deg: input.rotation_deg,
                endpoints,
                samples: eval.samples,
            })
            .map_err(Sketch)?;
        self.sketches
            .replace_geometry(sketch, geometry)
            .map_err(Sketch)?;
        Ok(id)
    }

    /// Edit an existing 2D equation curve in place, updating its samples and endpoints.
    pub fn edit_sketch_equation_curve(
        &mut self,
        sketch: DocumentSketchId,
        id: SketchEntityId,
        input: SketchEquationCurveInput,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<(), SketchPrimitiveCreationError> {
        use SketchPrimitiveCreationError::Sketch;
        let eval = evaluate_sketch_equation_curve(&input, &self.parameters);
        if !eval.can_accept || eval.samples.len() < 2 {
            return Err(Sketch(SketchError::Definition(
                "equation curve edit: expected a valid non-degenerate curve".to_owned(),
            )));
        }
        let mut geometry = self
            .sketches
            .get(sketch)
            .map_err(Sketch)?
            .geometry()
            .clone();
        let existing = geometry.equation_curve(id).map_err(Sketch)?.clone();
        let first =
            eval.samples.first().copied().ok_or_else(|| {
                Sketch(SketchError::Definition("missing start sample".to_owned()))
            })?;
        let last = eval
            .samples
            .last()
            .copied()
            .ok_or_else(|| Sketch(SketchError::Definition("missing end sample".to_owned())))?;
        let endpoints = if eval.closed {
            None
        } else if let Some([start_id, end_id]) = existing.endpoints {
            geometry.set_position(start_id, first).map_err(Sketch)?;
            geometry.set_position(end_id, last).map_err(Sketch)?;
            Some([start_id, end_id])
        } else {
            let start_id = ids
                .allocate_sketch_entity()
                .map_err(SketchPrimitiveCreationError::Identity)?;
            let end_id = ids
                .allocate_sketch_entity()
                .map_err(SketchPrimitiveCreationError::Identity)?;
            geometry
                .add_defining_point(start_id, first)
                .map_err(Sketch)?;
            geometry.add_defining_point(end_id, last).map_err(Sketch)?;
            Some([start_id, end_id])
        };
        geometry
            .replace_equation_curve(SketchEquationCurve2D {
                id,
                ordinal: existing.ordinal,
                representation: input.representation,
                coordinate_system: input.coordinate_system,
                expr_a: input.expr_a,
                expr_b: input.expr_b,
                min_expr: input.min_expr,
                max_expr: input.max_expr,
                offset: input.offset,
                rotation_deg: input.rotation_deg,
                endpoints,
                samples: eval.samples,
            })
            .map_err(Sketch)?;
        self.sketches
            .replace_geometry(sketch, geometry)
            .map_err(Sketch)?;
        Ok(())
    }
}
