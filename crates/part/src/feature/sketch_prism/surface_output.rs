// SPDX-License-Identifier: GPL-2.0-only
//! An extrusion that makes a surface: the sides of the profile, without caps (#4432).
use super::*;

impl SketchPrismDefinition {
    /// Make a surface body and not a solid. The profile can then be an open chain of curves.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn surface(def: SketchPrismDefinition) { let _sheet = def.with_surface_output(true); }
    /// ```
    pub fn with_surface_output(mut self, surface: bool) -> Result<Self, SketchPrismError> {
        if surface && let Some(reason) = self.surface_refusal() {
            let message = format!("extrude surface output: {reason}");
            return Err(self.decline(SketchPrismCause::Definition(message)));
        }
        self.surface = surface;
        Ok(self)
    }

    /// Inspect whether the extrusion makes a surface body.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _surface = def.is_surface(); }
    /// ```
    pub fn is_surface(&self) -> bool {
        self.surface
    }

    fn surface_refusal(&self) -> Option<String> {
        if let Some(operation) = self.boolean_operation() {
            return Some(format!("got operation {operation}, expected none"));
        }
        if matches!(self.extent, Some(SketchPrismExtent::Directional { .. })) {
            return Some("got an end at a face or a body, expected a distance".into());
        }
        if self.thin_feature.is_some() {
            return Some("got a wall thickness, expected none".into());
        }
        let profiles = 1 + self.additional_outputs.len();
        let holes = self.selection.holes.len();
        (profiles + holes > 1).then(|| {
            format!("got {profiles} profiles with {holes} inner loops, expected one boundary")
        })
    }
}
