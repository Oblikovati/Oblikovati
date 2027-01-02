// SPDX-License-Identifier: GPL-2.0-only
//! Lines at exact positions, as a program places them, with the relations that they get (#4436).
//!
//! A program gives the position that it wants. Thus a line joins only a point at its own position,
//! and it gets only a relation that is true already. No geometry moves.

use super::{SketchWireSession, line_inference::LineInference, tool_recipe::ToolPoint};
use crate::{
    sketch::{Sketch2D, SketchConstraintId, SketchEntityId, SketchError, relation_shape},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_api::wire::{
    AddSketchEntityResult, AppliedConstraintInference, AppliedPointInference,
};
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use oblikovati_parameters::ParameterSheet;

/// The contract name of `SKETCH_INFERENCE_ON_POINT`.
const ON_POINT: &str = "onPoint";

impl SketchWireSession {
    /// Add a line between two positions. The settings of the document select if the line joins
    /// the points at its ends and gets a horizontal, vertical, parallel, or perpendicular
    /// relation. The reply names all that the line got.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::RecipeIdAllocator;
    /// use oblikovati_sketch::{Sketch2D, SketchWireSession};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let (mut sketch, mut ids) = (Sketch2D::default(), RecipeIdAllocator::default());
    /// let ends = [[1.0, 0.0], [1.0, 5.0]];
    /// let session = SketchWireSession::default();
    /// let made = session.place_line((1, &mut sketch), ends, &sheet, &mut ids).unwrap();
    /// assert_eq!(made.inferred_constraints.unwrap()[0].kind, "vertical");
    /// ```
    pub fn place_line(
        &self,
        (id, sketch): (u64, &mut Sketch2D),
        ends: [[f64; 2]; 2],
        parameters: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
    ) -> Result<AddSketchEntityResult, DomainError> {
        let inference = LineInference::of(self, id).map_err(SketchError::into_domain_error)?;
        let mut placement = Placement { sketch, ids };
        placement
            .line(inference.as_ref(), ends, parameters)
            .map_err(SketchError::into_domain_error)
    }
}

struct Placement<'a> {
    sketch: &'a mut Sketch2D,
    ids: &'a mut RecipeIdAllocator,
}

impl Placement<'_> {
    fn line(
        &mut self,
        inference: Option<&LineInference>,
        ends: [[f64; 2]; 2],
        parameters: &ParameterSheet,
    ) -> Result<AddSketchEntityResult, SketchError> {
        let (start, end) = (self.end(inference, ends[0])?, self.end(inference, ends[1])?);
        let aligned = inference
            .map(|it| it.align(self.sketch, vec![start.1, end.1], parameters.units()))
            .transpose()?;
        let line = self.fresh_id()?;
        self.sketch.add_line(line, [start.0, end.0])?;
        let added = self.apply_aligned(aligned, line, parameters)?;
        build_line_result(self.sketch, line, [start, end], added)
    }

    fn apply_aligned(
        &mut self,
        aligned: Option<super::line_inference::AlignedLines>,
        line: SketchEntityId,
        parameters: &ParameterSheet,
    ) -> Result<Vec<SketchConstraintId>, SketchError> {
        match aligned {
            Some(aligned) => aligned.relate(self.sketch, &[line], parameters, self.ids),
            None => Ok(Vec::new()),
        }
    }
}

fn build_line_result(
    sketch: &Sketch2D,
    line: SketchEntityId,
    [start, end]: [(SketchEntityId, ToolPoint); 2],
    added: Vec<SketchConstraintId>,
) -> Result<AddSketchEntityResult, SketchError> {
    let relations = added.into_iter().map(|id| applied(sketch, id));
    Ok(AddSketchEntityResult {
        entity_id: line.0,
        kind: "line".into(),
        point_i_ds: Some(vec![start.0.0, end.0.0]),
        inferred_constraints: Some(relations.collect::<Result<_, _>>()?),
        inferred_points: Some([start.1, end.1].iter().filter_map(joined).collect()),
        ..Default::default()
    })
}

impl Placement<'_> {
    /// The point of a line end: the point of the sketch at this position, or a new one.
    fn end(
        &mut self,
        inference: Option<&LineInference>,
        at: [f64; 2],
    ) -> Result<(SketchEntityId, ToolPoint), SketchError> {
        let known = inference
            .map(|it| it.point_at(self.sketch, at, GEOMETRIC_COINCIDENCE_TOL))
            .transpose()?
            .flatten();
        if let Some(id) = known {
            let mut point = ToolPoint::exact(self.sketch.point(id)?.position);
            point.owned = Some(id);
            return Ok((id, point));
        }
        let id = self.fresh_id()?;
        self.sketch.add_defining_point(id, at)?;
        Ok((id, ToolPoint::exact(at)))
    }

    fn fresh_id(&mut self) -> Result<SketchEntityId, SketchError> {
        let id = self.ids.allocate();
        id.map(SketchEntityId)
            .map_err(|cause| SketchError::Definition(format!("new line: {cause}")))
    }
}

fn joined(end: &ToolPoint) -> Option<AppliedPointInference> {
    let id = end.owned?.0;
    Some(AppliedPointInference {
        kind: ON_POINT.into(),
        point_id: id,
        entities: Some(vec![id]),
    })
}

fn applied(
    sketch: &Sketch2D,
    id: SketchConstraintId,
) -> Result<AppliedConstraintInference, SketchError> {
    let index = sketch.geometric_constraint_index(id)?;
    let row = sketch.geometric_constraints().nth(index);
    let (kind, entities) = row
        .and_then(|row| relation_shape(&row.relation))
        .ok_or_else(|| {
            SketchError::Definition(format!("relation {id:?}: expected a geometric relation"))
        })?;
    Ok(AppliedConstraintInference {
        kind: kind.0.into_owned(),
        constraint_index: index as i64,
        entities: Some(entities.into_iter().map(|entity| entity.0).collect()),
    })
}
