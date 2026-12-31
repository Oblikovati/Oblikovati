// SPDX-License-Identifier: GPL-2.0-only
//! Retain authored sketch text independently of its derived glyph outlines.
use super::text_font::with_saved_font;
use super::{Sketch2D, SketchEntityId, SketchError, SketchRecipe, SketchTextParameterBinding};
use oblikovati_api::types::{
    Color, SKETCH_TEXT_FIELD_MODEL_PARAMETER, SketchTextField, SketchTextFraction,
    SketchTextLineSpacing, SketchTextRun, SketchTextStyle, TEXT_ALIGN_BASELINE, TEXT_ALIGN_CENTER,
    TEXT_ALIGN_LEFT, TEXT_ALIGN_LOWER, TEXT_ALIGN_MIDDLE, TEXT_ALIGN_RIGHT, TEXT_ALIGN_UPPER,
};

const TEXT_RECIPE_VERSION: u32 = 22;
const LINKED_TEXT_RECIPE_VERSION: u32 = 23;

/// Read a uniform width in percent, for example a label with no runs returns `Some(100.)`.
pub fn uniform_sketch_text_width(content: &str, runs: &[SketchTextRun]) -> Option<f64> {
    uniform_text_property(content, runs, 100., |run| {
        *run.width_percent.as_deref().unwrap_or(&100.)
    })
}

/// Read an overall color, for example `Some(None)` means all characters inherit their color.
/// Mixed inherited and explicit colors, or different explicit colors, return `None`.
pub fn uniform_sketch_text_color<'a>(
    content: &str,
    runs: &'a [SketchTextRun],
) -> Option<Option<&'a Color>> {
    uniform_text_property(content, runs, None, |run| run.color.as_deref())
}

fn uniform_text_property<'a, T: Copy + PartialEq>(
    content: &str,
    runs: &'a [SketchTextRun],
    base: T,
    value: impl Fn(&'a SketchTextRun) -> T,
) -> Option<T> {
    let mut prior_end = 0;
    let mut result = None;
    for run in runs {
        let current = value(run);
        let expected = *result.get_or_insert(if run.start == 0 { current } else { base });
        if current != expected || (run.start != prior_end && expected != base) {
            return None;
        }
        prior_end = run.end;
    }
    let uniform = result.unwrap_or(base);
    (uniform == base || usize::try_from(prior_end).ok() == Some(content.chars().count()))
        .then_some(uniform)
}

/// Convert percent to the font scale, for example `sketch_text_width_factor(50.) == Some(0.5)`.
pub fn sketch_text_width_factor(percent: f64) -> Option<f32> {
    let factor = (percent / 100.) as f32;
    (factor.is_finite() && factor > 0.).then_some(factor)
}

fn format_saved_text_fields(text: &SketchText2D) -> (String, String, String) {
    let angle_rad = text
        .geometry_path
        .as_ref()
        .map_or(text.style.rotation, |layout| layout.start_angle_rad);
    let start_angle = format!("{:.2} deg", angle_rad.to_degrees());
    let font = text.style.family.clone();
    let stretch = format_stretch_percent(saved_text_stretch_percent(text));
    (start_angle, font, stretch)
}

fn saved_text_stretch_percent(text: &SketchText2D) -> f64 {
    text.geometry_path
        .as_ref()
        .map(|layout| layout.stretch_percent)
        .or_else(|| {
            let runs = text.style.formatting_runs.as_deref().unwrap_or(&[]);
            uniform_sketch_text_width(&text.style.content, runs)
        })
        .unwrap_or(100.0)
}

fn format_stretch_percent(pct: f64) -> String {
    let hundredths = (pct * 100.0).round() as i64;
    if hundredths % 100 == 0 {
        format!("{}", hundredths / 100)
    } else {
        format!("{pct:.2}")
    }
}

#[cfg(test)]
#[path = "text_width_tests.rs"]
mod width_tests;

/// A text entity and its defining sketch point. The contract style uses centimetres and radians.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchText2D {
    pub id: SketchEntityId,
    pub anchor: SketchEntityId,
    pub style: SketchTextStyle,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameter_bindings: Vec<SketchTextParameterBinding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geometry_path: Option<super::SketchGeometryTextLayout>,
    /// The font file of the text; the recipe has it in `font_files`.
    #[serde(skip)]
    pub font: Option<super::SketchTextFont>,
    /// Only in a recipe: the identity of the file in `font_files`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) font_file: Option<String>,
}

