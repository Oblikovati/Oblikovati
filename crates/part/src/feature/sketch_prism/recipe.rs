// SPDX-License-Identifier: GPL-2.0-only
use super::*;
/// Versioned authored prism inputs; no derived state or body cache is serialized.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchPrismRecipe {
    pub version: u32,
    pub sketch: DocumentSketchId,
    pub selection: SketchPrismSelection,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional_outputs: Vec<SketchPrismOutput>,
    pub displacement: [DatumLength; 3],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reversed_normal: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub centered_normal: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_depth: Option<DatumLength>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taper: Option<DatumAngle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_taper: Option<DatumAngle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extent: Option<SketchPrismExtent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut_target: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_target: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intersection_target: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional_target_bodies: Vec<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_boolean_operation: Option<PrismBoolean>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flip_side_to_cut: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub surface: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thin_feature: Option<ThinFeatureSpec>,
    #[serde(default, skip_serializing_if = "EndFaceUse::is_default")]
    pub end_faces: EndFaceUse,
}
impl SketchPrismDefinition {
    fn recipe_version(&self, has_intersect: bool, has_multibody: bool) -> u32 {
        prism_recipe_version(&VersionedInputs {
            extent: self.extent.as_ref(),
            tapered: self.taper.is_some(),
            two_tapers: self.second_taper.is_some(),
            intersects: has_intersect,
            additional_outputs: !self.additional_outputs.is_empty(),
            boolean: self.boolean_operation().is_some(),
            flip_side_to_cut: self.flip_side_to_cut,
            multibody: has_multibody,
            surface: self.surface,
            thin: self.thin_feature.is_some(),
            end_faces: !self.end_faces.is_default(),
        })
    }

    /// Capture only authored inputs; example: `serde_json::to_string(&definition.recipe())?`.
    pub fn recipe(&self) -> SketchPrismRecipe {
        let mut r = self.base_recipe();
        let target_key = |op| {
            self.boolean_target()
                .filter(|t| t.operation() == op)
                .map(|t| t.key().to_vec())
        };
        r.cut_target = target_key(PrismBoolean::Cut);
        r.join_target = target_key(PrismBoolean::Join);
        r.intersection_target = target_key(PrismBoolean::Intersect);
        r.additional_target_bodies = self
            .additional_boolean_targets
            .iter()
            .map(|t| t.key().to_vec())
            .collect();
        let has_multibody = !r.additional_target_bodies.is_empty() || self.auto_boolean.is_some();
        r.version = self.recipe_version(r.intersection_target.is_some(), has_multibody);
        r
    }

    fn base_recipe(&self) -> SketchPrismRecipe {
        let mut recipe = SketchPrismRecipe {
            sketch: self.sketch,
            selection: self.selection.clone(),
            additional_outputs: self.additional_outputs.clone(),
            displacement: self.displacement,
            reversed_normal: self.direction == SketchPrismDirection::Negative,
            centered_normal: self.direction == SketchPrismDirection::Symmetric,
            ..SketchPrismRecipe::default()
        };
        self.apply_optional_recipe_fields(&mut recipe);
        recipe
    }

    fn apply_optional_recipe_fields(&self, recipe: &mut SketchPrismRecipe) {
        recipe.second_depth = self.second_depth;
        recipe.taper = self.taper;
        recipe.second_taper = self.second_taper;
        recipe.extent = self.extent.clone();
        recipe.auto_boolean_operation = self.auto_boolean;
        recipe.flip_side_to_cut = self.flip_side_to_cut;
        recipe.surface = self.surface;
        recipe.thin_feature = self.thin_feature;
        recipe.end_faces = self.end_faces;
    }

    fn has_saved_boolean(recipe: &SketchPrismRecipe) -> bool {
        recipe.cut_target.is_some()
            || recipe.join_target.is_some()
            || recipe.intersection_target.is_some()
            || recipe.auto_boolean_operation.is_some()
    }

    fn expected_recipe_version(recipe: &SketchPrismRecipe) -> u32 {
        let has_multibody =
            !recipe.additional_target_bodies.is_empty() || recipe.auto_boolean_operation.is_some();
        prism_recipe_version(&VersionedInputs {
            extent: recipe.extent.as_ref(),
            tapered: recipe.taper.is_some(),
            two_tapers: recipe.second_taper.is_some(),
            intersects: recipe.intersection_target.is_some(),
            additional_outputs: !recipe.additional_outputs.is_empty(),
            boolean: Self::has_saved_boolean(recipe),
            flip_side_to_cut: recipe.flip_side_to_cut,
            multibody: has_multibody,
            surface: recipe.surface,
            thin: recipe.thin_feature.is_some(),
            end_faces: !recipe.end_faces.is_default(),
        })
    }

