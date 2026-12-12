// SPDX-License-Identifier: GPL-2.0-only
//! Authored prism inputs, separate from kernel results and the complete extrude feature contract.
mod boolean;
mod end_condition;
mod error;
mod extent;
mod recipe;
mod resolve;
pub(crate) mod spatial_coplanar;
pub(crate) mod validation;
mod wrapped;
use super::work_geometry::{DatumAngle, DatumLength};
use crate::{document_sketch::DocumentSketchId, sketch::SketchEntityId};
pub use boolean::{PrismBoolean, SketchPrismTarget};
pub use end_condition::ExtrudeEndCondition;
pub use error::{SketchPrismCause, SketchPrismError};
pub use extent::{
    SketchPrismExtent, SurfaceExtrudeBound, SurfaceExtrudeBounds, ThroughAllDirection,
};
pub use recipe::SketchPrismRecipe;
pub use resolve::ResolvedSketchPrism;
pub use wrapped::{ResolvedWrappedCylinderPrism, WrappedCylinderExtrudeKind};
/// One authored curve in a directed boundary; reversal changes traversal, not its source identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchDirectedCurve {
    #[serde(alias = "line")]
    pub curve: SketchEntityId,
    pub reversed: bool,
}
/// Explicit ordered boundaries over shared authored endpoints; this is not automatic region detection.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchPrismSelection {
    pub outer: Vec<SketchDirectedCurve>,
    pub holes: Vec<Vec<SketchDirectedCurve>>,
}
/// One additional region and its permanent output slot within an Extrude.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchPrismOutput {
    pub slot: u32,
    pub selection: SketchPrismSelection,
}
/// Validated authored input. Evaluated coordinates, solve reports and native shapes are not stored here.
#[derive(Clone, Debug)]
pub struct SketchPrismDefinition {
    sketch: DocumentSketchId,
    selection: SketchPrismSelection,
    additional_outputs: Vec<SketchPrismOutput>,
    displacement: [DatumLength; 3],
    direction: SketchPrismDirection,
    second_depth: Option<DatumLength>,
    taper: Option<DatumAngle>,
    extent: Option<SketchPrismExtent>,
    boolean_target: Option<SketchPrismTarget>,
    flip_side_to_cut: bool,
}
/// Placement of the extrusion span relative to the source sketch plane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchPrismDirection {
    #[default]
    Positive,
    Negative,
    Symmetric,
    Asymmetric,
}
impl SketchPrismDefinition {
    /// Validate authored identities and scalar sources before adoption.
    /// Example: `SketchPrismDefinition::new(sketch_id, selection, [DatumLength::Constant(0.), DatumLength::Constant(0.), DatumLength::Parameter(3)])?`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::new(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn new(
        sketch: DocumentSketchId,
        selection: SketchPrismSelection,
        displacement: [DatumLength; 3],
    ) -> Result<Self, SketchPrismError> {
        let definition = Self {
            sketch,
            selection,
            additional_outputs: Vec::new(),
            displacement,
            direction: SketchPrismDirection::Positive,
            second_depth: None,
            taper: None,
            extent: None,
            boolean_target: None,
            flip_side_to_cut: false,
        };
        validation::validate_sources(&definition).map_err(|cause| definition.decline(cause))?;
        Ok(definition)
    }
    /// Inspect the stable source sketch; example: `definition.sketch()` for owner incidence queries.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::sketch(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn sketch(&self) -> DocumentSketchId {
        self.sketch
    }
    /// Inspect source traversal without derived coordinates; example: `definition.selection().outer`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::selection(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn selection(&self) -> &SketchPrismSelection {
        &self.selection
    }
    /// Inspect each authored sibling by stable slot, e.g. `definition.additional_outputs()`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::additional_outputs(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn additional_outputs(&self) -> &[SketchPrismOutput] {
        &self.additional_outputs
    }
    /// Add independently named solids to the primary selection for a New Solid extrusion.
    /// Example: `definition.with_additional_outputs(vec![SketchPrismOutput { slot: 1, selection }])?`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::with_additional_outputs(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn with_additional_outputs(
        mut self,
        mut outputs: Vec<SketchPrismOutput>,
    ) -> Result<Self, SketchPrismError> {
        outputs.sort_unstable_by_key(|output| output.slot);
        let mut last = 0;
        for output in &outputs {
            if output.slot <= last {
                return Err(self.decline(SketchPrismCause::Definition(format!(
                    "extrusion output slot {}: expected a distinct nonzero slot",
                    output.slot
                ))));
            }
            validation::validate_selection(&output.selection)
                .map_err(|cause| self.decline(cause))?;
            last = output.slot;
        }
        self.additional_outputs = outputs;
        Ok(self)
    }
    /// Inspect local X, Y and normal scalar sources; example: `definition.displacement()[2]`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::displacement(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn displacement(&self) -> [DatumLength; 3] {
        self.displacement
    }
    /// Set how a positive authored depth is placed; example: `definition.with_direction(SketchPrismDirection::Symmetric)?`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::with_direction(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn with_direction(
        mut self,
        direction: SketchPrismDirection,
    ) -> Result<Self, SketchPrismError> {
        self.direction = direction;
        validation::validate_sources(&self).map_err(|cause| self.decline(cause))?;
        Ok(self)
    }
    /// Read the span placement; example: `definition.direction()` when opening Edit Feature.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::direction(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn direction(&self) -> SketchPrismDirection {
        self.direction
    }
    /// Inspect the authored takeoff angle. Example: `definition.taper()`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::taper(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn taper(&self) -> Option<DatumAngle> {
        self.taper
    }

    /// Set the takeoff angle of a single-sided extrusion. Example: `definition.with_taper(Some(angle))?`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::with_taper(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn with_taper(mut self, angle: Option<DatumAngle>) -> Result<Self, SketchPrismError> {
        self.taper = angle.filter(
            |source| !matches!(source.source(), DatumLength::Constant(value) if value == 0.),
        );
        validation::validate_sources(&self).map_err(|cause| self.decline(cause))?;
        Ok(self)
    }

    /// Read Distance B when present; example: `definition.second_depth()` for the edit panel.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::second_depth(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn second_depth(&self) -> Option<DatumLength> {
        self.second_depth
    }
    /// Return the authored plane bounds, if any. Example: `definition.extent()` before exposing distance edits.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::extent(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn extent(&self) -> Option<&SketchPrismExtent> {
        self.extent.as_ref()
    }
    /// Set the opposite-side depth; example: `definition.with_second_depth(DatumLength::Constant(0.5))?`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::with_second_depth(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn with_second_depth(mut self, depth: DatumLength) -> Result<Self, SketchPrismError> {
        self.second_depth = Some(depth);
        self.with_direction(SketchPrismDirection::Asymmetric)
    }
    /// Replace the authored depth without changing its direction.
    /// Example: `definition.with_normal_source(DatumLength::Parameter(3))?`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::with_normal_source(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn with_normal_source(&self, depth: DatumLength) -> Result<Self, SketchPrismError> {
        let mut next = self.clone();
        next.displacement[2] = depth;
        validation::validate_sources(&next).map_err(|cause| next.decline(cause))?;
        Ok(next)
    }
    /// Inspect whether a Cut extrusion keeps material inside the profile and cuts outside (#4228).
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::flip_side_to_cut(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn flip_side_to_cut(&self) -> bool {
        self.flip_side_to_cut
    }
    /// Set whether a Cut extrusion cuts outside the profile instead of inside (#4228).
    /// Example: `definition.with_flip_side_to_cut(true)?`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::with_flip_side_to_cut(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn with_flip_side_to_cut(mut self, flip: bool) -> Result<Self, SketchPrismError> {
        if flip
            && !matches!(
                self.boolean_target
                    .as_ref()
                    .map(SketchPrismTarget::operation),
                Some(PrismBoolean::Cut)
            )
        {
            return Err(self.decline(SketchPrismCause::Definition(
                "extrude flip side to cut: expected operation Cut".into(),
            )));
        }
        self.flip_side_to_cut = flip;
        Ok(self)
    }
    /// Replace directional extent scalar sources when owned parameters are allocated (#4228).
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::with_directional_length_sources(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn with_directional_length_sources(
        mut self,
        first_source: Option<DatumLength>,
        second_source: Option<DatumLength>,
    ) -> Result<Self, SketchPrismError> {
        if let Some(SketchPrismExtent::Directional { first, second }) = &mut self.extent {
            if let Some(src) = first_source {
                *first = first.with_length_source(src);
            }
            if let (Some(cond), Some(src)) = (second.as_mut(), second_source) {
                *cond = cond.with_length_source(src);
            }
        }
        validation::validate_sources(&self).map_err(|cause| self.decline(cause))?;
        Ok(self)
    }
    /// Compare exact authored values, including signed zero; example: `before.same_recipe(&after)`.
    ///
    /// # Example
    /// ```ignore
    /// // Call `SketchPrismDefinition::same_recipe(...)` on an active `SketchPrismDefinition` instance.
    /// ```
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.sketch == other.sketch
            && self.selection == other.selection
            && self.additional_outputs == other.additional_outputs
            && self.direction == other.direction
            && match (&self.extent, &other.extent) {
                (None, None) => true,
                (Some(a), Some(b)) => a.same_recipe(b),
                _ => false,
            }
            && self.boolean_target == other.boolean_target
            && self.flip_side_to_cut == other.flip_side_to_cut
            && match (self.taper, other.taper) {
                (None, None) => true,
                (Some(a), Some(b)) => a.same_recipe(b),
                _ => false,
            }
            && match (self.second_depth, other.second_depth) {
                (None, None) => true,
                (Some(a), Some(b)) => a.same_recipe(b),
                _ => false,
            }
            && self
                .displacement
                .into_iter()
                .zip(other.displacement)
                .all(|(a, b)| a.same_recipe(b))
    }
    fn decline(&self, cause: SketchPrismCause) -> SketchPrismError {
        SketchPrismError {
            sketch: self.sketch,
            cause: Box::new(cause),
        }
    }
}

impl PartialEq for SketchPrismDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.same_recipe(other)
    }
}
