// SPDX-License-Identifier: GPL-2.0-only
//! A sketch's placed references to document-owned block definitions.
use super::{DocumentSketchId, DocumentSketches, PlacedSketch, PlacedSketchRecipe, SketchError};
use crate::sketch::SketchEntityId;

/// A definition placed in sketch coordinates; example: `SketchBlockInstance::new(id, "Rib", [0., 0.], 0., 1.)?`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchBlockInstance {
    id: SketchEntityId,
    definition: String,
    position: [f64; 2],
    rotation: f64,
    scale: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ordinal: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) color: Option<oblikovati_api::types::Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) line_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) line_weight: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) line_scale: Option<f32>,
}
impl SketchBlockInstance {
    /// Validate one placement; example: `SketchBlockInstance::new(id, "Rib", [1., 2.], 0., 1.)?`.
    pub fn new(
        id: SketchEntityId,
        definition: &str,
        position: [f64; 2],
        rotation: f64,
        scale: f64,
    ) -> Result<Self, SketchError> {
        let instance = Self::raw(id, definition, position, rotation, scale);
        instance.validate()?;
        Ok(instance)
    }
    fn raw(
        id: SketchEntityId,
        definition: &str,
        position: [f64; 2],
        rotation: f64,
        scale: f64,
    ) -> Self {
        Self {
            id,
            definition: definition.into(),
            position,
            rotation,
            scale,
            ordinal: None,
            color: None,
            line_type: None,
            line_weight: None,
            line_scale: None,
        }
    }
    fn validate(&self) -> Result<(), SketchError> {
        super::block_color::validate_block_color(self.color.as_ref())?;
        super::block_color::validate_block_line_props(self.line_weight, self.line_scale)?;
        if self.id.0 == 0
            || self.definition.contains('\0')
            || (!self.definition.is_empty() && self.definition.trim().is_empty())
            || self.position.iter().any(|value| !value.is_finite())
            || !self.rotation.is_finite()
            || !self.scale.is_finite()
            || self.scale == 0.
            || self.ordinal == Some(0)
        {
            return Err(SketchError::Definition(format!(
                "block instance {self:?}: expected a nonzero identity, a definition name, finite position and rotation, a finite nonzero scale, and a positive assigned ordinal"
            )));
        }
        Ok(())
    }
    /// Return the document-wide entity identity; example: `instance.id()`.
    pub fn id(&self) -> SketchEntityId {
        self.id
    }
    /// Return the definition name; example: `instance.definition()`.
    pub fn definition(&self) -> &str {
        &self.definition
    }
    /// Return the placement origin; example: `instance.position()`.
    pub fn position(&self) -> [f64; 2] {
        self.position
    }
    /// Return the counterclockwise rotation in radians; example: `instance.rotation()`.
    pub fn rotation(&self) -> f64 {
        self.rotation
    }
    /// Return the uniform scale; example: `instance.scale()`.
    pub fn scale(&self) -> f64 {
        self.scale
    }
    /// Return the assigned instance number; example: `instance.ordinal()` after insertion.
    pub fn ordinal(&self) -> Option<u64> {
        self.ordinal
    }
    /// Read the instance color override; example: `instance.color()`.
    pub fn color(&self) -> Option<&oblikovati_api::types::Color> {
        self.color.as_ref()
    }
    /// Read the instance line-type override; example: `instance.line_type()`.
    pub fn line_type(&self) -> Option<&str> {
        self.line_type.as_deref()
    }
    /// Read the instance line-weight override in mm; example: `instance.line_weight()`.
    pub fn line_weight(&self) -> Option<f32> {
        self.line_weight
    }
    /// Read the instance line-type scale override; example: `instance.line_scale()`.
    pub fn line_scale(&self) -> Option<f32> {
        self.line_scale
    }
    /// Map a definition point into its sketch; example: `instance.to_sketch([0., 0.])?`.
    pub fn to_sketch(&self, [x, y]: [f64; 2]) -> Result<[f64; 2], SketchError> {
        let (sin, cos) = self.rotation.sin_cos();
        let point = [
            self.position[0] + self.scale * (cos * x - sin * y),
            self.position[1] + self.scale * (sin * x + cos * y),
        ];
        self.check_mapped_point([x, y], point)
    }
    /// Map a sketch point into the definition; example: `instance.to_definition([1., 2.])?`.
    pub fn to_definition(&self, point: [f64; 2]) -> Result<[f64; 2], SketchError> {
        let (sin, cos) = self.rotation.sin_cos();
        let x = (point[0] - self.position[0]) / self.scale;
        let y = (point[1] - self.position[1]) / self.scale;
        self.check_mapped_point(point, [cos * x + sin * y, -sin * x + cos * y])
    }
    fn check_mapped_point(
        &self,
        source: [f64; 2],
        mapped: [f64; 2],
    ) -> Result<[f64; 2], SketchError> {
        if source.iter().chain(&mapped).any(|value| !value.is_finite()) {
            return Err(SketchError::Definition(format!(
                "block instance {:?} point {source:?}: expected finite coordinates in both spaces",
                self.id
            )));
        }
        Ok(mapped)
    }
}
impl PlacedSketch {
    /// Return placed instances in creation order; example: `sketch.block_instances()`.
    pub fn block_instances(&self) -> &[SketchBlockInstance] {
        &self.block_instances
    }
}
impl DocumentSketches {
    /// Remove the selected placed block instances from a sketch and return their removed IDs.
    pub fn remove_block_instances(
        &mut self,
        sketch: DocumentSketchId,
        selected: &[SketchEntityId],
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        let index = self.index(sketch)?;
        let instances = &mut self.sketches[index].block_instances;
        require_current_instances(sketch, instances, selected)?;
        let removed = instances
            .iter()
            .filter(|i| selected.contains(&i.id()))
            .map(SketchBlockInstance::id)
            .collect();
        instances.retain(|i| !selected.contains(&i.id()));
        Ok(removed)
    }
    /// Count references across the document; example: `sketches.block_instance_count("Rib")`.
    pub fn block_instance_count(&self, definition: &str) -> usize {
        self.sketches
            .iter()
            .flat_map(|sketch| &sketch.block_instances)
            .filter(|instance| instance.definition() == definition)
            .count()
    }