    fn base_from_recipe(recipe: &SketchPrismRecipe) -> Result<Self, SketchPrismError> {
        match &recipe.extent {
            Some(SketchPrismExtent::DistanceFromPlane { from }) => {
                Self::from_distance_recipe(recipe)?.with_start_plane(from.clone())
            }
            Some(SketchPrismExtent::Directional { first, second }) => {
                Self::from_directional_recipe(recipe, first, second.as_ref())
            }
            Some(extent) => Self::from_plane_recipe(recipe, extent),
            None => Self::from_distance_recipe(recipe),
        }
    }

    /// Validate the saved version and sources before adoption; example: `SketchPrismDefinition::from_recipe(&recipe)?`.
    pub fn from_recipe(recipe: &SketchPrismRecipe) -> Result<Self, SketchPrismError> {
        let expected = Self::expected_recipe_version(recipe);
        if recipe.version != expected {
            let msg = format!(
                "prism recipe version {}: expected version {expected} for the saved prism inputs",
                recipe.version
            );
            return Err(SketchPrismError {
                sketch: recipe.sketch,
                cause: Box::new(SketchPrismCause::Definition(msg)),
            });
        }
        Self::base_from_recipe(recipe)?
            .with_taper(recipe.taper)?
            .with_second_taper(recipe.second_taper)?
            .with_additional_outputs(recipe.additional_outputs.clone())?
            .with_saved_target(recipe)?
            .with_saved_output(recipe)
    }

    fn with_saved_output(self, recipe: &SketchPrismRecipe) -> Result<Self, SketchPrismError> {
        self.with_flip_side_to_cut(recipe.flip_side_to_cut)?
            .with_thin_feature(recipe.thin_feature)?
            .with_surface_output(recipe.surface)?
            .with_end_faces(recipe.end_faces)
    }
    fn with_saved_target(self, recipe: &SketchPrismRecipe) -> Result<Self, SketchPrismError> {
        let explicit = extract_explicit_recipe_target(recipe)
            .map_err(|msg| self.decline(SketchPrismCause::Definition(msg)))?;
        if let Some(op) = recipe.auto_boolean_operation {
            return self.apply_saved_auto_boolean(op, explicit.is_some(), recipe);
        }
        if let Some((op, primary)) = explicit {
            return self.apply_saved_explicit_targets(
                op,
                primary,
                &recipe.additional_target_bodies,
            );
        }
        self.validate_no_saved_target(recipe)?;
        Ok(self)
    }
    fn validate_no_saved_target(&self, recipe: &SketchPrismRecipe) -> Result<(), SketchPrismError> {
        if !recipe.additional_target_bodies.is_empty() {
            return Err(self.decline(SketchPrismCause::Definition(format!(
                "extrude recipe additional_target_bodies ({}): expected a primary target body",
                recipe.additional_target_bodies.len()
            ))));
        }
        if matches!(self.extent(), Some(SketchPrismExtent::ThroughAll { .. })) {
            return Err(self.decline(SketchPrismCause::Definition(
                "through-all extent: expected a saved target body or auto boolean".into(),
            )));
        }
        Ok(())
    }
    fn apply_saved_auto_boolean(
        self,
        op: PrismBoolean,
        has_explicit: bool,
        recipe: &SketchPrismRecipe,
    ) -> Result<Self, SketchPrismError> {
        if has_explicit || !recipe.additional_target_bodies.is_empty() {
            return Err(self.decline(SketchPrismCause::Definition(format!(
                "extrude recipe auto_boolean_operation {op}: expected no explicit target bodies"
            ))));
        }
        self.with_auto_boolean(op)
    }
    fn apply_saved_explicit_targets(
        self,
        op: PrismBoolean,
        primary: Vec<u8>,
        additional: &[Vec<u8>],
    ) -> Result<Self, SketchPrismError> {
        if additional.is_empty() {
            return self.with_boolean_target(op, primary);
        }
        let mut keys = Vec::with_capacity(1 + additional.len());
        keys.push(primary);
        keys.extend(additional.iter().cloned());
        self.with_boolean_targets(op, keys)
    }
    fn from_distance_recipe(recipe: &SketchPrismRecipe) -> Result<Self, SketchPrismError> {
        let definition = Self::new(recipe.sketch, recipe.selection.clone(), recipe.displacement)?;
        match (
            recipe.reversed_normal,
            recipe.centered_normal,
            recipe.second_depth,
        ) {
            (false, false, None) => Ok(definition),
            (true, false, None) => definition.with_direction(SketchPrismDirection::Negative),
            (false, true, None) => definition.with_direction(SketchPrismDirection::Symmetric),
            (false, false, Some(depth)) => definition.with_second_depth(depth),
            _ => Err(SketchPrismError {
                sketch: recipe.sketch,
                cause: Box::new(SketchPrismCause::Definition(
                    "prism recipe: expected only one normal direction".into(),
                )),
            }),
        }
    }
    fn from_directional_recipe(
        recipe: &SketchPrismRecipe,
        first: &ExtrudeEndCondition,
        second: Option<&ExtrudeEndCondition>,
    ) -> Result<Self, SketchPrismError> {
        if recipe.centered_normal || recipe.second_depth.is_some() {
            return Err(directional_recipe_error(recipe.sketch));
        }
        let dir = directional_recipe_dir(recipe.reversed_normal);
        Self::directional(
            recipe.sketch,
            recipe.selection.clone(),
            dir,
            first.clone(),
            second.cloned(),
        )
    }
    fn from_plane_recipe(
        recipe: &SketchPrismRecipe,
        extent: &SketchPrismExtent,
    ) -> Result<Self, SketchPrismError> {
        let mut definition =
            Self::between_planes(recipe.sketch, recipe.selection.clone(), extent.clone())?;
        definition.displacement = recipe.displacement;
        if recipe.reversed_normal || recipe.centered_normal || recipe.second_depth.is_some() {
            return Err(definition.decline(SketchPrismCause::Definition(
                "prism plane extent: expected plane bounds alone".into(),
            )));
        }
        validation::validate_plane_extent(&definition)
            .map_err(|cause| definition.decline(cause))?;
        Ok(definition)
    }
}

