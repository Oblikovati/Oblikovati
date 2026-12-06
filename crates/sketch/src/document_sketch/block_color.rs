// SPDX-License-Identifier: GPL-2.0-only
//! Independent block definition and placement presentation overrides.
use super::{DocumentSketchId, DocumentSketches, SketchError, SketchLineStyle};
use crate::sketch::{Sketch2D, SketchEntityId};
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE};

pub(super) fn validate_block_color(color: Option<&Color>) -> Result<(), SketchError> {
    if let Some(color) = color
        && (color.source != OVERRIDE_COLOR_SOURCE
            || !color.opacity.is_finite()
            || !(0.0..=1.0).contains(&color.opacity))
    {
        return Err(SketchError::Definition(format!(
            "block color {color:?}: expected an override color with finite opacity in [0, 1]"
        )));
    }
    Ok(())
}

pub(super) fn validate_block_line_props(
    line_weight: Option<f32>,
    line_scale: Option<f32>,
) -> Result<(), SketchError> {
    if let Some(weight) = line_weight
        && (!weight.is_finite() || weight < 0.0)
    {
        return Err(SketchError::Definition(format!(
            "block line weight {weight}: expected a finite non-negative millimeter value"
        )));
    }
    if let Some(scale) = line_scale
        && (!scale.is_finite() || scale < 0.0)
    {
        return Err(SketchError::Definition(format!(
            "block line scale {scale}: expected a finite non-negative scale"
        )));
    }
    Ok(())
}

fn normalize_line_type(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
        return None;
    }
    let known = [
        "Continuous",
        "Dashed",
        "Dotted",
        "Dash Dot",
        "Long Dash Dot",
        "Double Dash Dot",
    ];
    for candidate in known {
        if candidate.eq_ignore_ascii_case(trimmed) {
            return Some(candidate.to_owned());
        }
    }
    Some(trimmed.to_owned())
}

fn uniform_definition_entity_format(geometry: &Sketch2D) -> (Option<String>, Option<f32>) {
    let points: std::collections::BTreeSet<_> =
        geometry.points().iter().map(|point| point.id).collect();
    let curves: Vec<_> = geometry
        .owned_entity_ids()
        .into_iter()
        .filter(|id| !points.contains(id))
        .collect();
    let Some(&first_id) = curves.first() else {
        return (None, None);
    };
    let read = |id| {
        geometry
            .entity_format(id)
            .ok()
            .flatten()
            .cloned()
            .unwrap_or_default()
    };
    let first = read(first_id);
    let mut line_type = normalize_line_type(&first.line_type.0);
    let mut line_weight = (first.line_weight > 0.0).then_some(first.line_weight as f32);
    for &id in &curves[1..] {
        let other = read(id);
        if normalize_line_type(&other.line_type.0) != line_type {
            line_type = None;
        }
        let other_weight = (other.line_weight > 0.0).then_some(other.line_weight as f32);
        let same_weight = match (line_weight, other_weight) {
            (Some(a), Some(b)) => (a - b).abs() < 1e-4,
            (None, None) => true,
            _ => false,
        };
        if !same_weight {
            line_weight = None;
        }
    }
    (line_type, line_weight)
}

impl DocumentSketches {
    /// Set or clear the definition color; example: `sketches.set_block_definition_color("Rib", None)?`.
    pub fn set_block_definition_color(
        &mut self,
        name: &str,
        color: Option<Color>,
    ) -> Result<(), SketchError> {
        validate_block_color(color.as_ref())?;
        let definition = self
            .block_definitions
            .iter_mut()
            .find(|definition| definition.name() == name)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "block definition {name:?}: expected an existing name"
                ))
            })?;
        definition.color = color;
        Ok(())
    }
    /// Set definition color, line type, weight, and scale together.
    pub fn set_block_definition_style(
        &mut self,
        name: &str,
        color: Option<Color>,
        line_type: Option<String>,
        line_weight: Option<f32>,
        line_scale: Option<f32>,
    ) -> Result<(), SketchError> {
        validate_block_color(color.as_ref())?;
        validate_block_line_props(line_weight, line_scale)?;
        let definition = self
            .block_definitions
            .iter_mut()
            .find(|definition| definition.name() == name)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "block definition {name:?}: expected an existing name"
                ))
            })?;
        definition.color = color;
        definition.line_type = line_type.and_then(|value| normalize_line_type(&value));
        definition.line_weight = line_weight;
        definition.line_scale = line_scale;
        Ok(())
    }
    /// Set or clear one placement color; example: `sketches.set_block_instance_color(sketch, instance, None)?`.
    pub fn set_block_instance_color(
        &mut self,
        sketch: DocumentSketchId,
        instance: SketchEntityId,
        color: Option<Color>,
    ) -> Result<(), SketchError> {
        validate_block_color(color.as_ref())?;
        let index = self.index(sketch)?;
        let item = self.sketches[index].block_instances.iter_mut().find(|item| item.id() == instance).ok_or_else(|| SketchError::Definition(format!("block instance {instance:?} in sketch {sketch:?}: expected an existing instance")))?;
        item.color = color;
        Ok(())
    }
    /// Set one placement's color, line type, weight, and scale together.
    pub fn set_block_instance_style(
        &mut self,
        sketch: DocumentSketchId,
        instance: SketchEntityId,
        color: Option<Color>,
        line_type: Option<String>,
        line_weight: Option<f32>,
        line_scale: Option<f32>,
    ) -> Result<(), SketchError> {
        validate_block_color(color.as_ref())?;
        validate_block_line_props(line_weight, line_scale)?;
        let index = self.index(sketch)?;
        let item = self.sketches[index]
            .block_instances
            .iter_mut()
            .find(|item| item.id() == instance)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "block instance {instance:?} in sketch {sketch:?}: expected an existing instance"
                ))
            })?;
        item.color = color;
        item.line_type = line_type.and_then(|value| normalize_line_type(&value));
        item.line_weight = line_weight;
        item.line_scale = line_scale;
        Ok(())
    }
    /// Compute the effective Geometry Properties style displayed for a block definition.
    pub fn effective_block_definition_style(&self, name: &str) -> SketchLineStyle {
        let Some(definition) = self
            .block_definitions
            .iter()
            .find(|definition| definition.name() == name)
        else {
            return SketchLineStyle::default();
        };
        let (entity_type, entity_weight) = uniform_definition_entity_format(definition.geometry());
        SketchLineStyle {
            color: definition.color().map(|c| [c.r, c.g, c.b]),
            line_type: definition.line_type().map(str::to_owned).or(entity_type),
            weight: definition.line_weight().or(entity_weight),
            scale: definition.line_scale(),
            dimensions_hidden: false,
        }
    }
    /// Compute the effective Geometry Properties style displayed for a placed block instance.
    /// Instance color stays independent of definition color; line type/weight/scale inherit defaults.
    pub fn effective_block_instance_style(
        &self,
        sketch: DocumentSketchId,
        instance: SketchEntityId,
    ) -> SketchLineStyle {
        let Ok(placed) = self.get(sketch) else {
            return SketchLineStyle::default();
        };
        let Some(item) = placed
            .block_instances()
            .iter()
            .find(|item| item.id() == instance)
        else {
            return SketchLineStyle::default();
        };
        let def_style = self.effective_block_definition_style(item.definition());
        SketchLineStyle {
            color: item.color().map(|c| [c.r, c.g, c.b]),
            line_type: item.line_type().map(str::to_owned).or(def_style.line_type),
            weight: item.line_weight().or(def_style.weight),
            scale: item.line_scale().or(def_style.scale),
            dimensions_hidden: false,
        }
    }
}
