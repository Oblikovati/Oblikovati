// SPDX-License-Identifier: GPL-2.0-only
//! Path-bound sketch text layout (Geometry Text) authored on an existing line or arc.
use super::{Sketch2D, SketchEntityId, SketchError, SketchTextParameterBinding};
use oblikovati_api::types::SketchTextStyle;

/// Reading direction along the selected path.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum GeometryTextDirection {
    #[default]
    Forward,
    Reverse,
}

/// Side of the path (below/above for a line, outside/inside for an arc).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum GeometryTextPosition {
    #[default]
    First,
    Second,
}

/// Optional per-character-range font family and height overrides for Geometry Text.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryTextCharacterRun {
    pub start: u32,
    pub end: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_cm: Option<f64>,
}

/// Authored layout binding a `SketchText2D` to an eligible sketch line or arc.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchGeometryTextLayout {
    pub path: SketchEntityId,
    #[serde(default)]
    pub direction: GeometryTextDirection,
    #[serde(default)]
    pub position: GeometryTextPosition,
    #[serde(default)]
    pub fit_to_path: bool,
    /// Offset from the path in centimetres (UI displays millimetres).
    #[serde(default)]
    pub offset_cm: f64,
    /// Horizontal width stretch percentage (default 100%).
    #[serde(default = "default_stretch_percent")]
    pub stretch_percent: f64,
    /// Angular offset along a circular/arc path in radians (UI displays degrees).
    #[serde(default)]
    pub start_angle_rad: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub character_runs: Vec<GeometryTextCharacterRun>,
}

impl SketchGeometryTextLayout {
    /// The layout of a new text on `path`, at the start of the curve and with the width of the font.
    ///
    /// # Example
    /// `SketchGeometryTextLayout::on(line).stretch_percent == 100.0`
    pub fn on(path: SketchEntityId) -> Self {
        Self {
            path,
            direction: GeometryTextDirection::default(),
            position: GeometryTextPosition::default(),
            fit_to_path: false,
            offset_cm: 0.0,
            stretch_percent: default_stretch_percent(),
            start_angle_rad: 0.0,
            character_runs: Vec::new(),
        }
    }

    /// Whether the text goes from the end of the curve to its start, and whether it is on the
    /// second side of the curve.
    ///
    /// # Example
    /// `SketchGeometryTextLayout::on(line).second_sides() == [false, false]`
    pub fn second_sides(&self) -> [bool; 2] {
        [
            self.direction == GeometryTextDirection::Reverse,
            self.position == GeometryTextPosition::Second,
        ]
    }

    /// Choose the direction and the side as [`Self::second_sides`] tells them.
    ///
    /// # Example
    /// `layout.choose_sides([false, true])` puts the text above a level line.
    pub fn choose_sides(&mut self, [reverse, second]: [bool; 2]) {
        self.direction = match reverse {
            true => GeometryTextDirection::Reverse,
            false => GeometryTextDirection::Forward,
        };
        self.position = match second {
            true => GeometryTextPosition::Second,
            false => GeometryTextPosition::First,
        };
    }
}

fn default_stretch_percent() -> f64 {
    100.0
}

impl Sketch2D {
    /// Change the content of a text and the curve that it follows; the text keeps its identity.
    ///
    /// # Example
    /// `sketch.set_text_on_path(id, (style, bindings), layout)?`
    pub(crate) fn set_text_on_path(
        &mut self,
        id: SketchEntityId,
        (style, bindings): (SketchTextStyle, Vec<SketchTextParameterBinding>),
        layout: SketchGeometryTextLayout,
    ) -> Result<(), SketchError> {
        validate_geometry_text_layout(self, &style.content, &layout)?;
        let anchor = geometry_text_path_anchor(self, layout.path)?;
        self.set_bound_text_style(id, style, bindings)?;
        let text = self.text_mut(id)?;
        (text.anchor, text.geometry_path) = (anchor, Some(layout));
        Ok(())
    }
}

/// Validate that a Geometry Text layout references an existing line or arc and finite metrics.
pub(super) fn validate_geometry_text_layout(
    sketch: &Sketch2D,
    content: &str,
    layout: &SketchGeometryTextLayout,
) -> Result<(), SketchError> {
    let _ = geometry_text_path_anchor(sketch, layout.path)?;
    validate_layout_metrics(layout)?;
    let char_count = u32::try_from(content.chars().count()).unwrap_or(u32::MAX);
    layout
        .character_runs
        .iter()
        .try_for_each(|run| validate_character_run(run, char_count))
}

fn validate_layout_metrics(layout: &SketchGeometryTextLayout) -> Result<(), SketchError> {
    if !layout.offset_cm.is_finite()
        || !layout.stretch_percent.is_finite()
        || layout.stretch_percent <= 0.0
        || !layout.start_angle_rad.is_finite()
    {
        return Err(SketchError::Definition(format!(
            "geometry text layout offset {:?}, stretch {:?}, start angle {:?}: expected finite offset/angle and positive stretch",
            layout.offset_cm, layout.stretch_percent, layout.start_angle_rad
        )));
    }
    Ok(())
}

fn validate_character_run(
    run: &GeometryTextCharacterRun,
    char_count: u32,
) -> Result<(), SketchError> {
    if run.start > run.end || run.end > char_count {
        return Err(SketchError::Definition(format!(
            "geometry text character run {}..{} exceeds content length {char_count}",
            run.start, run.end
        )));
    }
    if let Some(height) = run.height_cm
        && (!height.is_finite() || height <= 0.0)
    {
        return Err(SketchError::Definition(format!(
            "geometry text character run height {height:?}: expected positive finite cm"
        )));
    }
    Ok(())
}

/// Return an existing sketch point belonging to an eligible Geometry Text path (line or arc).
/// Reusing the path's endpoint keeps Geometry Text at zero additional degrees of freedom.
pub fn geometry_text_path_anchor(
    sketch: &Sketch2D,
    path: SketchEntityId,
) -> Result<SketchEntityId, SketchError> {
    if let Ok(line) = sketch.line(path) {
        return Ok(line.endpoints[0]);
    }
    if let Ok(arc) = sketch.arc(path) {
        return Ok(arc.start);
    }
    Err(SketchError::Definition(format!(
        "geometry text path {path:?}: expected an existing sketch line or arc"
    )))
}
