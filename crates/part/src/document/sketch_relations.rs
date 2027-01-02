// SPDX-License-Identifier: GPL-2.0-only
//! New constraints and dimensions of the sketches of the part (#4308).

use super::{PartDocument, validation_err};
use crate::eval_source::SketchSolveLimits;
use oblikovati_api::types::{
    OVER_CONSTRAINED_APPLY_DRIVEN, OVER_CONSTRAINED_APPLY_DRIVING, OVER_CONSTRAINED_PROMPT,
    OverConstrainedDimensionBehavior,
};
use oblikovati_api::wire::{
    AddConstraintArgs, AddConstraintResult, AddDimensionArgs, AddDimensionResult,
};
use oblikovati_command_core::SketchDimensionLabel;
use oblikovati_foundation::{Dimension, Document, DomainError, ParameterId, SketchConstraintId};
use oblikovati_sketch::{
    DocumentSketchId, Sketch2D, SketchConstraintSlice, SketchError, SketchPoint2D,
};

impl PartDocument {
    /// Add the geometric constraint of `request` to a sketch and solve the sketch.
    ///
    /// A constraint that the sketch can not satisfy is an error. For a constraint that the sketch
    /// has already, the reply gives the index of the existing one.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddConstraintArgs;
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn parallel(part: &mut PartDocument, sketch: DocumentSketchId) {
    ///     let entities = Some(vec![3, 6]);
    ///     let request = AddConstraintArgs { kind: "parallel".into(), entities, ..Default::default() };
    ///     part.add_sketch_constraint(sketch, &request).unwrap();
    /// }
    /// ```
    pub fn add_sketch_constraint(
        &mut self,
        sketch: DocumentSketchId,
        request: &AddConstraintArgs,
    ) -> Result<AddConstraintResult, DomainError> {
        let (geometry, id) = self.with_constraint(sketch, request)?;
        // A second equal constraint says nothing new and makes the sketch over-constrained. A new
        // line can have the constraint already, because the sketch infers it (#4436).
        if let Some(index) = geometry.repeated_relation(id) {
            return self.constraint_reply(sketch, request, index);
        }
        self.adopt_constraint(sketch, request, geometry)
    }

    /// Add a constraint as [`Self::add_sketch_constraint`] does, but refuse one that the sketch
    /// already has or that only repeats other constraints. The interactive tools use this.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddConstraintArgs;
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn again(part: &mut PartDocument, sketch: DocumentSketchId, request: &AddConstraintArgs) {
    ///     part.add_sketch_constraint(sketch, request).unwrap();
    ///     assert!(part.add_new_sketch_constraint(sketch, request).is_err());
    /// }
    /// ```
    pub fn add_new_sketch_constraint(
        &mut self,
        sketch: DocumentSketchId,
        request: &AddConstraintArgs,
    ) -> Result<AddConstraintResult, DomainError> {
        let (geometry, id) = self.with_constraint(sketch, request)?;
        self.require_unique_constraint(sketch, request, &geometry, id)?;
        self.adopt_constraint(sketch, request, geometry)
    }

    fn require_unique_constraint(
        &self,
        sketch: DocumentSketchId,
        request: &AddConstraintArgs,
        geometry: &Sketch2D,
        id: u64,
    ) -> Result<(), DomainError> {
        let entities = request.entities.as_deref().unwrap_or_default();
        let subject = format!("sketch constraint {:?} of {entities:?}", request.kind);
        if geometry.repeated_relation(id).is_some() {
            return Err(refused(
                subject,
                "a new constraint; this one already exists",
            ));
        }
        if self.adds_redundancy(sketch, geometry)? {
            return Err(refused(subject, OVER_CONSTRAINS));
        }
        Ok(())
    }

    fn with_constraint(
        &mut self,
        sketch: DocumentSketchId,
        request: &AddConstraintArgs,
    ) -> Result<(Sketch2D, u64), DomainError> {
        let anchors = self.sketch_anchors(sketch)?;
        let id = self.allocate_id()?;
        let mut geometry = self.sketch_geometry(sketch)?.clone();
        SketchConstraintSlice::add_constraint(
            &mut geometry,
            request,
            id,
            &self.parameters,
            &anchors,
        )?;
        Ok((geometry, id))
    }

    fn adopt_constraint(
        &mut self,
        sketch: DocumentSketchId,
        request: &AddConstraintArgs,
        geometry: Sketch2D,
    ) -> Result<AddConstraintResult, DomainError> {
        let index = geometry.geometric_constraints().count() - 1;
        let before = geometry.clone();
        self.replace_sketch_geometry(sketch, geometry)?;
        self.require_solved_sketch(sketch)?;
        let solved = self.sketch_geometry(sketch)?;
        if let Some(line) = solved.collapsed_line(&before) {
            let subject = format!("sketch constraint {:?} of line {}", request.kind, line.0);
            return Err(refused(subject, OVER_CONSTRAINS));
        }
        self.constraint_reply(sketch, request, index)
    }

    fn constraint_reply(
        &mut self,
        sketch: DocumentSketchId,
        request: &AddConstraintArgs,
        index: usize,
    ) -> Result<AddConstraintResult, DomainError> {
        Ok(AddConstraintResult {
            index: index as i64,
            kind: request.kind.clone(),
            dof: self.sketch_dof(sketch)?,
        })
    }

    /// Add the dimension of `request` to a sketch, with a new model parameter that drives it.
    ///
    /// A driving dimension that only repeats other constraints is an error.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddDimensionArgs;
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn radius(part: &mut PartDocument, sketch: DocumentSketchId) {
    ///     let (entities, expression) = (Some(vec![3]), "5 mm".to_owned());
    ///     let request = AddDimensionArgs { kind: "radius".into(), entities, expression, ..Default::default() };
    ///     part.add_sketch_dimension(sketch, &request).unwrap();
    /// }
    /// ```
    pub fn add_sketch_dimension(
        &mut self,
        sketch: DocumentSketchId,
        request: &AddDimensionArgs,
    ) -> Result<AddDimensionResult, DomainError> {
        // A program must get an error, because it can not see that a dimension became driven.
        self.add_dimension(sketch, request, OVER_CONSTRAINED_PROMPT)
    }

    fn add_dimension(
        &mut self,
        sketch: DocumentSketchId,
        request: &AddDimensionArgs,
        over_constrained: OverConstrainedDimensionBehavior,
    ) -> Result<AddDimensionResult, DomainError> {
        let mut geometry = self.sketch_geometry(sketch)?.clone();
        let (parameter, name) = self.add_dimension_parameter(sketch, &geometry, request)?;
        let id = self.allocate_id()?;
        SketchConstraintSlice::add_dimension(&mut geometry, request, id, parameter)?;
        self.resolve_dimension_redundancy(sketch, request, over_constrained, &mut geometry, id)?;
        self.commit_dimension(sketch, request, geometry, id, name)
    }

    fn resolve_dimension_redundancy(
        &self,
        sketch: DocumentSketchId,
        request: &AddDimensionArgs,
        over_constrained: OverConstrainedDimensionBehavior,
        geometry: &mut Sketch2D,
        id: u64,
    ) -> Result<(), DomainError> {
        let may_repeat = request.driven || over_constrained == OVER_CONSTRAINED_APPLY_DRIVING;
        if may_repeat || !self.adds_redundancy(sketch, geometry)? {
            return Ok(());
        }
        if over_constrained != OVER_CONSTRAINED_APPLY_DRIVEN {
            return Err(dimension_over_constrained(request));
        }
        geometry
            .set_dimension_reference(SketchConstraintId(id), true)
            .map_err(invalid)
    }

    fn commit_dimension(
        &mut self,
        sketch: DocumentSketchId,
        request: &AddDimensionArgs,
        geometry: Sketch2D,
        id: u64,
        parameter: String,
    ) -> Result<AddDimensionResult, DomainError> {
        let index = geometry.dimension_parameters().len() - 1;
        self.replace_sketch_geometry(sketch, geometry)?;
        self.require_solved_sketch(sketch)?;
        let measured = self.sketch_geometry(sketch)?.measure_dimension_raw(id);
        Ok(AddDimensionResult {
            index: index as i64,
            kind: request.kind.clone(),
            parameter,
            value: measured.map_err(invalid)?.0,
            dof: self.sketch_dof(sketch)?,
        })
    }

    /// The current size that `request` measures, as source text in the units of the document. A
    /// dimension with this size moves nothing.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddDimensionArgs;
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn print(part: &PartDocument, sketch: DocumentSketchId, length: &AddDimensionArgs) {
    ///     println!("{:?}", part.measured_dimension_source(sketch, length)); // "6.5750132 mm"
    /// }
    /// ```
    pub fn measured_dimension_source(
        &self,
        sketch: DocumentSketchId,
        request: &AddDimensionArgs,
    ) -> Result<String, DomainError> {
        let geometry = self.sketch_geometry(sketch)?;
        let size = SketchConstraintSlice::measured_size(geometry, request)?;
        let source = self.parameters.units().measured_expression(size);
        source.map_err(|cause| validation_err("measured dimension", cause))
    }

    /// The label that the dimension of `request` gets with its current size, before the user places
    /// it. The positions are on the sketch plane, and the document does not change.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddDimensionArgs;
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn show(part: &PartDocument, sketch: DocumentSketchId, radius: &AddDimensionArgs) {
    ///     println!("{}", part.sketch_dimension_preview(sketch, radius).unwrap().text); // "16.771"
    /// }
    /// ```
    pub fn sketch_dimension_preview(
        &self,
        sketch: DocumentSketchId,
        request: &AddDimensionArgs,
    ) -> Result<SketchDimensionLabel, DomainError> {
        let request = AddDimensionArgs {
            expression: self.measured_dimension_source(sketch, request)?,
            ..request.clone()
        };
        let name = self.next_dimension_name(sketch)?;
        self.sketches
            .dimension_preview(sketch, (&request, &name), &self.parameters)
    }

    /// Add a dimension that an interactive tool makes. When it over-constrains the sketch,
    /// `over_constrained` says what it becomes; the document setting is the usual value. A second
    /// driving dimension of the same size is an error.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::AddDimensionArgs;
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn both(part: &mut PartDocument, sketch: DocumentSketchId, sizes: [AddDimensionArgs; 2]) {
    ///     let usual = part.sketch_settings().over_constrained_behavior;
    ///     part.add_tool_sketch_dimension(sketch, &sizes[0], usual).unwrap();
    ///     // The default setting makes a second size of the same circle a driven dimension.
    ///     part.add_tool_sketch_dimension(sketch, &sizes[1], usual).unwrap();
    /// }
    /// ```
    pub fn add_tool_sketch_dimension(
        &mut self,
        sketch: DocumentSketchId,
        request: &AddDimensionArgs,
        over_constrained: OverConstrainedDimensionBehavior,
    ) -> Result<AddDimensionResult, DomainError> {
        self.require_new_dimension(sketch, request)?;
        self.add_dimension(sketch, request, over_constrained)
    }

    /// A program gets the same refusal for each repeated size, but a user must see that the
    /// dimension is there already.
    fn require_new_dimension(
        &mut self,
        sketch: DocumentSketchId,
        request: &AddDimensionArgs,
    ) -> Result<(), DomainError> {
        // A driven dimension only measures, so it can repeat a size.
        if request.driven {
            return Ok(());
        }
        let mut geometry = self.sketch_geometry(sketch)?.clone();
        let id = self.allocate_id()?;
        SketchConstraintSlice::add_dimension(&mut geometry, request, id, id)?;
        if !geometry.has_equal_dimension(id) {
            return Ok(());
        }
        let entities = request.entities.as_deref().unwrap_or_default();
        let subject = format!("sketch dimension {:?} of {entities:?}", request.kind);
        Err(refused(subject, "a new dimension; this one already exists"))
    }

    /// Make a dimension driven, or make it set its size again. A dimension that sets its size
    /// again starts with the measured size, thus the sketch does not move.
    ///
    /// # Errors
    /// Refuses a dimension that would over-constrain the sketch.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn measure_only(part: &mut PartDocument, sketch: DocumentSketchId, dimension: u64) {
    ///     part.set_sketch_dimension_driven(sketch, dimension, true).unwrap();
    /// }
    /// ```
    pub fn set_sketch_dimension_driven(
        &mut self,
        sketch: DocumentSketchId,
        dimension: u64,
        driven: bool,
    ) -> Result<(), DomainError> {
        let id = SketchConstraintId(dimension);
        let mut geometry = self.sketch_geometry(sketch)?.clone();
        geometry
            .set_dimension_reference(id, driven)
            .map_err(invalid)?;
        if !driven {
            self.promote_dimension_to_driving(sketch, &geometry, id)?;
        }
        self.replace_sketch_geometry(sketch, geometry)?;
        self.require_solved_sketch(sketch)
    }

    fn promote_dimension_to_driving(
        &mut self,
        sketch: DocumentSketchId,
        geometry: &Sketch2D,
        id: SketchConstraintId,
    ) -> Result<(), DomainError> {
        self.keep_measured_size(geometry, id)?;
        if self.adds_redundancy(sketch, geometry)? {
            return Err(refused(
                format!("sketch dimension {}", id.0),
                OVER_CONSTRAINS,
            ));
        }
        Ok(())
    }

    fn keep_measured_size(
        &mut self,
        geometry: &Sketch2D,
        id: SketchConstraintId,
    ) -> Result<(), DomainError> {
        let size = geometry.measure_dimension(id).map_err(invalid)?;
        let parameter = dimension_parameter_id(geometry, id)?;
        let unit = if size.dimension == Dimension::Angle {
            "rad"
        } else {
            "cm"
        };
        self.parameters
            .set_expression(parameter, &format!("{} {unit}", size.value))
            .map_err(|cause| validation_err("sketch dimension expression", cause))?;
        self.on_parameters_changed(&[ParameterId::new(parameter)?])
    }

    /// True for the refusal of a dimension that over-constrains the sketch. The user can make this
    /// dimension driven.
    ///
    /// # Example
    /// ```
    /// assert!(!oblikovati_part::PartDocument::refuses_over_constraint("no open sketch"));
    /// ```
    pub fn refuses_over_constraint(refusal: &str) -> bool {
        refusal.contains("sketch dimension") && refusal.contains(OVER_CONSTRAINS)
    }

    fn add_dimension_parameter(
        &mut self,
        sketch: DocumentSketchId,
        geometry: &Sketch2D,
        request: &AddDimensionArgs,
    ) -> Result<(u64, String), DomainError> {
        let quantity = SketchConstraintSlice::dimension_quantity(geometry, request)?;
        let name = self.reserve_dimension_name(sketch)?;
        let id = self.allocate_id()?;
        self.parameters
            .insert_scalar_expression(id, &name, &request.expression, quantity)
            .map_err(|cause| validation_err("sketch dimension expression", cause))?;
        self.on_parameters_changed(&[ParameterId::new(id)?])?;
        Ok((id, name))
    }

    pub(super) fn sketch_geometry(
        &self,
        sketch: DocumentSketchId,
    ) -> Result<&Sketch2D, DomainError> {
        self.sketches
            .get(sketch)
            .map(|placed| placed.geometry())
            .map_err(invalid)
    }

    fn sketch_anchors(&self, sketch: DocumentSketchId) -> Result<Vec<SketchPoint2D>, DomainError> {
        self.to_eval_snapshot()
            .resolve_sketch_projected_points(sketch)
            .map_err(invalid)
    }

    fn require_solved_sketch(&self, sketch: DocumentSketchId) -> Result<(), DomainError> {
        let anchors = self
            .to_eval_snapshot()
            .resolve_sketch_projected_points(sketch);
        self.sketches
            .get(sketch)
            .map_err(invalid)?
            .require_converged_with_projection_inputs(&self.parameters, &anchors)
            .map(|_| ())
            .map_err(|cause| validation_err("sketch solve", cause))
    }

    fn sketch_dof(&self, sketch: DocumentSketchId) -> Result<i64, DomainError> {
        let tolerance = SketchSolveLimits::default().rank_tolerance;
        let status = self.analyze_sketch_constraints(sketch, tolerance);
        status.map(|status| status.dof).map_err(invalid)
    }

    /// True when `candidate` has more dependent equations than the current sketch.
    fn adds_redundancy(
        &self,
        sketch: DocumentSketchId,
        candidate: &Sketch2D,
    ) -> Result<bool, DomainError> {
        let anchors = self.sketch_anchors(sketch)?;
        let tolerance = SketchSolveLimits::default().rank_tolerance;
        let redundant = |geometry: &Sketch2D| {
            geometry
                .analyze_with_grounded_points(&self.parameters, &anchors, tolerance)
                .map(|structure| structure.redundant_equations)
                .map_err(invalid)
        };
        Ok(redundant(candidate)? > redundant(self.sketch_geometry(sketch)?)?)
    }
}

const OVER_CONSTRAINS: &str = "a size or relation that other constraints do not set; this one \
    over-constrains the sketch (a driven dimension can measure it)";

pub(super) fn invalid(cause: SketchError) -> DomainError {
    cause.into_domain_error()
}

fn refused(subject: String, expected: &str) -> DomainError {
    DomainError::Validation {
        subject,
        expected: expected.into(),
    }
}

fn dimension_over_constrained(request: &AddDimensionArgs) -> DomainError {
    let entities = request.entities.as_deref().unwrap_or_default();
    let subject = format!("sketch dimension {:?} of {entities:?}", request.kind);
    refused(subject, OVER_CONSTRAINS)
}

fn dimension_parameter_id(geometry: &Sketch2D, id: SketchConstraintId) -> Result<u64, DomainError> {
    geometry
        .dimension_parameters()
        .into_iter()
        .find(|(owner, _)| *owner == id.0)
        .map(|(_, parameter)| parameter)
        .ok_or_else(|| {
            refused(
                format!("sketch dimension {}", id.0),
                "a dimension with a parameter",
            )
        })
}
