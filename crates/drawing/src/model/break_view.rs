// SPDX-License-Identifier: GPL-2.0-only
//! Authored drawing break-view operations, styles, orientations, and document mutations.
use super::{DrawingDocument, DrawingError, DrawingSheetRecipe, validation::require_label};
use serde::{Deserialize, Serialize};

pub(super) fn view_index(sheet: &DrawingSheetRecipe, name: &str) -> Result<usize, DrawingError> {
    sheet
        .views
        .iter()
        .position(|view| view.name == name)
        .ok_or_else(|| {
            DrawingError(format!(
                "drawing view {name:?}: expected a view on sheet {:?}",
                sheet.name
            ))
        })
}

pub const DEFAULT_BREAK_GAP_MM: f64 = 5.0;
pub const DEFAULT_BREAK_DISPLAY: f64 = 1.0;
pub const DEFAULT_BREAK_SYMBOLS: u8 = 1;
pub const MIN_BREAK_SPAN_MM: f64 = 0.5;

/// Illustrated break boundary style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingBreakStyle {
    /// First illustrated style: repeated jagged break boundaries (Symbols disabled).
    Rectangular,
    /// Second illustrated style: straight break line with configurable break symbol(s).
    #[default]
    Structural,
}

impl DrawingBreakStyle {
    /// Whether the Symbols count control is active for this break style.
    pub const fn allows_symbols(self) -> bool {
        matches!(self, Self::Structural)
    }
}

/// Direction of material removal for a drawing break.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingBreakOrientation {
    /// First orientation button: shortens view horizontally between vertical break boundaries.
    #[default]
    Horizontal,
    /// Second orientation button: shortens view vertically between horizontal break boundaries.
    Vertical,
}

/// Authored break operation attached to a drawing view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingBreakSpec {
    pub name: String,
    #[serde(default)]
    pub style: DrawingBreakStyle,
    #[serde(default)]
    pub orientation: DrawingBreakOrientation,
    /// Start boundary offset along the break axis relative to view center in sheet mm.
    pub start_offset_mm: f64,
    /// End boundary offset along the break axis relative to view center in sheet mm.
    pub end_offset_mm: f64,
    #[serde(default = "default_gap_mm")]
    pub gap_mm: f64,
    #[serde(default = "default_display_amplitude")]
    pub display_amplitude: f64,
    #[serde(default = "default_symbols")]
    pub symbols: u8,
    #[serde(default, skip_serializing_if = "is_false")]
    pub propagate_to_parent: bool,
}

impl DrawingBreakSpec {
    /// A break with the usual look between two offsets from the middle of the view.
    /// Example: `DrawingBreakSpec::between(-10.0, 15.0)` removes 25 mm around the middle.
    pub fn between(start_offset_mm: f64, end_offset_mm: f64) -> Self {
        Self {
            name: String::new(),
            style: DrawingBreakStyle::default(),
            orientation: DrawingBreakOrientation::default(),
            start_offset_mm,
            end_offset_mm,
            gap_mm: DEFAULT_BREAK_GAP_MM,
            display_amplitude: DEFAULT_BREAK_DISPLAY,
            symbols: DEFAULT_BREAK_SYMBOLS,
            propagate_to_parent: false,
        }
    }

    /// Normalize boundary order and validate all break parameters.
    pub fn normalized(mut self) -> Result<Self, DrawingError> {
        if self.start_offset_mm > self.end_offset_mm {
            std::mem::swap(&mut self.start_offset_mm, &mut self.end_offset_mm);
        }
        self.symbols = self.symbols.clamp(1, 3);
        self.validate()?;
        Ok(self)
    }

    /// Validate authored break measurements and naming.
    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("break name", &self.name)?;
        self.validate_bounds_and_gap()?;
        self.validate_display_params()
    }

    fn validate_bounds_and_gap(&self) -> Result<(), DrawingError> {
        let (start, end, name) = (self.start_offset_mm, self.end_offset_mm, &self.name);
        if !start.is_finite() || !end.is_finite() {
            return Err(DrawingError(format!(
                "break {name:?} bounds [{start}, {end}]: expected finite sheet mm offsets"
            )));
        }
        let span = end - start;
        if span < MIN_BREAK_SPAN_MM {
            return Err(DrawingError(format!(
                "break {name:?} span {span}: expected at least {MIN_BREAK_SPAN_MM} mm between boundaries"
            )));
        }
        self.validate_gap(span)
    }

    fn validate_gap(&self, span: f64) -> Result<(), DrawingError> {
        if !self.gap_mm.is_finite() || self.gap_mm <= 0.0 || self.gap_mm >= span {
            return Err(DrawingError(format!(
                "break {:?} gap {}: expected positive finite mm strictly less than span {span}",
                self.name, self.gap_mm
            )));
        }
        Ok(())
    }

    fn validate_display_params(&self) -> Result<(), DrawingError> {
        if !self.display_amplitude.is_finite() || !(0.2..=2.5).contains(&self.display_amplitude) {
            return Err(DrawingError(format!(
                "break {:?} display amplitude {}: expected finite value in 0.2..=2.5",
                self.name, self.display_amplitude
            )));
        }
        if !(1..=3).contains(&self.symbols) {
            return Err(DrawingError(format!(
                "break {:?} symbols {}: expected 1..=3",
                self.name, self.symbols
            )));
        }
        Ok(())
    }

    /// Amount by which this break shortens the view along its break axis in sheet mm.
    pub fn removed_span_mm(&self) -> f64 {
        (self.end_offset_mm - self.start_offset_mm - self.gap_mm).max(0.0)
    }
}

