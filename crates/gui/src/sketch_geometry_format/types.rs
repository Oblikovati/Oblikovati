// SPDX-License-Identifier: GPL-2.0-only
//! Shared types, constants, and `.lin` parsing for sketch Geometry Format.
use std::path::PathBuf;

/// Captured color dropdown choices (Scenario 20).
pub const NAMED_COLORS: &[(&str, [u8; 3])] = &[
    ("Black", [0, 0, 0]),
    ("Red", [255, 0, 0]),
    ("Yellow", [255, 255, 0]),
    ("Green", [0, 255, 0]),
    ("Cyan", [0, 255, 255]),
    ("Blue", [0, 0, 255]),
    ("Magenta", [255, 0, 255]),
    ("White", [255, 255, 255]),
];

/// Captured line-weight choices in mm (Scenario 21).
pub const LINE_WEIGHTS_MM: &[f64] = &[
    0.00, 0.05, 0.10, 0.13, 0.15, 0.18, 0.20, 0.25, 0.30, 0.36, 0.41, 0.51, 0.53, 0.61, 0.71, 0.79,
    0.89, 0.99, 1.07, 1.19, 1.40, 1.57, 2.01, 2.79, 3.99,
];

/// Standard line types listed in the Format ribbon dropdown before `Other`.
pub const DROPDOWN_LINE_TYPES: &[(&str, &str)] = &[
    ("Default", ""),
    ("Continuous", "continuous"),
    ("Dashed", "dashed"),
    ("Hidden", "hidden"),
    ("Center", "center"),
    ("Phantom", "phantom"),
];

/// Built-in line types in `Select Line Type` from `By Layer` through `Double Dash Triple Dot`.
pub const BUILTIN_SELECT_LINE_TYPES: &[&str] = &[
    "By Layer",
    "Continuous",
    "Dashed",
    "Dash Space",
    "Long Dash Dotted",
    "Long Dash Double Dot",
    "Long Dash Triple Dot",
    "Dotted",
    "Chain",
    "Double Dash Chain",
    "Dash Double Dot",
    "Dash Dot",
    "Double Dash Dot",
    "Double Dash Double Dot",
    "Triple Dash Dot",
    "Double Dash Triple Dot",
];

/// Snapshot of Geometry Format controls shown in the Format ribbon panel.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchGeometryFormatState {
    pub show_format: bool,
    pub line_type: String,
    pub color: Option<[u8; 3]>,
    pub line_weight_mm: Option<f64>,
    pub loaded_line_types: Vec<String>,
    pub browser_start_dir: Option<PathBuf>,
}

impl Default for GuiSketchGeometryFormatState {
    fn default() -> Self {
        Self {
            show_format: true,
            line_type: String::new(),
            color: None,
            line_weight_mm: None,
            loaded_line_types: Vec::new(),
            browser_start_dir: None,
        }
    }
}

/// Actions emitted by the sketch Format panel and line-type dialogs.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSketchGeometryFormatAction {
    SetLineType(String),
    SetColor(Option<[u8; 3]>),
    SetLineWeight(Option<f64>),
    ToggleShowFormat,
    RegisterLoadedLineType(String),
    OpenBlockInstanceProperties {
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        instance: oblikovati_model::sketch::SketchEntityId,
    },
    SetBlockInstanceStyle {
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        instance: oblikovati_model::sketch::SketchEntityId,
        style: crate::GuiSketchLineStyle,
    },
    SetBlockDefinitionStyle {
        document: u64,
        name: String,
        style: crate::GuiSketchLineStyle,
    },
}

impl GuiSketchGeometryFormatAction {
    pub(crate) fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        match self {
            Self::SetBlockInstanceStyle { document, .. }
            | Self::SetBlockDefinitionStyle { document, .. } => state.document == Some(*document),
            _ => state.authoring == crate::GuiAuthoringContext::Sketch,
        }
    }
}

