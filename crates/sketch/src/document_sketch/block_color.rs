// SPDX-License-Identifier: GPL-2.0-only
//! Independent block definition and placement presentation overrides.
use super::{DocumentSketchId, DocumentSketches, SketchError};
use crate::sketch::SketchEntityId;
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
        let definition = self.block_definition_mut(name)?;
        definition.color = color;
        definition.line_type = line_type.and_then(|value| normalize_line_type(&value));
        definition.line_weight = line_weight;
        definition.line_scale = line_scale;
        Ok(())
    }

    fn block_definition_mut(
        &mut self,
        name: &str,
    ) -> Result<&mut super::SketchBlockDefinition, SketchError> {
        self.block_definitions
            .iter_mut()
            .find(|definition| definition.name() == name)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "block definition {name:?}: expected an existing name"
                ))
            })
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
}