fn prepare_break_spec(
    existing: &[DrawingBreakSpec],
    view_name: &str,
    mut spec: DrawingBreakSpec,
) -> Result<DrawingBreakSpec, DrawingError> {
    if spec.name.trim().is_empty() {
        spec.name = next_break_name(existing);
    }
    let spec = spec.normalized()?;
    ensure_unique_break(existing, view_name, &spec.name)?;
    Ok(spec)
}

fn ensure_unique_break(
    breaks: &[DrawingBreakSpec],
    view_name: &str,
    name: &str,
) -> Result<(), DrawingError> {
    if breaks.iter().any(|existing| existing.name == name) {
        return Err(DrawingError(format!(
            "break {name:?} on view {view_name:?}: expected a unique break name"
        )));
    }
    Ok(())
}

fn propagate_break_to_parent(
    target: &mut super::DrawingSheetRecipe,
    parent_name: Option<&str>,
    child_scale: f64,
    spec: &DrawingBreakSpec,
) -> Result<(), DrawingError> {
    let Some(parent_name) = parent_name else {
        return Ok(());
    };
    let Ok(parent_idx) = super::document::view_index(target, parent_name) else {
        return Ok(());
    };
    let parent = &mut target.views[parent_idx];
    let parent_spec = scaled_parent_break(&parent.breaks, [parent.scale, child_scale], spec)?;
    parent.breaks.push(parent_spec);
    Ok(())
}

fn scaled_parent_break(
    existing: &[DrawingBreakSpec],
    scales: [f64; 2],
    spec: &DrawingBreakSpec,
) -> Result<DrawingBreakSpec, DrawingError> {
    let ratio = scale_ratio(scales);
    let (start, end) = (spec.start_offset_mm * ratio, spec.end_offset_mm * ratio);
    DrawingBreakSpec {
        name: next_break_name(existing),
        start_offset_mm: start,
        end_offset_mm: end,
        gap_mm: spec.gap_mm.min(((end - start).abs() * 0.45).max(0.1)),
        propagate_to_parent: false,
        ..spec.clone()
    }
    .normalized()
}

fn scale_ratio([parent, child]: [f64; 2]) -> f64 {
    if parent > 0.0 && child > 0.0 {
        parent / child
    } else {
        1.0
    }
}

/// Generate the next unique browser name (`Break1`, `Break2`, ...) for a view's breaks.
pub fn next_break_name(existing: &[DrawingBreakSpec]) -> String {
    let mut index = 1usize;
    loop {
        let candidate = format!("Break{index}");
        if existing.iter().all(|item| item.name != candidate) {
            return candidate;
        }
        index += 1;
    }
}

impl DrawingDocument {
    /// Attach a break operation to a drawing view, optionally propagating it to its parent view.
    /// Example: `drawing.add_view_break(0, "VIEW:2", spec)?`.
    pub fn add_view_break(
        &mut self,
        sheet: usize,
        view_name: &str,
        spec: DrawingBreakSpec,
    ) -> Result<String, DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = super::document::view_index(target, view_name)?;
        let spec = prepare_break_spec(&target.views[index].breaks, view_name, spec)?;
        let created_name = spec.name.clone();
        let (child_scale, parent_name) = (
            target.views[index].scale,
            target.views[index].parent_view.clone(),
        );
        target.views[index].breaks.push(spec.clone());
        if spec.propagate_to_parent {
            propagate_break_to_parent(target, parent_name.as_deref(), child_scale, &spec)?;
        }
        Ok(created_name)
    }

    /// Give a break of a view new values. The name of `spec` tells which break changes.
    /// Example: `drawing.replace_view_break(0, "VIEW1", DrawingBreakSpec { gap_mm: 6.0, ..spec })?`.
    pub fn replace_view_break(
        &mut self,
        sheet: usize,
        view_name: &str,
        spec: DrawingBreakSpec,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let view = super::document::view_index(target, view_name)?;
        let spec = spec.normalized()?;
        let breaks = &mut target.views[view].breaks;
        super::view_items::replace_named(breaks, |item| &item.name, view_name, spec)
    }

    /// Remove a named break operation from a drawing view.
    pub fn remove_view_break(
        &mut self,
        sheet: usize,
        view_name: &str,
        break_name: &str,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let view_idx = super::document::view_index(target, view_name)?;
        let break_idx = target.views[view_idx]
            .breaks
            .iter()
            .position(|item| item.name == break_name)
            .ok_or_else(|| {
                DrawingError(format!(
                    "break {break_name:?} on view {view_name:?}: expected an existing break"
                ))
            })?;
        target.views[view_idx].breaks.remove(break_idx);
        Ok(())
    }
}

fn default_gap_mm() -> f64 {
    DEFAULT_BREAK_GAP_MM
}
fn default_display_amplitude() -> f64 {
    DEFAULT_BREAK_DISPLAY
}
fn default_symbols() -> u8 {
    DEFAULT_BREAK_SYMBOLS
}
fn is_false(value: &bool) -> bool {
    !*value
}

#[cfg(test)]
#[path = "break_view_tests.rs"]
mod tests;
