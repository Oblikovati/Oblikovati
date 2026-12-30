// SPDX-License-Identifier: GPL-2.0-only
//! Authored prism inputs, separate from kernel results and the complete extrude feature contract.
mod boolean;
mod end_condition;
mod end_faces;
mod error;
mod extent;
mod recipe;
mod resolve;
pub(crate) mod spatial_coplanar;
mod surface_output;
mod tapers;
pub(crate) mod validation;
mod wrapped;
use super::thin_feature::{ResolvedThinFeature, ThinFeatureSpec};
use super::work_geometry::{DatumAngle, DatumLength};
use crate::{document_sketch::DocumentSketchId, sketch::SketchEntityId};
pub use boolean::{
    NamedSolidBodyRef, PrismBoolean, SketchPrismTarget, collect_named_solid_body_refs,
    parse_target_body_selectors, resolve_named_solid_ref_index,
};
pub use end_condition::ExtrudeEndCondition;
pub use end_faces::{CurvedEnd, EndFaceUse};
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
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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
    second_taper: Option<DatumAngle>,
    extent: Option<SketchPrismExtent>,
    boolean_target: Option<SketchPrismTarget>,
    additional_boolean_targets: Vec<SketchPrismTarget>,
    auto_boolean: Option<PrismBoolean>,
    flip_side_to_cut: bool,
    surface: bool,
    thin_feature: Option<ThinFeatureSpec>,
    end_faces: EndFaceUse,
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
type PrismSource = (DocumentSketchId, SketchPrismSelection, [DatumLength; 3]);

impl SketchPrismDefinition {
    /// Validate authored identities and scalar sources before adoption.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::{SketchPrismSelection, feature::{sketch_prism::SketchPrismDefinition, work_geometry::DatumLength}};
    /// # use oblikovati_sketch::DocumentSketchId;
    /// # fn build(sketch: DocumentSketchId, sel: SketchPrismSelection) {
    /// let _def = SketchPrismDefinition::new(sketch, sel, [DatumLength::Constant(0.0), DatumLength::Constant(0.0), DatumLength::Constant(2.0)]);
    /// # }
    /// ```
    pub fn new(
        sketch: DocumentSketchId,
        selection: SketchPrismSelection,
        displacement: [DatumLength; 3],
    ) -> Result<Self, SketchPrismError> {
        let definition = Self::empty((sketch, selection, displacement));
        validation::validate_sources(&definition).map_err(|cause| definition.decline(cause))?;
        Ok(definition)
    }

    fn empty((sketch, selection, displacement): PrismSource) -> Self {
        Self {
            sketch,
            selection,
            additional_outputs: Vec::new(),
            displacement,
            direction: SketchPrismDirection::Positive,
            second_depth: None,
            taper: None,
            second_taper: None,
            extent: None,
            boolean_target: None,
            additional_boolean_targets: Vec::new(),
            auto_boolean: None,
            flip_side_to_cut: false,
            surface: false,
            thin_feature: None,
            end_faces: EndFaceUse::default(),
        }
    }
    /// Inspect the stable source sketch identity for owner incidence queries.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _id = def.sketch(); }
    /// ```
    pub fn sketch(&self) -> DocumentSketchId {
        self.sketch
    }
    /// Inspect the source profile loop traversal without derived coordinates.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _outer = &def.selection().outer; }
    /// ```
    pub fn selection(&self) -> &SketchPrismSelection {
        &self.selection
    }
    /// Inspect each authored sibling extrusion output by stable slot.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _outs = def.additional_outputs(); }
    /// ```
    pub fn additional_outputs(&self) -> &[SketchPrismOutput] {
        &self.additional_outputs
    }
    /// Add independently named sibling solids to the primary selection for a New Solid extrusion.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::{SketchPrismSelection, feature::sketch_prism::{SketchPrismDefinition, SketchPrismOutput}};
    /// # fn add(def: SketchPrismDefinition, selection: SketchPrismSelection) {
    /// let _multi = def.with_additional_outputs(vec![SketchPrismOutput { slot: 1, selection }]);
    /// # }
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
    /// Inspect local X, Y, and normal scalar displacement sources.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _z = def.displacement()[2]; }
    /// ```
    pub fn displacement(&self) -> [DatumLength; 3] {
        self.displacement
    }
    /// Set how a positive authored depth is placed relative to the sketch plane.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::{SketchPrismDefinition, SketchPrismDirection};
    /// # fn update(def: SketchPrismDefinition) { let _sym = def.with_direction(SketchPrismDirection::Symmetric); }
    /// ```
    pub fn with_direction(
        mut self,
        direction: SketchPrismDirection,
    ) -> Result<Self, SketchPrismError> {
        self.direction = direction;
        validation::validate_sources(&self).map_err(|cause| self.decline(cause))?;
        Ok(self)
    }
    /// Read the span placement direction when hydrating the Edit Feature panel.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _dir = def.direction(); }
    /// ```
    pub fn direction(&self) -> SketchPrismDirection {
        self.direction
    }
    /// Inspect the authored draft taper angle, if present.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _angle = def.taper(); }
    /// ```
    pub fn taper(&self) -> Option<DatumAngle> {
        self.taper
    }

