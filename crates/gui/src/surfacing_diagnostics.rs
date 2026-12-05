// SPDX-License-Identifier: GPL-2.0-only
//! Typed diagnostic shading modes, calibrated parameters, and preset helpers for Inspect > Analysis (#4255, #4261).

/// Typed diagnostic shading mode on Inspect > Analysis mapping 1:1 to `DiagnosticShaderMode` (#4255).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum GuiDiagnosticShaderMode {
    Zebra,
    HighlightLines,
    LightTunnel,
    Isophote,
    GaussianCurvature,
    MeanCurvature,
    MinCurvature,
    MaxCurvature,
    DraftAngle,
    Orientation,
    ClayAo,
}

impl GuiDiagnosticShaderMode {
    /// All diagnostic shading modes in Inspect > Analysis display order.
    pub const ALL: [Self; 11] = [
        Self::Zebra,
        Self::HighlightLines,
        Self::LightTunnel,
        Self::Isophote,
        Self::GaussianCurvature,
        Self::MeanCurvature,
        Self::MinCurvature,
        Self::MaxCurvature,
        Self::DraftAngle,
        Self::Orientation,
        Self::ClayAo,
    ];

    /// Visible menu/ribbon label for this diagnostic shader mode.
    ///
    /// Example: `assert_eq!(GuiDiagnosticShaderMode::Zebra.label(), "Zebra");`
    pub fn label(self) -> &'static str {
        match self {
            Self::Zebra => "Zebra",
            Self::HighlightLines => "Highlight Lines",
            Self::LightTunnel => "Light Tunnel",
            Self::Isophote => "Isophote",
            Self::GaussianCurvature => "Gaussian Curvature",
            Self::MeanCurvature => "Mean Curvature",
            Self::MinCurvature => "Min Curvature",
            Self::MaxCurvature => "Max Curvature",
            Self::DraftAngle => "Draft Angle",
            Self::Orientation => "Orientation",
            Self::ClayAo => "Clay AO",
        }
    }
}

/// Calibrated diagnostic shading parameters wired into `ViewportDiagnosticShader` (#4255, #4261).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DiagnosticShaderParams {
    /// Zebra stripe frequency multiplier (`0.1..=20.0`, default `1.0`).
    pub zebra_repeats: f64,
    /// `true` for horizontal stripes, `false` for vertical stripes (default `true`).
    pub zebra_horizontal: bool,
    /// Zebra dark-band duty cycle (`0.05..=0.95`, default `0.5`).
    pub zebra_thickness: f64,
    /// Number of evenly spaced isophote bands (`1..=64`, default `8`).
    pub isophote_count: usize,
    /// Positive draft angle threshold in degrees (`0.0..=89.0`, default `1.0`).
    pub draft_pos_deg: f64,
    /// Negative draft angle threshold in degrees (`-89.0..=0.0`, default `-1.0`).
    pub draft_neg_deg: f64,
    /// Curvature Color Scale (CCS) multiplier (`0.01..=100.0`, default `1.0`).
    pub curvature_scale: f64,
    /// Quantize continuous curvature hue ramp into 12 flat bands (default `false`).
    pub use_bands: bool,
}

impl Default for DiagnosticShaderParams {
    fn default() -> Self {
        Self {
            zebra_repeats: 1.0,
            zebra_horizontal: true,
            zebra_thickness: 0.5,
            isophote_count: 8,
            draft_pos_deg: 1.0,
            draft_neg_deg: -1.0,
            curvature_scale: 1.0,
            use_bands: false,
        }
    }
}

impl DiagnosticShaderParams {
    /// Return a finite, range-clamped copy suitable for viewport diagnostic evaluation.
    ///
    /// Example: `let clamped = DiagnosticShaderParams { zebra_repeats: -1.0, ..Default::default() }.sanitized();`
    pub fn sanitized(self) -> Self {
        let def = Self::default();
        let finite = |v: f64, fallback: f64, lo: f64, hi: f64| {
            if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                fallback
            }
        };
        Self {
            zebra_repeats: finite(self.zebra_repeats, def.zebra_repeats, 0.1, 20.0),
            zebra_horizontal: self.zebra_horizontal,
            zebra_thickness: finite(self.zebra_thickness, def.zebra_thickness, 0.05, 0.95),
            isophote_count: self.isophote_count.clamp(1, 64),
            draft_pos_deg: finite(self.draft_pos_deg, def.draft_pos_deg, 0.0, 89.0),
            draft_neg_deg: finite(self.draft_neg_deg, def.draft_neg_deg, -89.0, 0.0),
            curvature_scale: finite(self.curvature_scale, def.curvature_scale, 0.01, 100.0),
            use_bands: self.use_bands,
        }
    }
}

/// Curated diagnostic shading preset shelf on Inspect > Analysis (#4255, #4261).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum GuiDiagnosticShaderPreset {
    FineZebra,
    CoarseZebra,
    HorizontalZebra,
    VerticalZebra,
    DraftPlusMinus1,
    DraftPlusMinus3,
    GaussianCurvature,
    MeanCurvature,
}

impl GuiDiagnosticShaderPreset {
    /// Ordered preset gallery exposed in the Inspect > Analysis Diagnostic Shading flyout.
    pub const ALL: [Self; 8] = [
        Self::FineZebra,
        Self::CoarseZebra,
        Self::HorizontalZebra,
        Self::VerticalZebra,
        Self::DraftPlusMinus1,
        Self::DraftPlusMinus3,
        Self::GaussianCurvature,
        Self::MeanCurvature,
    ];