    /// Insert a reserved instance after checking its owner and definition.
    /// Example: `sketches.insert_block_instance(sketch, instance)?;`.
    pub fn insert_block_instance(
        &mut self,
        sketch: DocumentSketchId,
        mut instance: SketchBlockInstance,
    ) -> Result<(), SketchError> {
        instance.validate()?;
        let index = self.index(sketch)?;
        self.validate_block_instance_target(&instance)?;
        instance.ordinal = Some(self.assign_block_ordinal(&instance)?);
        self.sketches[index].block_instances.push(instance);
        Ok(())
    }

    fn validate_block_instance_target(
        &self,
        instance: &SketchBlockInstance,
    ) -> Result<(), SketchError> {
        if !self.has_block_definition(instance.definition()) {
            return Err(SketchError::Definition(format!(
                "block instance {:?} definition {:?}: expected an existing definition",
                instance.id(),
                instance.definition()
            )));
        }
        if self.entity_ids().contains(&instance.id().0) {
            return Err(SketchError::Definition(format!(
                "block instance ID {:?}: expected a unique document entity identity",
                instance.id()
            )));
        }
        Ok(())
    }

    fn has_block_definition(&self, name: &str) -> bool {
        self.block_definitions
            .iter()
            .any(|item| item.name() == name)
    }

