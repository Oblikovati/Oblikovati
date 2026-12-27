// SPDX-License-Identifier: GPL-2.0-only
//! `Sketch.Format`: the line type, the line weight, and the color of selected sketch geometry.

use super::{tool_modify::SketchModification, wire::parse_hex_color};
use crate::sketch::{SketchEntityId, SketchError};
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE, SketchEntityFormat, SketchLineType};
use oblikovati_foundation::DomainError;

/// The first value keeps the line type of each entity, and the second one is that of the sketch.
pub(super) const LINE_TYPES: &[&str] = &[
    "Keep",
    "Default",
    "Continuous",
    "Dashed",
    "Center",
    "Hidden",
    "Phantom",
];

const MILLIMETERS_PER_CENTIMETER: f64 = 10.0;

/// The values that the user gave; `None` keeps the value of each entity.
struct FormatChange {
    line_type: Option<SketchLineType>,
    line_weight: Option<f64>,
    color: Option<Color>,
}

impl FormatChange {
    fn is_empty(&self) -> bool {
        self.line_type.is_none() && self.line_weight.is_none() && self.color.is_none()
    }

    fn apply(&self, format: &mut SketchEntityFormat) {
        if let Some(line_type) = &self.line_type {
            format.line_type = line_type.clone();
        }
        if let Some(line_weight) = self.line_weight {
            format.line_weight = line_weight;
        }
        if let Some(color) = &self.color {
            format.override_color = color.clone();
        }
    }
}

impl SketchModification<'_> {
    /// Change only the values that the user gave, on all selected entities or on none.
    pub(super) fn format(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        self.entity(0)?;
        let change = self.format_change()?;
        if change.is_empty() {
            let expected = "a line type, a line weight, or a color, got three empty fields";
            return Err(self.recipe.refused(expected));
        }
        let entities = self.ids();
        let mut candidate = self.sketch.clone();
        for entity in &entities {
            let current = candidate.entity_format(*entity);
            let current = current.map_err(SketchError::into_domain_error)?;
            let mut format = current.cloned().unwrap_or_default();
            change.apply(&mut format);
            let changed = candidate.set_entity_format(*entity, format);
            changed.map_err(SketchError::into_domain_error)?;
        }
        *self.sketch = candidate;
        Ok(entities)
    }

    fn format_change(&self) -> Result<FormatChange, DomainError> {
        let line_type = match self.recipe.text("lineType") {
            "Keep" | "" => None,
            "Default" => Some(SketchLineType::default()),
            name => Some(SketchLineType(name.to_ascii_lowercase().into())),
        };
        let weight = self.recipe.optional("weight", self.sheet)?;
        Ok(FormatChange {
            line_type,
            line_weight: weight.map(|weight| weight * MILLIMETERS_PER_CENTIMETER),
            color: self.format_color()?,
        })
    }

    fn format_color(&self) -> Result<Option<Color>, DomainError> {
        let raw = self.recipe.text("color");
        if raw.eq_ignore_ascii_case("default") {
            return Ok(Some(Color::default()));
        }
        let color = parse_hex_color(raw).map_err(|cause| self.recipe.refused(&cause.0))?;
        Ok(color.map(|[r, g, b]| Color {
            r,
            g,
            b,
            opacity: 1.0,
            source: OVERRIDE_COLOR_SOURCE,
        }))
    }
}