impl SketchText2D {
    /// A text with a literal style and the fonts of the computer.
    /// Example: `sketch.add_text(SketchText2D::new(id, anchor, style))?`.
    pub fn new(id: SketchEntityId, anchor: SketchEntityId, style: SketchTextStyle) -> Self {
        Self {
            id,
            anchor,
            style,
            parameter_bindings: Vec::new(),
            geometry_path: None,
            font: None,
            font_file: None,
        }
    }
}

impl Sketch2D {
    /// Inspect authored text in insertion order, for example `sketch.texts()`.
    pub fn texts(&self) -> &[SketchText2D] {
        &self.texts
    }

    /// Read text by stable identity, for example `sketch.text(id)?`.
    pub fn text(&self, id: SketchEntityId) -> Result<&SketchText2D, SketchError> {
        self.texts.iter().find(|text| text.id == id).ok_or_else(|| {
            SketchError::Definition(format!(
                "sketch text {id:?}: expected an existing text entity"
            ))
        })
    }

    /// Saved `(start_angle, font, stretch)` fields for the first selected text, or the latest text (#4430).
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::Sketch2D;
    /// assert_eq!(Sketch2D::default().saved_text_fields(&[]), None);
    /// ```
    pub fn saved_text_fields(
        &self,
        selected: &[SketchEntityId],
    ) -> Option<(String, String, String)> {
        let text = selected
            .iter()
            .find_map(|id| self.text(*id).ok())
            .or_else(|| self.texts.last())?;
        Some(format_saved_text_fields(text))
    }

    /// Add an authored text entity after its anchor, for example `sketch.add_text(text)?`.
    pub fn add_text(&mut self, mut text: SketchText2D) -> Result<(), SketchError> {
        self.require_new_entity(text.id)?;
        self.point(text.anchor)?;
        normalize_bound_text_style(&mut text.style, &text.parameter_bindings)?;
        if let Some(layout) = &text.geometry_path {
            super::geometry_text::validate_geometry_text_layout(self, &text.style.content, layout)?;
        }
        self.entity_order.push(text.id);
        self.texts.push(text);
        Ok(())
    }

    /// Change content and style without changing identity, for example `sketch.set_text_style(id, style)?`.
    pub fn set_text_style(
        &mut self,
        id: SketchEntityId,
        style: SketchTextStyle,
    ) -> Result<(), SketchError> {
        let prior = self.text(id)?;
        if prior.style.linked_fields != style.linked_fields {
            return Err(SketchError::Definition(format!(
                "text {id:?} linked fields {:?}: expected a document edit to change field bindings",
                style.linked_fields
            )));
        }
        let parameter_bindings = prior.parameter_bindings.clone();
        self.set_bound_text_style(id, style, parameter_bindings)
    }

    /// Update the style and parameter bindings of an existing sketch text entity.
    pub fn set_bound_text_style(
        &mut self,
        id: SketchEntityId,
        mut style: SketchTextStyle,
        parameter_bindings: Vec<SketchTextParameterBinding>,
    ) -> Result<(), SketchError> {
        let text = self.text_mut(id)?;
        normalize_bound_text_style(&mut style, &parameter_bindings)?;
        if text.style.family != style.family {
            text.font = None;
        }
        text.style = style;
        text.parameter_bindings = parameter_bindings;
        Ok(())
    }

    pub(super) fn text_mut(
        &mut self,
        id: SketchEntityId,
    ) -> Result<&mut SketchText2D, SketchError> {
        self.texts
            .iter_mut()
            .find(|text| text.id == id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "sketch text {id:?}: expected an existing text entity"
                ))
            })
    }

    pub(super) fn capture_text_recipe(&self, recipe: &mut SketchRecipe) {
        if !self.texts.is_empty() {
            self.capture_point_ownership_metadata(recipe);
            recipe.texts = Some(self.texts.clone());
            recipe.version = if self.texts.iter().any(has_text_fields) {
                LINKED_TEXT_RECIPE_VERSION
            } else {
                TEXT_RECIPE_VERSION
            };
        }
    }

    pub(super) fn restore_text_recipe(&mut self, recipe: &SketchRecipe) -> Result<(), SketchError> {
        match (recipe.version, recipe.texts.as_deref()) {
            (1..TEXT_RECIPE_VERSION, None) => Ok(()),
            (v, None) if v > LINKED_TEXT_RECIPE_VERSION => Ok(()),
            (v, Some(texts)) if v > LINKED_TEXT_RECIPE_VERSION => {
                self.restore_text_entries(texts, recipe)
            }
            (TEXT_RECIPE_VERSION | LINKED_TEXT_RECIPE_VERSION, Some(texts))
                if valid_versioned_text_list(recipe.version, texts) =>
            {
                self.restore_text_entries(texts, recipe)
            }
            (version, texts) => Err(SketchError::Definition(format!(
                "text recipe {texts:?} in version {version}: expected literal text in version {TEXT_RECIPE_VERSION}, linked text in version {LINKED_TEXT_RECIPE_VERSION}, or no text list in earlier versions"
            ))),
        }
    }

    fn restore_text_entries(
        &mut self,
        texts: &[SketchText2D],
        recipe: &SketchRecipe,
    ) -> Result<(), SketchError> {
        texts
            .iter()
            .try_for_each(|text| self.add_text(with_saved_font(text, recipe)?))
    }
}