fn extract_explicit_recipe_target(
    recipe: &SketchPrismRecipe,
) -> Result<Option<(PrismBoolean, Vec<u8>)>, String> {
    match (
        &recipe.cut_target,
        &recipe.join_target,
        &recipe.intersection_target,
    ) {
        (Some(key), None, None) => Ok(Some((PrismBoolean::Cut, key.clone()))),
        (None, Some(key), None) => Ok(Some((PrismBoolean::Join, key.clone()))),
        (None, None, Some(key)) => Ok(Some((PrismBoolean::Intersect, key.clone()))),
        (None, None, None) => Ok(None),
        _ => Err(format!(
            "extrude recipe targets [{}]: expected only one Boolean target",
            populated_target_fields(recipe).join(", ")
        )),
    }
}

fn populated_target_fields(recipe: &SketchPrismRecipe) -> Vec<&'static str> {
    [
        (recipe.cut_target.is_some(), "cut_target"),
        (recipe.join_target.is_some(), "join_target"),
        (recipe.intersection_target.is_some(), "intersection_target"),
    ]
    .into_iter()
    .filter_map(|(set, name)| set.then_some(name))
    .collect()
}

/// The inputs that an older version of the recipe could not save.
struct VersionedInputs<'a> {
    extent: Option<&'a SketchPrismExtent>,
    tapered: bool,
    two_tapers: bool,
    intersects: bool,
    additional_outputs: bool,
    boolean: bool,
    flip_side_to_cut: bool,
    multibody: bool,
    surface: bool,
    thin: bool,
    end_faces: bool,
}

/// The first version of the recipe that can save these inputs.
fn prism_recipe_version(inputs: &VersionedInputs<'_>) -> u32 {
    [
        (inputs.end_faces, 11),
        (inputs.surface, 10),
        (inputs.two_tapers, 9),
        (inputs.thin, 8),
        (inputs.multibody, 7),
        (inputs.has_ends_or_output_scope(), 6),
        (inputs.additional_outputs, 5),
        (inputs.starts_at_plane(), 4),
        (inputs.intersects, 3),
        (inputs.tapered, 2),
    ]
    .into_iter()
    .find_map(|(flag, version)| flag.then_some(version))
    .unwrap_or(1)
}

impl VersionedInputs<'_> {
    fn has_ends_or_output_scope(&self) -> bool {
        self.flip_side_to_cut
            || matches!(self.extent, Some(SketchPrismExtent::Directional { .. }))
            || (self.additional_outputs && self.boolean)
    }

    fn starts_at_plane(&self) -> bool {
        matches!(
            self.extent,
            Some(SketchPrismExtent::DistanceFromPlane { .. })
        )
    }
}

fn directional_recipe_error(sketch: DocumentSketchId) -> SketchPrismError {
    SketchPrismError {
        sketch,
        cause: Box::new(SketchPrismCause::Definition(
            "directional prism recipe: expected directional end conditions alone".into(),
        )),
    }
}

fn directional_recipe_dir(reversed: bool) -> SketchPrismDirection {
    if reversed {
        SketchPrismDirection::Negative
    } else {
        SketchPrismDirection::Positive
    }
}