    fn assign_block_ordinal(&self, instance: &SketchBlockInstance) -> Result<u64, SketchError> {
        let used = self.used_block_ordinals(instance.definition());
        if let Some(ordinal) = instance.ordinal {
            return check_unique_ordinal(instance.definition(), ordinal, &used);
        }
        used.last()
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "block {:?} ordinal: expected an available instance number",
                    instance.definition()
                ))
            })
    }

    fn used_block_ordinals(&self, definition: &str) -> std::collections::BTreeSet<u64> {
        self.sketches
            .iter()
            .flat_map(|sketch| &sketch.block_instances)
            .filter(|item| item.definition() == definition)
            .filter_map(SketchBlockInstance::ordinal)
            .collect()
    }

    pub(super) fn restore_block_instances(
        &mut self,
        recipe: &PlacedSketchRecipe,
        version: u32,
    ) -> Result<(), SketchError> {
        if version < 10 && !recipe.block_instances.is_empty() {
            return Err(SketchError::Definition(format!(
                "sketch {:?} block instances in recipe version {version}: expected version 10 or later",
                recipe.id
            )));
        }
        for instance in &recipe.block_instances {
            validate_block_instance_version(instance, version)?;
            self.insert_block_instance(recipe.id, instance.clone())?;
        }
        Ok(())
    }
}

fn require_current_instances(
    sketch: DocumentSketchId,
    instances: &[SketchBlockInstance],
    selected: &[SketchEntityId],
) -> Result<(), SketchError> {
    for id in selected {
        if !instances.iter().any(|instance| instance.id() == *id) {
            return Err(SketchError::Definition(format!(
                "block instance {id:?} in sketch {sketch:?}: expected a current placed instance"
            )));
        }
    }
    Ok(())
}

fn check_unique_ordinal(
    definition: &str,
    ordinal: u64,
    used: &std::collections::BTreeSet<u64>,
) -> Result<u64, SketchError> {
    if used.contains(&ordinal) {
        return Err(SketchError::Definition(format!(
            "block {definition:?} ordinal {ordinal}: expected a unique instance number"
        )));
    }
    Ok(ordinal)
}

fn validate_block_instance_version(
    instance: &SketchBlockInstance,
    version: u32,
) -> Result<(), SketchError> {
    check_instance_style_versions(instance, version)?;
    if (version >= 11) != instance.ordinal.is_some() {
        return Err(SketchError::Definition(format!(
            "block instance {:?} ordinal {:?} in recipe version {version}: expected an ordinal only in version 11 or later",
            instance.id(),
            instance.ordinal
        )));
    }
    Ok(())
}

fn check_instance_style_versions(
    instance: &SketchBlockInstance,
    version: u32,
) -> Result<(), SketchError> {
    if version < 20 && has_instance_line_props(instance) {
        let msg = format!(
            "block instance {:?} line properties in recipe version {version}: expected version 20 or later",
            instance.id()
        );
        return Err(SketchError::Definition(msg));
    }
    if version < 16 && instance.color.is_some() {
        let msg = format!(
            "block instance {:?} color in recipe version {version}: expected version 16 or later",
            instance.id()
        );
        return Err(SketchError::Definition(msg));
    }
    Ok(())
}

fn has_instance_line_props(instance: &SketchBlockInstance) -> bool {
    instance.line_type.is_some() || instance.line_weight.is_some() || instance.line_scale.is_some()
}

pub(super) fn same_instances(
    first: &[SketchBlockInstance],
    second: &[SketchBlockInstance],
) -> bool {
    first.len() == second.len() && first.iter().zip(second).all(|(a, b)| same_instance(a, b))
}

fn same_instance(a: &SketchBlockInstance, b: &SketchBlockInstance) -> bool {
    a.id == b.id
        && a.definition == b.definition
        && a.ordinal == b.ordinal
        && a.color == b.color
        && a.line_type == b.line_type
        && a.line_weight.map(f32::to_bits) == b.line_weight.map(f32::to_bits)
        && a.line_scale.map(f32::to_bits) == b.line_scale.map(f32::to_bits)
        && a.position
            .iter()
            .zip(b.position)
            .all(|(x, y)| x.to_bits() == y.to_bits())
        && a.rotation.to_bits() == b.rotation.to_bits()
        && a.scale.to_bits() == b.scale.to_bits()
}
