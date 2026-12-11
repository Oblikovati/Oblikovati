// SPDX-License-Identifier: GPL-2.0-only
//! Standard and custom drawing sheet size catalog and unit formatting for Edit Sheet.
use crate::declarative::view_models::drawing::GuiDrawingSheetRecipe as DrawingSheetRecipe;
use oblikovati_api::types::{
    SHEET_SIZE_A0, SHEET_SIZE_A1, SHEET_SIZE_A2, SHEET_SIZE_A3, SHEET_SIZE_A4, SHEET_SIZE_ANSI_A,
    SHEET_SIZE_ANSI_B, SHEET_SIZE_ANSI_C, SHEET_SIZE_ANSI_D, SHEET_SIZE_ANSI_E, SHEET_SIZE_CUSTOM,
    SheetSize,
};

pub(super) const MM_PER_INCH: f64 = 25.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SizeChoice {
    A,
    B,
    C,
    D,
    E,
    F,
    A4,
    A3,
    A2,
    A1,
    A0,
    CustomInch,
    CustomMm,
}

impl SizeChoice {
    pub(super) const ALL: &[Self] = &[
        Self::A,
        Self::B,
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::A4,
        Self::A3,
        Self::A2,
        Self::A1,
        Self::A0,
        Self::CustomInch,
        Self::CustomMm,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
            Self::A4 => "A4",
            Self::A3 => "A3",
            Self::A2 => "A2",
            Self::A1 => "A1",
            Self::A0 => "A0",
            Self::CustomInch => "Custom Size (in)",
            Self::CustomMm => "Custom Size (mm)",
        }
    }

    pub(super) fn is_custom(self) -> bool {
        matches!(self, Self::CustomInch | Self::CustomMm)
    }

    pub(super) fn is_inch(self) -> bool {
        matches!(
            self,
            Self::A | Self::B | Self::C | Self::D | Self::E | Self::F | Self::CustomInch
        )
    }

    /// Portrait `[width, height]` in the choice's native display unit (`in` or `mm`).
    pub(super) fn portrait_native(self) -> Option<[f64; 2]> {
        Some(match self {
            Self::A => [8.5, 11.0],
            Self::B => [11.0, 17.0],
            Self::C => [17.0, 22.0],
            Self::D => [22.0, 34.0],
            Self::E => [34.0, 44.0],
            Self::F => [28.0, 40.0],
            Self::A4 => [210.0, 297.0],
            Self::A3 => [297.0, 420.0],
            Self::A2 => [420.0, 594.0],
            Self::A1 => [594.0, 841.0],
            Self::A0 => [841.0, 1189.0],
            Self::CustomInch | Self::CustomMm => return None,
        })
    }

    pub(super) fn to_model(self) -> (SheetSize, &'static str) {
        match self {
            Self::A => (SHEET_SIZE_ANSI_A, ""),
            Self::B => (SHEET_SIZE_ANSI_B, ""),
            Self::C => (SHEET_SIZE_ANSI_C, ""),
            Self::D => (SHEET_SIZE_ANSI_D, ""),
            Self::E => (SHEET_SIZE_ANSI_E, ""),
            Self::F => (SHEET_SIZE_CUSTOM, "F"),
            Self::A4 => (SHEET_SIZE_A4, ""),
            Self::A3 => (SHEET_SIZE_A3, ""),
            Self::A2 => (SHEET_SIZE_A2, ""),
            Self::A1 => (SHEET_SIZE_A1, ""),
            Self::A0 => (SHEET_SIZE_A0, ""),
            Self::CustomInch => (SHEET_SIZE_CUSTOM, "Custom Size (in)"),
            Self::CustomMm => (SHEET_SIZE_CUSTOM, "Custom Size (mm)"),
        }
    }

    pub(super) fn from_sheet(sheet: &DrawingSheetRecipe) -> Self {
        match sheet.size {
            SHEET_SIZE_ANSI_A => Self::A,
            SHEET_SIZE_ANSI_B => Self::B,
            SHEET_SIZE_ANSI_C => Self::C,
            SHEET_SIZE_ANSI_D => Self::D,
            SHEET_SIZE_ANSI_E => Self::E,
            SHEET_SIZE_A4 => Self::A4,
            SHEET_SIZE_A3 => Self::A3,
            SHEET_SIZE_A2 => Self::A2,
            SHEET_SIZE_A1 => Self::A1,
            SHEET_SIZE_A0 => Self::A0,
            _ => match sheet.size_preset.as_str() {
                "F" => Self::F,
                "Custom Size (in)" => Self::CustomInch,
                _ => Self::CustomMm,
            },
        }
    }
}

pub(super) fn format_dimension(value: f64) -> String {
    let rounded = (value * 1000.0).round() / 1000.0;
    if (rounded - rounded.round()).abs() < 1e-6 {
        format!("{}", rounded.round() as i64)
    } else {
        let text = format!("{rounded:.3}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}