fn valid_versioned_text_list(version: u32, texts: &[SketchText2D]) -> bool {
    !texts.is_empty()
        && texts.iter().any(has_text_fields) == (version == LINKED_TEXT_RECIPE_VERSION)
}

fn has_text_fields(text: &SketchText2D) -> bool {
    text.style
        .linked_fields
        .as_ref()
        .is_some_and(|fields| !fields.is_empty())
}

fn normalize_bound_text_style(
    style: &mut SketchTextStyle,
    bindings: &[SketchTextParameterBinding],
) -> Result<(), SketchError> {
    normalize_text_style(style)?;
    let fields = style.linked_fields.as_deref().unwrap_or_default();
    let authored_positions = fields
        .iter()
        .filter(|field| field.kind == SKETCH_TEXT_FIELD_MODEL_PARAMETER)
        .map(|field| field.at);
    if authored_positions.eq(bindings.iter().map(|binding| binding.at)) {
        return Ok(());
    }
    Err(SketchError::Definition(format!(
        "text fields {fields:?} with bindings {bindings:?}: expected one parameter identity at each model field position"
    )))
}

fn normalize_text_style(style: &mut SketchTextStyle) -> Result<(), SketchError> {
    require_text_metrics(style)?;
    normalize_text_defaults(style);
    require_text_alignment(style)?;
    validate_text_annotations(style)
}

fn normalize_text_defaults(style: &mut SketchTextStyle) {
    if style.font_size == 0. {
        style.font_size = 0.;
    }
    if style.rotation == 0. {
        style.rotation = 0.;
    }
    if style.h_align.0.is_empty() {
        style.h_align = TEXT_ALIGN_LEFT;
    }
    if style.v_align.0.is_empty() {
        style.v_align = TEXT_ALIGN_BASELINE;
    }
}

fn validate_text_annotations(style: &mut SketchTextStyle) -> Result<(), SketchError> {
    SketchTextLineSpacing::validate(style.line_spacing.as_deref())
        .map_err(|error| SketchError::Definition(error.to_string()))?;
    let fractions = style.stacked_fractions.as_deref().unwrap_or_default();
    SketchTextFraction::validate(Some(&style.content), fractions)
        .map_err(|error| SketchError::Definition(error.to_string()))?;
    let fields = style.linked_fields.as_deref().unwrap_or_default();
    SketchTextField::validate(Some(&style.content), fields, fractions)
        .map_err(|error| SketchError::Definition(error.to_string()))?;
    if style.stacked_fractions.as_ref().is_some_and(Vec::is_empty) {
        style.stacked_fractions = None;
    }
    if style.linked_fields.as_ref().is_some_and(Vec::is_empty) {
        style.linked_fields = None;
    }
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    SketchTextRun::validate(Some(&style.content), runs)
        .map_err(|error| SketchError::Definition(error.to_string()))
}

fn require_text_metrics(style: &SketchTextStyle) -> Result<(), SketchError> {
    let SketchTextStyle {
        height,
        font_size,
        rotation,
        ..
    } = *style;
    if !height.is_finite()
        || height <= 0.
        || !font_size.is_finite()
        || font_size < 0.
        || !rotation.is_finite()
    {
        return Err(SketchError::Definition(format!(
            "sketch text metrics {height:?}, {font_size:?}, {rotation:?}: expected positive height, nonnegative font size and finite rotation"
        )));
    }
    Ok(())
}

fn require_text_alignment(style: &SketchTextStyle) -> Result<(), SketchError> {
    if ![TEXT_ALIGN_LEFT, TEXT_ALIGN_CENTER, TEXT_ALIGN_RIGHT].contains(&style.h_align)
        || ![
            TEXT_ALIGN_BASELINE,
            TEXT_ALIGN_LOWER,
            TEXT_ALIGN_MIDDLE,
            TEXT_ALIGN_UPPER,
        ]
        .contains(&style.v_align)
    {
        return Err(SketchError::Definition(format!(
            "sketch text alignment {:?}, {:?}: expected left/center/right and baseline/lower/middle/upper",
            style.h_align, style.v_align
        )));
    }
    Ok(())
}