    /// Visible menu label for this preset.
    ///
    /// Example: `assert_eq!(GuiDiagnosticShaderPreset::FineZebra.label(), "Fine Zebra");`
    pub fn label(self) -> &'static str {
        match self {
            Self::FineZebra => "Fine Zebra",
            Self::CoarseZebra => "Coarse Zebra",
            Self::HorizontalZebra => "Horizontal Zebra",
            Self::VerticalZebra => "Vertical Zebra",
            Self::DraftPlusMinus1 => "Draft ±1°",
            Self::DraftPlusMinus3 => "Draft ±3°",
            Self::GaussianCurvature => "Gaussian Curvature (Continuous)",
            Self::MeanCurvature => "Mean Curvature (Banded)",
        }
    }

    /// Diagnostic shader mode activated by this preset.
    pub fn mode(self) -> GuiDiagnosticShaderMode {
        match self {
            Self::FineZebra | Self::CoarseZebra | Self::HorizontalZebra | Self::VerticalZebra => {
                GuiDiagnosticShaderMode::Zebra
            }
            Self::DraftPlusMinus1 | Self::DraftPlusMinus3 => GuiDiagnosticShaderMode::DraftAngle,
            Self::GaussianCurvature => GuiDiagnosticShaderMode::GaussianCurvature,
            Self::MeanCurvature => GuiDiagnosticShaderMode::MeanCurvature,
        }
    }

    /// Apply this preset's calibrated overrides onto `base` parameters.
    ///
    /// Example: `let params = GuiDiagnosticShaderPreset::VerticalZebra.apply(DiagnosticShaderParams::default());`
    pub fn apply(self, mut base: DiagnosticShaderParams) -> DiagnosticShaderParams {
        match self {
            Self::FineZebra => {
                base.zebra_repeats = 2.0;
                base.zebra_thickness = 0.5;
            }
            Self::CoarseZebra => {
                base.zebra_repeats = 0.5;
                base.zebra_thickness = 0.5;
            }
            Self::HorizontalZebra => {
                base.zebra_horizontal = true;
            }
            Self::VerticalZebra => {
                base.zebra_horizontal = false;
            }
            Self::DraftPlusMinus1 => {
                base.draft_pos_deg = 1.0;
                base.draft_neg_deg = -1.0;
            }
            Self::DraftPlusMinus3 => {
                base.draft_pos_deg = 3.0;
                base.draft_neg_deg = -3.0;
            }
            Self::GaussianCurvature => {
                base.curvature_scale = 1.0;
                base.use_bands = false;
            }
            Self::MeanCurvature => {
                base.curvature_scale = 1.0;
                base.use_bands = true;
            }
        }
        base.sanitized()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostic_shader_params_defaults_and_sanitization() {
        let def = DiagnosticShaderParams::default();
        assert_eq!(def.zebra_repeats, 1.0);
        assert!(def.zebra_horizontal);
        assert_eq!(def.zebra_thickness, 0.5);
        assert_eq!(def.isophote_count, 8);
        assert_eq!(def.draft_pos_deg, 1.0);
        assert_eq!(def.draft_neg_deg, -1.0);
        assert_eq!(def.curvature_scale, 1.0);
        assert!(!def.use_bands);

        let clamped = DiagnosticShaderParams {
            zebra_repeats: f64::NAN,
            zebra_horizontal: false,
            zebra_thickness: 5.0,
            isophote_count: 0,
            draft_pos_deg: 120.0,
            draft_neg_deg: 4.0,
            curvature_scale: -3.0,
            use_bands: true,
        }
        .sanitized();
        assert_eq!(clamped.zebra_repeats, 1.0);
        assert!(!clamped.zebra_horizontal);
        assert_eq!(clamped.zebra_thickness, 0.95);
        assert_eq!(clamped.isophote_count, 1);
        assert_eq!(clamped.draft_pos_deg, 89.0);
        assert_eq!(clamped.draft_neg_deg, 0.0);
        assert_eq!(clamped.curvature_scale, 0.01);
        assert!(clamped.use_bands);
    }

    #[test]
    fn diagnostic_shader_presets_have_unique_labels_and_expected_overrides() {
        let labels: std::collections::BTreeSet<&str> = GuiDiagnosticShaderPreset::ALL
            .into_iter()
            .map(GuiDiagnosticShaderPreset::label)
            .collect();
        assert_eq!(labels.len(), 8);

        let fine = GuiDiagnosticShaderPreset::FineZebra.apply(DiagnosticShaderParams::default());
        assert_eq!(fine.zebra_repeats, 2.0);
        let vert = GuiDiagnosticShaderPreset::VerticalZebra.apply(fine);
        assert!(!vert.zebra_horizontal);
        let draft3 =
            GuiDiagnosticShaderPreset::DraftPlusMinus3.apply(DiagnosticShaderParams::default());
        assert_eq!(draft3.draft_pos_deg, 3.0);
        assert_eq!(draft3.draft_neg_deg, -3.0);
        assert_eq!(
            GuiDiagnosticShaderPreset::DraftPlusMinus3.mode(),
            GuiDiagnosticShaderMode::DraftAngle
        );
        let mean =
            GuiDiagnosticShaderPreset::MeanCurvature.apply(DiagnosticShaderParams::default());
        assert!(mean.use_bands);
        assert_eq!(
            GuiDiagnosticShaderPreset::MeanCurvature.mode(),
            GuiDiagnosticShaderMode::MeanCurvature
        );
    }
}
