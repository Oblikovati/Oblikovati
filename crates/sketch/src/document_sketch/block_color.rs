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

/// The line type and the line weight in millimeters.
type BlockLine = (Option<String>, Option<f32>);

impl super::SketchBlockDefinition {
    /// The line type and weight of the block: its own, or the ones that all its curves have. A
    /// definition of curves that already had a format has no line type of its own (#4430).
    ///
    /// # Example
    /// `definition.shown_line()` is `(Some("Dashed".into()), Some(0.61))` for one dashed line.
    pub fn shown_line(&self) -> BlockLine {
        let common = self.common_line();
        (
            self.line_type.clone().or(common.0),
            self.line_weight.or(common.1),
        )
    }

    /// The format of the curves; nothing when they are different. Points have no line.
    fn common_line(&self) -> BlockLine {
        let geometry = self.geometry();
        let formats = geometry.entity_format_overrides();
        let is_point = |id: &SketchEntityId| geometry.points().iter().any(|it| it.id == *id);
        let curves = geometry.entity_ids().iter().copied();
        let curves = curves.filter(|id| !is_point(id));
        let mut lines = curves.map(|id| {
            let format = formats.get(&id)?;
            let line_type = normalize_line_type(&format.line_type.0);
            let weight = (format.line_weight > 0.0).then_some(format.line_weight as f32);
            Some((line_type, weight))
        });
        let first = lines.next().flatten();
        let is_common = lines.all(|line| line == first);
        first.filter(|_| is_common).unwrap_or_default()
    }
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
        self.block_instance_mut((sketch, instance))?.color = color;
        Ok(())
    }

    /// Set the color, line type, weight, and scale of one placement together.
    /// Example: `sketches.set_block_instance_style((sketch, instance), None, (None, Some(0.5), None))?`.
    pub fn set_block_instance_style(
        &mut self,
        target: (DocumentSketchId, SketchEntityId),
        color: Option<Color>,
        (line_type, line_weight, line_scale): (Option<String>, Option<f32>, Option<f32>),
    ) -> Result<(), SketchError> {
        validate_block_color(color.as_ref())?;
        validate_block_line_props(line_weight, line_scale)?;
        let instance = self.block_instance_mut(target)?;
        instance.color = color;
        instance.line_type = line_type.and_then(|value| normalize_line_type(&value));
        instance.line_weight = line_weight;
        instance.line_scale = line_scale;
        Ok(())
    }

    /// The line type and weight of one placement: its own, or the ones of its definition.
    ///
    /// # Example
    /// `sketches.shown_instance_line(&sketch.block_instances()[0])`
    pub fn shown_instance_line(&self, instance: &super::SketchBlockInstance) -> BlockLine {
        let mut definitions = self.block_definitions.iter();
        let definition = definitions.find(|it| it.name() == instance.definition());
        let (line_type, weight) = definition.map(|it| it.shown_line()).unwrap_or_default();
        (
            instance.line_type.clone().or(line_type),
            instance.line_weight.or(weight),
        )
    }

    fn block_instance_mut(
        &mut self,
        (sketch, instance): (DocumentSketchId, SketchEntityId),
    ) -> Result<&mut super::SketchBlockInstance, SketchError> {
        let index = self.index(sketch)?;
        let mut instances = self.sketches[index].block_instances.iter_mut();
        instances.find(|item| item.id() == instance).ok_or_else(|| {
            SketchError::Definition(format!(
                "block instance {instance:?} in sketch {sketch:?}: expected an existing instance"
            ))
        })
    }
}
