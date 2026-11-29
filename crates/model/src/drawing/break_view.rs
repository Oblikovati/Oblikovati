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
        if !self.start_offset_mm.is_finite() || !self.end_offset_mm.is_finite() {
            return Err(DrawingError(format!(
                "break {:?} bounds [{}, {}]: expected finite sheet mm offsets",
                self.name, self.start_offset_mm, self.end_offset_mm
            )));
        }
        let span = self.end_offset_mm - self.start_offset_mm;
        if span < MIN_BREAK_SPAN_MM {
            return Err(DrawingError(format!(
                "break {:?} span {span}: expected at least {MIN_BREAK_SPAN_MM} mm between boundaries",
                self.name
            )));
        }
        if !self.gap_mm.is_finite() || self.gap_mm <= 0.0 || self.gap_mm >= span {
            return Err(DrawingError(format!(
                "break {:?} gap {}: expected positive finite mm strictly less than span {span}",
                self.name, self.gap_mm
            )));
        }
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

/// Editable fields for an existing break operation on a drawing view.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingBreakEdit {
    pub style: Option<DrawingBreakStyle>,
    pub orientation: Option<DrawingBreakOrientation>,
    pub gap_mm: Option<f64>,
    pub display_amplitude: Option<f64>,
    pub symbols: Option<u8>,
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
        mut spec: DrawingBreakSpec,
    ) -> Result<String, DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = super::document::view_index(target, view_name)?;
        if spec.name.trim().is_empty() {
            spec.name = next_break_name(&target.views[index].breaks);
        }
        let spec = spec.normalized()?;
        if target.views[index]
            .breaks
            .iter()
            .any(|existing| existing.name == spec.name)
        {
            return Err(DrawingError(format!(
                "break {:?} on view {view_name:?}: expected a unique break name",
                spec.name
            )));
        }
        let child_scale = target.views[index].scale;
        let parent_name = target.views[index].parent_view.clone();
        let created_name = spec.name.clone();
        let propagate = spec.propagate_to_parent;
        target.views[index].breaks.push(spec.clone());

        if propagate
            && let Some(parent_name) = parent_name
            && let Ok(parent_idx) = super::document::view_index(target, &parent_name)
        {
            let parent_scale = target.views[parent_idx].scale;
            let ratio = if child_scale > 0.0 && parent_scale > 0.0 {
                parent_scale / child_scale
            } else {
                1.0
            };
            let start = spec.start_offset_mm * ratio;
            let end = spec.end_offset_mm * ratio;
            let parent_span = (end - start).abs();
            let parent_gap = spec.gap_mm.min((parent_span * 0.45).max(0.1));
            let parent_spec = DrawingBreakSpec {
                name: next_break_name(&target.views[parent_idx].breaks),
                style: spec.style,
                orientation: spec.orientation,
                start_offset_mm: start,
                end_offset_mm: end,
                gap_mm: parent_gap,
                display_amplitude: spec.display_amplitude,
                symbols: spec.symbols,
                propagate_to_parent: false,
            }
            .normalized()?;
            target.views[parent_idx].breaks.push(parent_spec);
        }
        Ok(created_name)
    }

    /// Update properties of an existing break operation on a drawing view.
    /// Example: `drawing.edit_view_break(0, "VIEW:2", "Break1", edit)?`.
    pub fn edit_view_break(
        &mut self,
        sheet: usize,
        view_name: &str,
        break_name: &str,
        edit: DrawingBreakEdit,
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
        let mut next = target.views[view_idx].breaks[break_idx].clone();
        if let Some(style) = edit.style {
            next.style = style;
        }
        if let Some(orientation) = edit.orientation {
            next.orientation = orientation;
        }
        if let Some(gap) = edit.gap_mm {
            next.gap_mm = gap;
        }
        if let Some(amplitude) = edit.display_amplitude {
            next.display_amplitude = amplitude;
        }
        if let Some(symbols) = edit.symbols {
            next.symbols = symbols;
        }
        target.views[view_idx].breaks[break_idx] = next.normalized()?;
        Ok(())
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
mod tests {
    use super::*;
    use crate::drawing::DrawingBaseViewDefinition;
    use oblikovati_api::types::{BASE_VIEW_FRONT, BASE_VIEW_TOP};

    fn sample_drawing() -> DrawingDocument {
        let mut doc = DrawingDocument::new();
        doc.set_model_reference("elongated-block.opd").unwrap();
        let base = DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_FRONT, 0.02, [210.0, 100.0])
            .unwrap();
        let child = DrawingBaseViewDefinition::new_projected(
            "VIEW:2",
            "VIEW:1",
            BASE_VIEW_TOP,
            0.02,
            [210.0, 180.0],
        )
        .unwrap();
        doc.add_base_view_definition(0, base).unwrap();
        doc.add_base_view_definition(0, child).unwrap();
        doc
    }

    #[test]
    fn add_break_without_propagation_leaves_parent_unbroken() {
        let mut doc = sample_drawing();
        let spec = DrawingBreakSpec {
            name: String::new(),
            style: DrawingBreakStyle::Structural,
            orientation: DrawingBreakOrientation::Horizontal,
            start_offset_mm: 20.0,
            end_offset_mm: -20.0,
            gap_mm: 5.0,
            display_amplitude: 1.0,
            symbols: 1,
            propagate_to_parent: false,
        };
        let created = doc.add_view_break(0, "VIEW:2", spec).unwrap();
        assert_eq!(created, "Break1");
        let views = &doc.sheets()[0].views;
        assert!(views[0].breaks.is_empty());
        assert_eq!(views[1].breaks.len(), 1);
        assert_eq!(views[1].breaks[0].start_offset_mm, -20.0);
        assert_eq!(views[1].breaks[0].end_offset_mm, 20.0);
        assert_eq!(views[1].breaks[0].removed_span_mm(), 35.0);
    }

    #[test]
    fn add_break_with_propagation_breaks_parent_too() {
        let mut doc = sample_drawing();
        let spec = DrawingBreakSpec {
            name: String::new(),
            style: DrawingBreakStyle::Structural,
            orientation: DrawingBreakOrientation::Horizontal,
            start_offset_mm: -20.0,
            end_offset_mm: 20.0,
            gap_mm: 5.0,
            display_amplitude: 1.0,
            symbols: 2,
            propagate_to_parent: true,
        };
        doc.add_view_break(0, "VIEW:2", spec).unwrap();
        let views = &doc.sheets()[0].views;
        assert_eq!(views[0].breaks.len(), 1);
        assert_eq!(views[1].breaks.len(), 1);
        assert_eq!(views[0].breaks[0].name, "Break1");
        assert_eq!(views[0].breaks[0].symbols, 2);
    }

    #[test]
    fn edit_break_updates_style_and_disables_symbols_for_rectangular() {
        let mut doc = sample_drawing();
        let spec = DrawingBreakSpec {
            name: String::new(),
            style: DrawingBreakStyle::Structural,
            orientation: DrawingBreakOrientation::Horizontal,
            start_offset_mm: -20.0,
            end_offset_mm: 20.0,
            gap_mm: 5.0,
            display_amplitude: 1.0,
            symbols: 1,
            propagate_to_parent: false,
        };
        let name = doc.add_view_break(0, "VIEW:2", spec).unwrap();
        doc.edit_view_break(
            0,
            "VIEW:2",
            &name,
            DrawingBreakEdit {
                style: Some(DrawingBreakStyle::Rectangular),
                ..Default::default()
            },
        )
        .unwrap();
        let brk = &doc.sheets()[0].views[1].breaks[0];
        assert_eq!(brk.style, DrawingBreakStyle::Rectangular);
        assert!(!brk.style.allows_symbols());
    }
}
