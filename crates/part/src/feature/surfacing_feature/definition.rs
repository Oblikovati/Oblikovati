// SPDX-License-Identifier: GPL-2.0-only
//! Versioned `.opd` recipe, validated owned definition, and resolved evaluation payload for
//! first-class `Surfacing` part features (#4251, #4258, #4261).

use super::{
    CurveEditRecipe, DetachRecipe, MeshFeatureOptions, OutputRole, SideOutput,
    SquareBoundaryOptions, SurfacingEvalOptions, SurfacingInputRefs, SurfacingOperation,
    checked_body::CheckedBody, face_identity,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Strict versioned `.opd` persistence recipe for a first-class `Surfacing` part feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurfacingFeatureRecipe {
    pub version: u32,
    pub operation: SurfacingOperation,
    #[serde(default, skip_serializing_if = "SurfacingInputRefs::is_empty")]
    pub input_refs: SurfacingInputRefs,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve_edit_recipe: Option<CurveEditRecipe>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh_options: Option<MeshFeatureOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary_options: Option<SquareBoundaryOptions>,
    /// The API kind of the tool that made the feature; two tools can make the same operation.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tool: String,
    /// The source of an edit stays in the part, and the result is a new body.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keeps_source: bool,
    /// The feature divides its source here, and makes a body from each piece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detach: Option<DetachRecipe>,
    /// The feature joins its two sources into one body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attach: Option<crate::surfacing::align_rebuild::AttachRecipe>,
    /// The feature uses the faces that its keys name. Earlier versions could use another face.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub named_faces: bool,
}

/// Validated owned definition of a first-class `Surfacing` feature in part history.
#[derive(Clone, Debug)]
pub struct SurfacingFeatureDefinition {
    pub(super) recipe: Arc<SurfacingFeatureRecipe>,
    checked: CheckedBody,
}

impl PartialEq for SurfacingFeatureDefinition {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.recipe, &other.recipe) || self.recipe == other.recipe
    }
}

/// Resolved surfacing inputs passed to the Martensite evaluator during deterministic part replay.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSurfacingFeature {
    pub operation: SurfacingOperation,
    pub mesh_options: Option<MeshFeatureOptions>,
    pub boundary_options: Option<SquareBoundaryOptions>,
    /// The additional bodies of the feature.
    pub sides: Vec<SideOutput>,
    /// What this body is, when it is an additional body of its feature.
    pub role: Option<OutputRole>,
    /// The name of the body in its keys, when its role and its operation do not give it.
    pub body_name: Option<&'static str>,
    /// The parts of the trimmed surface that the operation changes in place.
    pub trims: Option<crate::feature::non_parametric_base::BrepBodyModel>,
    /// The body that the check of the feature made, when no evaluation took it.
    pub checked: CheckedBody,
}

impl ResolvedSurfacingFeature {
    /// The input for one body that needs no options.
    pub(crate) fn of_operation(operation: SurfacingOperation) -> Self {
        Self {
            operation,
            mesh_options: None,
            boundary_options: None,
            sides: Vec::new(),
            role: None,
            body_name: None,
            trims: None,
            checked: CheckedBody::default(),
        }
    }

    /// Take the additional bodies out, each as an input for the evaluation of one body.
    pub(crate) fn take_sides(&mut self) -> Vec<(OutputRole, Self)> {
        let input = |side: SideOutput| {
            let alone = Self {
                operation: side.operation,
                mesh_options: None,
                boundary_options: None,
                sides: Vec::new(),
                role: Some(side.role),
                body_name: None,
                trims: side.trims,
                checked: CheckedBody::default(),
            };
            (side.role, alone)
        };
        std::mem::take(&mut self.sides)
            .into_iter()
            .map(input)
            .collect()
    }

    /// Bundle the persisted evaluation options on this resolved feature.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::ResolvedSurfacingFeature;
    /// fn inspect(r: &ResolvedSurfacingFeature) { let _ = r.eval_options(); }
    /// ```
    pub fn eval_options(&self) -> SurfacingEvalOptions {
        SurfacingEvalOptions {
            mesh_options: self.mesh_options,
            boundary_options: self.boundary_options.clone(),
        }
    }
}