/// Display label for a stored line type key.
pub fn line_type_label(stored: &str) -> String {
    let trimmed = stored.trim();
    if trimmed.is_empty() {
        return "Default".to_owned();
    }
    for &(label, key) in DROPDOWN_LINE_TYPES {
        if !key.is_empty() && key.eq_ignore_ascii_case(trimmed) {
            return label.to_owned();
        }
    }
    trimmed.to_owned()
}

/// Whether `stored` is a non-standard / loaded line type represented by `Other` in the dropdown.
pub fn is_other_line_type(stored: &str) -> bool {
    let trimmed = stored.trim();
    if trimmed.is_empty() {
        return false;
    }
    !DROPDOWN_LINE_TYPES
        .iter()
        .any(|(_, key)| !key.is_empty() && key.eq_ignore_ascii_case(trimmed))
}

/// Display label for an optional RGB color override.
pub fn color_label(color: Option<[u8; 3]>) -> String {
    let Some(rgb) = color else {
        return "Default".to_owned();
    };
    for &(label, swatch) in NAMED_COLORS {
        if swatch == rgb {
            return label.to_owned();
        }
    }
    format!("({})({})({})", rgb[0], rgb[1], rgb[2])
}

/// Display label for an optional line weight in mm.
pub fn weight_label(weight_mm: Option<f64>) -> String {
    match weight_mm {
        Some(value) if value.is_finite() && value >= 0.0 => format!("{value:.2} mm"),
        _ => "Default".to_owned(),
    }
}

/// One definition parsed from an AutoCAD/Inventor `.lin` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinDefinition {
    pub name: String,
    pub description: String,
}

/// Parse `*NAME,description` entries from `.lin` text.
pub fn parse_lin_definitions(src: &str) -> Vec<LinDefinition> {
    let mut defs = Vec::new();
    let mut pending: Option<LinDefinition> = None;
    for raw in src.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('*') {
            let mut parts = rest.splitn(2, ',');
            let name = parts.next().unwrap_or("").trim().to_owned();
            let description = parts.next().unwrap_or("").trim().to_owned();
            if !name.is_empty() {
                pending = Some(LinDefinition { name, description });
            }
            continue;
        }
        if let Some(def) = pending.take() {
            defs.push(def);
        }
    }
    defs
}

/// Default built-in `acadiso.lin` entries shown before browsing a custom file.
pub fn default_lin_definitions() -> Vec<LinDefinition> {
    [
        ("CENTER", "Center ____ _ ____ _ ____"),
        ("DASHED", "Dashed __ __ __ __ __ __"),
        ("HIDDEN", "Hidden _ _ _ _ _ _ _ _"),
        ("PHANTOM", "Phantom _____ _ _ _____"),
    ]
    .into_iter()
    .map(|(name, description)| LinDefinition {
        name: name.to_owned(),
        description: description.to_owned(),
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_scenario_lin_definitions_in_order() {
        let src = "*BORDER,Repeated border pattern\nA,0.5,-0.25\n*CENTER,Centerline pattern\nA,1.25,-0.25\n";
        let defs = parse_lin_definitions(src);
        assert_eq!(defs.len(), 2);
        assert_eq!(defs[0].name, "BORDER");
        assert_eq!(defs[1].name, "CENTER");
    }

    #[test]
    fn labels_match_captured_dropdown_names() {
        assert_eq!(line_type_label(""), "Default");
        assert_eq!(line_type_label("dashed"), "Dashed");
        assert_eq!(line_type_label("BORDER"), "BORDER");
        assert!(is_other_line_type("BORDER"));
        assert!(!is_other_line_type("dashed"));
        assert_eq!(color_label(None), "Default");
        assert_eq!(color_label(Some([255, 0, 0])), "Red");
        assert_eq!(weight_label(None), "Default");
        assert_eq!(weight_label(Some(0.51)), "0.51 mm");
        assert_eq!(weight_label(Some(3.99)), "3.99 mm");
    }
}
