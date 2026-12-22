// SPDX-License-Identifier: GPL-2.0-only
//! Unit-density mass integrals of the solid and sheet bodies of an [`EvaluatedPart`].
use super::evaluated::{EvaluatedPart, eval_err};
use crate::kernel::{AnalyticBodyProperties, NamedSolid, analytic_body::compose_body_properties};
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// Compose every solid body into one unit-density system: summed volume and area, combined
    /// centroid, and parallel-axis inertia. A `shell_thickness` (cm) above zero also includes each
    /// open surface body as a uniform sheet. Returns `None` when no body has mass.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(evaluated.combined_mass_integrals(0.0).unwrap().is_none());
    /// ```
    pub fn combined_mass_integrals(
        &self,
        shell_thickness: f64,
    ) -> Result<Option<AnalyticBodyProperties>, DomainError> {
        let bodies = self.evaluation().ordered_bodies();
        let items: Result<Vec<_>, _> = bodies
            .filter(|body| shell_thickness > 0.0 || !body.is_surface())
            .map(|body| self.integrate(body, shell_thickness))
            .collect();
        compose_body_properties(&items?).map_err(|e| eval_err("combined_mass_integrals", e))
    }

    /// Integrate the body at `index` of `body.list`, which counts solid and surface bodies.
    /// Example: `evaluated.body_mass_integrals(0, 0.0)?` for the first solid body.
    pub fn body_mass_integrals(
        &self,
        index: usize,
        shell_thickness: f64,
    ) -> Result<AnalyticBodyProperties, DomainError> {
        let bodies: Vec<_> = self.evaluation().ordered_bodies().collect();
        let body = bodies.get(index).copied().ok_or_else(|| {
            let expected = format!("0 <= index < {}", bodies.len());
            eval_err(format!("body index {index}"), expected)
        })?;
        if body.is_surface() && shell_thickness == 0.0 {
            return Err(eval_err(
                format!("body index {index}: open surface body without a wall thickness"),
                "a solid body, or shellThicknessCm above 0",
            ));
        }
        self.integrate(body, shell_thickness)
    }

    fn integrate(
        &self,
        body: &NamedSolid,
        shell_thickness: f64,
    ) -> Result<AnalyticBodyProperties, DomainError> {
        body.mass_integrals(self.scope(), self.document_guid(), shell_thickness)
            .map_err(|e| eval_err("mass_integrals", e))
    }
}