impl SurfacingFeatureDefinition {
    /// Construct a validated surfacing feature definition (`version: 1`).
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation};
    /// fn wrap(op: SurfacingOperation) -> Result<SurfacingFeatureDefinition, String> {
    ///     SurfacingFeatureDefinition::new(op)
    /// }
    /// ```
    pub fn new(operation: SurfacingOperation) -> Result<Self, String> {
        Self::new_with_refs(operation, SurfacingInputRefs::default())
    }

    /// Construct a validated surfacing feature definition with associative document geometry refs.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::{
    ///     SurfacingFeatureDefinition, SurfacingInputRefs, SurfacingOperation,
    /// };
    /// fn wrap(op: SurfacingOperation) -> Result<SurfacingFeatureDefinition, String> {
    ///     SurfacingFeatureDefinition::new_with_refs(op, SurfacingInputRefs::default())
    /// }
    /// ```
    pub fn new_with_refs(
        operation: SurfacingOperation,
        input_refs: SurfacingInputRefs,
    ) -> Result<Self, String> {
        Self::new_with_mesh_options(operation, input_refs, None)
    }

    /// Construct a validated surfacing feature definition with explicit mesh/fit options.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::{
    ///     MeshFeatureOptions, SurfacingFeatureDefinition, SurfacingInputRefs, SurfacingOperation,
    /// };
    /// fn wrap(op: SurfacingOperation) -> Result<SurfacingFeatureDefinition, String> {
    ///     SurfacingFeatureDefinition::new_with_mesh_options(
    ///         op, SurfacingInputRefs::default(), Some(MeshFeatureOptions { solid: true, target_spans: None }),
    ///     )
    /// }
    /// ```
    pub fn new_with_mesh_options(
        operation: SurfacingOperation,
        input_refs: SurfacingInputRefs,
        mesh_options: Option<MeshFeatureOptions>,
    ) -> Result<Self, String> {
        Self::new_with_eval_options(
            operation,
            input_refs,
            SurfacingEvalOptions::from_mesh(mesh_options),
        )
    }

    /// Construct a validated surfacing feature definition with mesh and boundary options.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::{
    ///     SurfacingEvalOptions, SurfacingFeatureDefinition, SurfacingInputRefs, SurfacingOperation,
    /// };
    /// fn wrap(op: SurfacingOperation) -> Result<SurfacingFeatureDefinition, String> {
    ///     SurfacingFeatureDefinition::new_with_eval_options(
    ///         op, SurfacingInputRefs::default(), SurfacingEvalOptions::default(),
    ///     )
    /// }
    /// ```
    pub fn new_with_eval_options(
        operation: SurfacingOperation,
        input_refs: SurfacingInputRefs,
        eval_options: SurfacingEvalOptions,
    ) -> Result<Self, String> {
        let checked = CheckedBody::build(&operation, &eval_options)?;
        let recipe = Self::build_recipe(operation, input_refs, eval_options);
        let made = Self {
            recipe: Arc::new(recipe),
            checked,
        };
        let has_face = made.references().any(|it| face_identity(it).is_some());
        Ok(made.with_change(|recipe| recipe.named_faces = has_face))
    }

    /// The same definition with a change of its recipe.
    pub(super) fn with_change(mut self, change: impl FnOnce(&mut SurfacingFeatureRecipe)) -> Self {
        change(Arc::make_mut(&mut self.recipe));
        self
    }

    fn build_recipe(
        operation: SurfacingOperation,
        input_refs: SurfacingInputRefs,
        eval_options: SurfacingEvalOptions,
    ) -> SurfacingFeatureRecipe {
        SurfacingFeatureRecipe {
            version: 1,
            operation,
            input_refs,
            curve_edit_recipe: None,
            mesh_options: eval_options.mesh_options,
            boundary_options: eval_options.boundary_options.filter(|b| !b.is_empty()),
            tool: String::new(),
            keeps_source: false,
            detach: None,
            attach: None,
            named_faces: false,
        }
    }

    /// Return the persisted [`MeshFeatureOptions`] on this feature, if any.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn check(def: &SurfacingFeatureDefinition) { let _ = def.mesh_options(); }
    /// ```
    pub fn mesh_options(&self) -> Option<MeshFeatureOptions> {
        self.recipe.mesh_options
    }

    /// Return the persisted [`SquareBoundaryOptions`] on this feature, if any.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn check(def: &SurfacingFeatureDefinition) { let _ = def.boundary_options(); }
    /// ```
    pub fn boundary_options(&self) -> Option<&SquareBoundaryOptions> {
        self.recipe.boundary_options.as_ref()
    }

    /// Return all persisted evaluation options for this surfacing feature.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn check(def: &SurfacingFeatureDefinition) { let _ = def.eval_options(); }
    /// ```
    pub fn eval_options(&self) -> SurfacingEvalOptions {
        SurfacingEvalOptions {
            mesh_options: self.recipe.mesh_options,
            boundary_options: self.recipe.boundary_options.clone(),
        }
    }

    /// Record the API kind of the tool that made this feature.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn name(def: SurfacingFeatureDefinition) -> SurfacingFeatureDefinition { def.with_tool("boundaryPatch") }
    /// ```
    pub fn with_tool(self, tool: &str) -> Self {
        self.with_change(|recipe| recipe.tool = tool.to_owned())
    }

    /// Return the API kind of the tool that made this feature, or an empty text.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn check(def: &SurfacingFeatureDefinition) { let _ = def.tool(); }
    /// ```
    pub fn tool(&self) -> &str {
        &self.recipe.tool
    }

    /// Keep the source of an edit as a separate body, or let the result replace it.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn copy(def: SurfacingFeatureDefinition) -> SurfacingFeatureDefinition { def.with_kept_source(true) }
    /// ```
    pub fn with_kept_source(self, keeps_source: bool) -> Self {
        self.with_change(|recipe| recipe.keeps_source = keeps_source)
    }

    /// Attach an associative [`CurveEditRecipe`] so curve edits recompute from upstream parents.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::{CurveEditRecipe, SurfacingFeatureDefinition};
    /// fn attach(def: SurfacingFeatureDefinition) -> SurfacingFeatureDefinition {
    ///     def.with_curve_edit_recipe(CurveEditRecipe::Rebuild { degree: 3, spans: 4 })
    /// }
    /// ```
    pub fn with_curve_edit_recipe(self, edit: CurveEditRecipe) -> Self {
        self.with_change(|recipe| recipe.curve_edit_recipe = Some(edit))
    }

    /// Return the associative [`CurveEditRecipe`] persisted on this feature, if any.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn check(def: &SurfacingFeatureDefinition) { let _ = def.curve_edit_recipe(); }
    /// ```
    pub fn curve_edit_recipe(&self) -> Option<&CurveEditRecipe> {
        self.recipe.curve_edit_recipe.as_ref()
    }

    /// Validate and restore a surfacing feature from a persisted `.opd` recipe.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::{
    ///     SurfacingFeatureDefinition, SurfacingFeatureRecipe,
    /// };
    /// fn restore(r: &SurfacingFeatureRecipe) -> Result<SurfacingFeatureDefinition, String> {
    ///     SurfacingFeatureDefinition::from_recipe(r)
    /// }
    /// ```
    pub fn from_recipe(recipe: &SurfacingFeatureRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "surfacing feature recipe version {}: expected 1",
                recipe.version
            ));
        }
        let opts = SurfacingEvalOptions {
            mesh_options: recipe.mesh_options,
            boundary_options: recipe.boundary_options.clone(),
        };
        Ok(Self {
            checked: CheckedBody::build(&recipe.operation, &opts)?,
            recipe: Arc::new(recipe.clone()),
        })
    }

    /// Return the serializable `.opd` recipe.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn inspect(def: &SurfacingFeatureDefinition) { let _ = def.recipe(); }
    /// ```
    pub fn recipe(&self) -> SurfacingFeatureRecipe {
        (*self.recipe).clone()
    }

    /// Return the validated surfacing operation.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn inspect(def: &SurfacingFeatureDefinition) { let _ = def.operation(); }
    /// ```
    pub fn operation(&self) -> &SurfacingOperation {
        &self.recipe.operation
    }

    /// Keep the type of the curve keys of the definition that this one replaces.
    pub(crate) fn keep_curve_key_type_of(&mut self, before: &Self) {
        let operation = &mut Arc::make_mut(&mut self.recipe).operation;
        operation.keep_key_type_of(&before.recipe.operation);
    }

    /// Return any associative document geometry references recorded on this feature.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn inspect(def: &SurfacingFeatureDefinition) { let _ = def.input_refs(); }
    /// ```
    pub fn input_refs(&self) -> &SurfacingInputRefs {
        &self.recipe.input_refs
    }

    /// Resolve this definition for deterministic kernel evaluation. The result has only the first
    /// body: the additional bodies need the current sources.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn inspect(def: &SurfacingFeatureDefinition) { let _ = def.resolve(); }
    /// ```
    pub fn resolve(&self) -> ResolvedSurfacingFeature {
        ResolvedSurfacingFeature {
            operation: self.recipe.operation.clone(),
            mesh_options: self.recipe.mesh_options,
            boundary_options: self.recipe.boundary_options.clone(),
            sides: Vec::new(),
            role: None,
            body_name: None,
            trims: None,
            checked: self.checked.clone(),
        }
    }

    /// The body that the check of this definition made, for its first evaluation.
    pub(super) fn checked_body(&self) -> CheckedBody {
        self.checked.clone()
    }
}