    /// Set the draft taper angle; it is for the two sides until the second side has its own.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::{sketch_prism::SketchPrismDefinition, work_geometry::DatumAngle};
    /// # fn update(def: SketchPrismDefinition, angle: DatumAngle) { let _tapered = def.with_taper(Some(angle)); }
    /// ```
    pub fn with_taper(mut self, angle: Option<DatumAngle>) -> Result<Self, SketchPrismError> {
        self.taper = angle.filter(
            |source| !matches!(source.source(), DatumLength::Constant(value) if value == 0.),
        );
        validation::validate_sources(&self).map_err(|cause| self.decline(cause))?;
        Ok(self)
    }

    /// Read the second asymmetric extrusion depth when present.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _b = def.second_depth(); }
    /// ```
    pub fn second_depth(&self) -> Option<DatumLength> {
        self.second_depth
    }
    /// Return the authored plane or directional extent bounds, if any.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _ext = def.extent(); }
    /// ```
    pub fn extent(&self) -> Option<&SketchPrismExtent> {
        self.extent.as_ref()
    }
    /// Set the opposite-side depth and switch direction to `Asymmetric`.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::{sketch_prism::SketchPrismDefinition, work_geometry::DatumLength};
    /// # fn update(def: SketchPrismDefinition) { let _asym = def.with_second_depth(DatumLength::Constant(0.5)); }
    /// ```
    pub fn with_second_depth(mut self, depth: DatumLength) -> Result<Self, SketchPrismError> {
        self.second_depth = Some(depth);
        self.with_direction(SketchPrismDirection::Asymmetric)
    }
    /// Replace the authored normal depth without changing its direction.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::{sketch_prism::SketchPrismDefinition, work_geometry::DatumLength};
    /// # fn update(def: &SketchPrismDefinition) { let _next = def.with_normal_source(DatumLength::Parameter(3)); }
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
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _flip = def.flip_side_to_cut(); }
    /// ```
    pub fn flip_side_to_cut(&self) -> bool {
        self.flip_side_to_cut
    }
    /// Set whether a Cut extrusion cuts outside the profile instead of inside (#4228).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn flip(def: SketchPrismDefinition) { let _cut = def.with_flip_side_to_cut(true); }
    /// ```
    pub fn with_flip_side_to_cut(mut self, flip: bool) -> Result<Self, SketchPrismError> {
        if flip && self.boolean_operation() != Some(PrismBoolean::Cut) {
            return Err(self.decline(SketchPrismCause::Definition(
                "extrude flip side to cut: expected operation Cut".into(),
            )));
        }
        self.flip_side_to_cut = flip;
        Ok(self)
    }
    /// Attach or clear an authored thin-feature wall specification (#4361).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn clear(def: SketchPrismDefinition) { let _ = def.with_thin_feature(None); }
    /// ```
    pub fn with_thin_feature(
        mut self,
        thin_feature: Option<ThinFeatureSpec>,
    ) -> Result<Self, SketchPrismError> {
        if let Some(spec) = thin_feature {
            spec.validate_sources()
                .map_err(|cause| self.decline(SketchPrismCause::Definition(cause)))?;
        }
        self.thin_feature = thin_feature;
        Ok(self)
    }
    /// Inspect the optional authored thin-feature wall specification (#4361).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _ = def.thin_feature(); }
    /// ```
    pub fn thin_feature(&self) -> Option<ThinFeatureSpec> {
        self.thin_feature
    }
    /// Replace directional extent scalar sources when owned parameters are allocated (#4228).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::{sketch_prism::SketchPrismDefinition, work_geometry::DatumLength};
    /// # fn bind(def: SketchPrismDefinition) { let _bound = def.with_directional_length_sources(Some(DatumLength::Parameter(1)), None); }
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
    /// Compare exact authored recipe values, including signed zero.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn eq(a: &SketchPrismDefinition, b: &SketchPrismDefinition) -> bool { a.same_recipe(b) }
    /// ```
    pub fn same_recipe(&self, other: &Self) -> bool {
        let same_extent = matches!((&self.extent, &other.extent), (None, None))
            || matches!((&self.extent, &other.extent), (Some(a), Some(b)) if a.same_recipe(b));
        self.sketch == other.sketch
            && self.selection == other.selection
            && self.additional_outputs == other.additional_outputs
            && self.direction == other.direction
            && same_extent
            && self.boolean_target == other.boolean_target
            && self.additional_boolean_targets == other.additional_boolean_targets
            && self.auto_boolean == other.auto_boolean
            && self.flip_side_to_cut == other.flip_side_to_cut
            && self.surface == other.surface
            && self.thin_feature == other.thin_feature
            && self.end_faces == other.end_faces
            && self.same_scalars(other)
    }

    fn same_scalars(&self, other: &Self) -> bool {
        let same_angle = |a: Option<DatumAngle>, b: Option<DatumAngle>| {
            matches!((a, b), (None, None))
                || matches!((a, b), (Some(x), Some(y)) if x.same_recipe(y))
        };
        let same_len = |a: Option<DatumLength>, b: Option<DatumLength>| {
            matches!((a, b), (None, None))
                || matches!((a, b), (Some(x), Some(y)) if x.same_recipe(y))
        };
        same_angle(self.taper, other.taper)
            && same_angle(self.second_taper, other.second_taper)
            && same_len(self.second_depth, other.second_depth)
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
