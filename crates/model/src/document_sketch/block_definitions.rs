// SPDX-License-Identifier: GPL-2.0-only
//! The document's ordered registry of sketch block definitions.
use super::{
    DocumentSketchId, DocumentSketchRecipe, DocumentSketches, Sketch2D, SketchError, SketchRecipe,
};
use crate::sketch::SketchEntityId;

/// A named definition with local geometry; example: `definition.name()`.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchBlockDefinition {
    name: String,
    description: String,
    insertion_point_visible: bool,
    geometry: Sketch2D,
    pub(super) color: Option<oblikovati_api::types::Color>,
    pub(super) line_type: Option<String>,
    pub(super) line_weight: Option<f32>,
    pub(super) line_scale: Option<f32>,
}
/// Saved definition; example: `SketchBlockDefinitionRecipe { name: "Rib".into(), ..Default::default() }`.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchBlockDefinitionRecipe {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub insertion_point_visible: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geometry: Option<SketchRecipe>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<oblikovati_api::types::Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_weight: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_scale: Option<f32>,
}
impl SketchBlockDefinition {
    /// Return the registry name; example: `assert_eq!(definition.name(), "Rib")`.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Return the optional user description; example: `definition.description()`.
    pub fn description(&self) -> &str {
        &self.description
    }
    /// Whether the block insertion point marker is visible; example: `definition.insertion_point_visible()`.
    pub fn insertion_point_visible(&self) -> bool {
        self.insertion_point_visible
    }
    /// Return definition-local geometry; example: `definition.geometry().entity_ids()`.
    pub fn geometry(&self) -> &Sketch2D {
        &self.geometry
    }
    /// Read the definition color override; example: `definition.color()`.
    pub fn color(&self) -> Option<&oblikovati_api::types::Color> {
        self.color.as_ref()
    }
    /// Read the definition line-type override; example: `definition.line_type()`.
    pub fn line_type(&self) -> Option<&str> {
        self.line_type.as_deref()
    }
    /// Read the definition line-weight override in mm; example: `definition.line_weight()`.
    pub fn line_weight(&self) -> Option<f32> {
        self.line_weight
    }
    /// Read the definition line-type scale override; example: `definition.line_scale()`.
    pub fn line_scale(&self) -> Option<f32> {
        self.line_scale
    }
}
impl DocumentSketches {
    /// Return definitions in creation order; example: `sketches.block_definitions()`.
    pub fn block_definitions(&self) -> &[SketchBlockDefinition] {
        &self.block_definitions
    }
    /// Add an empty definition; example: `sketches.define_empty_block("Rib")?`.
    pub fn define_empty_block(&mut self, name: &str) -> Result<usize, SketchError> {
        self.define_empty_block_inner(name, false)
    }
    fn define_empty_block_inner(
        &mut self,
        name: &str,
        allow_empty_name: bool,
    ) -> Result<usize, SketchError> {
        validate_name(name, allow_empty_name)?;
        if self.block_definitions.iter().any(|item| item.name == name) {
            return Err(SketchError::Definition(format!(
                "block definition {name:?}: expected a unique name"
            )));
        }
        let index = self.block_definitions.len();
        self.block_definitions.push(SketchBlockDefinition {
            name: name.into(),
            description: String::new(),
            insertion_point_visible: false,
            geometry: Sketch2D::default(),
            color: None,
            line_type: None,
            line_weight: None,
            line_scale: None,
        });
        Ok(index)
    }
    /// Mutably borrow one block definition's geometry for in-place block editing.
    pub fn block_definition_geometry_mut(
        &mut self,
        name: &str,
    ) -> Result<&mut Sketch2D, SketchError> {
        self.block_definitions
            .iter_mut()
            .find(|item| item.name == name)
            .map(|item| &mut item.geometry)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "block definition {name:?}: expected an existing name"
                ))
            })
    }
    /// Capture a selection in definition-local identities without changing the source sketch.
    /// Example: `sketches.capture_block_definition("Rib", sketch, &[line])?;`.
    pub fn capture_block_definition(
        &mut self,
        name: &str,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
    ) -> Result<usize, SketchError> {
        let geometry = self.get(sketch)?.geometry().capture_selection(entities)?;
        self.define_block_geometry(name, geometry)
    }
    pub(crate) fn define_block_geometry(
        &mut self,
        name: &str,
        geometry: Sketch2D,
    ) -> Result<usize, SketchError> {
        self.define_block_geometry_with_metadata(name, String::new(), false, geometry, false)
    }
    pub(crate) fn define_block_geometry_with_metadata(
        &mut self,
        name: &str,
        description: String,
        insertion_point_visible: bool,
        geometry: Sketch2D,
        allow_empty_name: bool,
    ) -> Result<usize, SketchError> {
        let index = self.define_empty_block_inner(name, allow_empty_name)?;
        self.block_definitions[index].description = description;
        self.block_definitions[index].insertion_point_visible = insertion_point_visible;
        self.block_definitions[index].geometry = geometry;
        Ok(index)
    }
    /// Replace the local geometry of an existing block definition; example: `sketches.replace_block_definition_geometry("Rib", geometry)?`.
    pub fn replace_block_definition_geometry(
        &mut self,
        name: &str,
        geometry: Sketch2D,
    ) -> Result<(), SketchError> {
        if !geometry.constraints().is_empty() {
            return Err(SketchError::Definition(format!(
                "block definition {name:?} constraints: expected geometry without sketch constraints"
            )));
        }
        let definition = self
            .block_definitions
            .iter_mut()
            .find(|item| item.name == name)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "block definition {name:?}: expected an existing name"
                ))
            })?;
        definition.geometry = geometry;
        Ok(())
    }
    /// Delete an unplaced definition; example: `sketches.delete_block_definition("Rib")?`.
    pub fn delete_block_definition(&mut self, name: &str) -> Result<(), SketchError> {
        let index = self
            .block_definitions
            .iter()
            .position(|item| item.name == name)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "block definition {name:?}: expected an existing name"
                ))
            })?;
        let consumers: Vec<_> = self
            .sketches
            .iter()
            .filter(|sketch| {
                sketch
                    .block_instances()
                    .iter()
                    .any(|instance| instance.definition() == name)
            })
            .map(|sketch| sketch.name())
            .collect();
        if !consumers.is_empty() {
            return Err(SketchError::Definition(format!(
                "block definition {name:?} is used by sketches {consumers:?}: expected no placed instances before deletion"
            )));
        }
        self.block_definitions.remove(index);
        Ok(())
    }
    pub(super) fn block_definition_recipes(&self) -> Vec<SketchBlockDefinitionRecipe> {
        self.block_definitions
            .iter()
            .map(|item| SketchBlockDefinitionRecipe {
                name: item.name.clone(),
                description: item.description.clone(),
                insertion_point_visible: item.insertion_point_visible,
                geometry: (!item.geometry.owned_entity_ids().is_empty())
                    .then(|| item.geometry.recipe()),
                color: item.color.clone(),
                line_type: item.line_type.clone(),
                line_weight: item.line_weight,
                line_scale: item.line_scale,
            })
            .collect()
    }
    pub(super) fn restore_block_definitions(
        &mut self,
        recipe: &DocumentSketchRecipe,
    ) -> Result<(), SketchError> {
        if recipe.version < 8 && !recipe.block_definitions.is_empty() {
            return Err(SketchError::Definition(format!(
                "block definitions in recipe version {}: expected version 8 or later",
                recipe.version
            )));
        }
        for item in &recipe.block_definitions {
            if recipe.version < 20
                && (item.line_type.is_some()
                    || item.line_weight.is_some()
                    || item.line_scale.is_some())
            {
                return Err(SketchError::Definition(format!(
                    "block definition {:?} line properties in recipe version {}: expected version 20 or later",
                    item.name, recipe.version
                )));
            }
            if recipe.version < 16 && item.color.is_some() {
                return Err(SketchError::Definition(format!(
                    "block definition {:?} color in recipe version {}: expected version 16 or later",
                    item.name, recipe.version
                )));
            }
            if recipe.version < 9 && item.geometry.is_some() {
                return Err(SketchError::Definition(format!(
                    "block definition {:?} geometry in recipe version {}: expected version 9 or later",
                    item.name, recipe.version
                )));
            }
            let geometry = item
                .geometry
                .as_ref()
                .map(Sketch2D::from_recipe)
                .transpose()?
                .unwrap_or_default();
            if !geometry.constraints().is_empty() {
                return Err(SketchError::Definition(format!(
                    "block definition {:?} constraints: expected geometry without sketch constraints",
                    item.name
                )));
            }
            let index = self.define_empty_block_inner(&item.name, true)?;
            self.block_definitions[index].description = item.description.clone();
            self.block_definitions[index].insertion_point_visible = item.insertion_point_visible;
            self.block_definitions[index].geometry = geometry;
            self.set_block_definition_style(
                &item.name,
                item.color.clone(),
                item.line_type.clone(),
                item.line_weight,
                item.line_scale,
            )?;
        }
        Ok(())
    }
    pub(super) fn same_block_recipes(&self, other: &Self) -> bool {
        self.block_definitions.len() == other.block_definitions.len()
            && self
                .block_definitions
                .iter()
                .zip(&other.block_definitions)
                .all(|(a, b)| {
                    a.name == b.name
                        && a.description == b.description
                        && a.insertion_point_visible == b.insertion_point_visible
                        && a.color == b.color
                        && a.line_type == b.line_type
                        && a.line_weight.map(f32::to_bits) == b.line_weight.map(f32::to_bits)
                        && a.line_scale.map(f32::to_bits) == b.line_scale.map(f32::to_bits)
                        && a.geometry.same_recipe(&b.geometry)
                })
    }
}
fn validate_name(name: &str, allow_empty: bool) -> Result<(), SketchError> {
    let invalid_empty = if allow_empty {
        !name.is_empty() && name.trim().is_empty()
    } else {
        name.trim().is_empty()
    };
    if invalid_empty || name.contains('\0') {
        return Err(SketchError::Definition(format!(
            "block definition name {name:?}: expected nonempty text without NUL"
        )));
    }
    Ok(())
}
