// SPDX-License-Identifier: GPL-2.0-only
//! What the Format Text window shows only for a text of a sketch (#4429).

use oblikovati_foundation::UnitsOfMeasure;
use std::sync::Arc;

/// The names that `GuiTextEdit::Choose` has for the controls of a sketch text. The option is the
/// text in the row, unless the name tells something different.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiSketchTextChoice, GuiTextEdit};
/// let edit = GuiTextEdit::Choose(GuiSketchTextChoice::SIZE, "6.10 mm".into());
/// assert_eq!(edit, GuiTextEdit::Choose("size", "6.10 mm".into()));
/// ```
pub struct GuiSketchTextChoice;

impl GuiSketchTextChoice {
    /// A length with its unit; the window refuses a size that is not a length.
    pub const SIZE: &'static str = "size";
    /// Left, Center, or Right.
    pub const HORIZONTAL: &'static str = "horizontal";
    /// Upper, Middle, Baseline, or Lower.
    pub const VERTICAL: &'static str = "vertical";
    /// Single, Double, 1.5 Lines, Multiple, or Exactly.
    pub const LINE_SPACING: &'static str = "line-spacing";
    /// The factor of Multiple, or the length of Exactly.
    pub const LINE_SPACING_VALUE: &'static str = "line-spacing-value";
    /// The turn of the text box in degrees: 0, 90, 180, or 270.
    pub const ROTATION: &'static str = "rotation";
    /// Sheet Color, or a color as `#rrggbb`.
    pub const FILL: &'static str = "fill";
    /// No Preset, Last Used, or the name of a preset.
    pub const PRESET: &'static str = "preset";
    /// Keep the text and its format as a new preset with this name.
    pub const NEW_PRESET: &'static str = "new-preset";
    /// Give the selected preset this name.
    pub const RENAME_PRESET: &'static str = "rename-preset";
    /// Put the text and its format into the selected preset; the option is empty.
    pub const SAVE_PRESET: &'static str = "save-preset";
    /// Remove the selected preset, and keep the text; the option is empty.
    pub const DELETE_PRESET: &'static str = "delete-preset";
    /// Recently Used, or Name.
    pub const PRESET_ORDER: &'static str = "preset-order";
    /// What a new text starts with: No Preset, Last Used, or Use Current Preset.
    pub const NEW_TEXT_PRESET: &'static str = "new-text-preset";
}

/// The order of the presets in their list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiTextPresetOrder {
    #[default]
    RecentlyUsed,
    Name,
}

/// What a new text starts with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum GuiNewTextPreset {
    #[default]
    NoPreset,
    LastUsed,
    /// The preset with this name.
    Named(String),
}

/// The named formats, which keep the content too.
///
/// # Example
/// ```
/// let presets = oblikovati_gui::GuiTextPresets::default();
/// assert_eq!(presets.shown(), "No Preset");
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiTextPresets {
    /// The names of the saved presets, from the one that the user used last.
    pub names: Vec<String>,
    /// Empty when the text has no preset.
    pub selected: String,
    /// The text is not the same as its preset, thus the list shows an asterisk before the name.
    pub is_changed: bool,
    /// The text started with the last used content and format.
    pub is_last_used: bool,
    pub order: GuiTextPresetOrder,
    pub new_text: GuiNewTextPreset,
}

pub(super) const NO_PRESET: &str = GuiTextPresets::NO_PRESET;
pub(super) const LAST_USED: &str = GuiTextPresets::LAST_USED;
pub(super) const CURRENT_PRESET: &str = GuiTextPresets::CURRENT_PRESET;
pub(super) const NAME_ORDER: &str = GuiTextPresets::NAME_ORDER;

impl GuiTextPresets {
    /// The row for a text without a preset.
    pub const NO_PRESET: &'static str = "No Preset";
    /// The row for the content and the format of the last accepted text.
    pub const LAST_USED: &'static str = "Last Used";
    /// The row that makes the selected preset the start of a new text.
    pub const CURRENT_PRESET: &'static str = "Use Current Preset";
    /// The row that sorts the presets by name.
    pub const NAME_ORDER: &'static str = "Name";

    /// The selected preset as the closed list shows it.
    ///
    /// # Example
    /// ```
    /// let selected = "f".to_owned();
    /// let presets = oblikovati_gui::GuiTextPresets { selected, is_changed: true, ..Default::default() };
    /// assert_eq!(presets.shown(), "*f");
    /// ```
    pub fn shown(&self) -> String {
        match (self.selected.as_str(), self.is_changed) {
            ("", _) => NO_PRESET.to_owned(),
            (name, true) => format!("*{name}"),
            (name, false) => name.to_owned(),
        }
    }

    pub(super) fn in_order(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.names.iter().map(String::as_str).collect();
        if self.order == GuiTextPresetOrder::Name {
            names.sort_by_key(|name| name.to_lowercase());
        }
        names
    }
}

/// The format of a text of a sketch. The defaults are the format of a new text.
///
/// # Example
/// ```
/// let controls = oblikovati_gui::GuiSketchTextControls::default();
/// assert_eq!((controls.size.as_str(), controls.horizontal), ("3.05 mm", "Left"));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchTextControls {
    /// A different number tells the window to take `GuiTextEditor::text` again, for example after a
    /// preset replaced it. The window has the changes of the user before the host has them.
    pub revision: u64,
    pub presets: GuiTextPresets,
    /// The height of the letters with its unit, and the heights in the list.
    pub size: String,
    pub sizes: Vec<String>,
    /// A size without a unit has the length unit of the document.
    pub units: Arc<UnitsOfMeasure>,
    /// The color of the letters that have no color of their own.
    pub default_color: [u8; 3],
    pub horizontal: &'static str,
    pub vertical: &'static str,
    pub line_spacing: &'static str,
    pub line_spacing_value: String,
    /// The distance between two rows as a multiple of the distance with the spacing "Single".
    pub row_pitch: f32,
    /// The turn of the text box in degrees.
    pub rotation: u16,
    /// The value that Insert puts into the text stays connected with this source. The window gives
    /// it back in `GuiTextRun::field`.
    pub inserted_source: String,
}

const SIZES: [&str; 8] = [
    "1.52 mm", "2.03 mm", "2.54 mm", "3.05 mm", "4.06 mm", "5.08 mm", "6.10 mm", "12.70 mm",
];
const PURPLE: [u8; 3] = [148, 87, 235];

impl Default for GuiSketchTextControls {
    fn default() -> Self {
        Self {
            revision: 0,
            presets: GuiTextPresets::default(),
            size: SIZES[3].to_owned(),
            sizes: SIZES.map(str::to_owned).into(),
            units: Arc::default(),
            default_color: PURPLE,
            horizontal: "Left",
            vertical: "Baseline",
            line_spacing: "Single",
            line_spacing_value: String::new(),
            row_pitch: 1.0,
            rotation: 0,
            inserted_source: String::new(),
        }
    }
}
