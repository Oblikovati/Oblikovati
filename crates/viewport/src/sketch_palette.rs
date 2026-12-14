// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_model::theme::{Rgba, ThemeDefinition};
/// Application sketch colours stay independent of geometry and document history.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewportSketchPalette {
    pub(crate) geometry: Rgba,
    pub(crate) fully_constrained: Rgba,
    pub(crate) over_constrained: Rgba,
    pub(crate) construction: Rgba,
    pub(crate) projected: Rgba,
    pub(crate) preview: Rgba,
    pub(crate) selected: Rgba,
    pub(crate) candidate: Rgba,
    pub(crate) curvature: Rgba,
}
impl ViewportSketchPalette {
    /// Copy the same semantic tokens as Go's `sketchThemeColors`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_model::theme::ThemeDefinition;
    /// use oblikovati_viewport::ViewportSketchPalette;
    /// let theme = ThemeDefinition::dark().unwrap();
    /// let palette = ViewportSketchPalette::from_theme(&theme);
    /// assert!(palette.geometry().a > 0.0);
    /// ```
    pub fn from_theme(theme: &ThemeDefinition) -> Self {
        let light_bg = is_light_background(&theme.color(&oblikovati_api::types::TOKEN_VIEWPORT_BG));
        Self {
            geometry: theme.color(&oblikovati_api::types::TOKEN_SKETCH_GEOMETRY),
            fully_constrained: fully_constrained_color(light_bg),
            over_constrained: theme.color(&oblikovati_api::types::TOKEN_CHROME_DANGER),
            construction: construction_color(light_bg),
            projected: projected_color(light_bg),
            preview: theme.color(&oblikovati_api::types::TOKEN_SKETCH_PREVIEW),
            selected: theme.color(&oblikovati_api::types::TOKEN_SKETCH_SELECTED),
            candidate: theme.color(&oblikovati_api::types::TOKEN_SKETCH_CANDIDATE),
            // Keep curvature combs green and distinct from sketch curves even when
            // TOKEN_DIMENSION_SKETCH matches the purple identity sketch geometry color.
            curvature: curvature_color(light_bg),
        }
    }

    /// Colour for under-constrained sketch geometry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_model::theme::ThemeDefinition;
    /// use oblikovati_viewport::ViewportSketchPalette;
    /// let palette = ViewportSketchPalette::from_theme(&ThemeDefinition::dark().unwrap());
    /// assert!(palette.geometry().a > 0.0);
    /// ```
    pub fn geometry(&self) -> &Rgba {
        &self.geometry
    }

    /// Colour for fully constrained sketch geometry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_model::theme::ThemeDefinition;
    /// use oblikovati_viewport::ViewportSketchPalette;
    /// let palette = ViewportSketchPalette::from_theme(&ThemeDefinition::dark().unwrap());
    /// assert!(palette.fully_constrained().g > 0.0);
    /// ```
    pub fn fully_constrained(&self) -> &Rgba {
        &self.fully_constrained
    }

    /// Colour for over-constrained or conflicting sketch geometry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_model::theme::ThemeDefinition;
    /// use oblikovati_viewport::ViewportSketchPalette;
    /// let palette = ViewportSketchPalette::from_theme(&ThemeDefinition::dark().unwrap());
    /// assert!(palette.over_constrained().a > 0.0);
    /// ```
    pub fn over_constrained(&self) -> &Rgba {
        &self.over_constrained
    }

    /// Colour for construction sketch geometry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_model::theme::ThemeDefinition;
    /// use oblikovati_viewport::ViewportSketchPalette;
    /// let palette = ViewportSketchPalette::from_theme(&ThemeDefinition::dark().unwrap());
    /// assert!(palette.construction().b > 0.0);
    /// ```
    pub fn construction(&self) -> &Rgba {
        &self.construction
    }

    /// Colour for projected sketch geometry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_model::theme::ThemeDefinition;
    /// use oblikovati_viewport::ViewportSketchPalette;
    /// let palette = ViewportSketchPalette::from_theme(&ThemeDefinition::dark().unwrap());
    /// assert!(palette.projected().a > 0.0);
    /// ```
    pub fn projected(&self) -> &Rgba {
        &self.projected
    }
}

fn is_light_background(bg: &Rgba) -> bool {
    let lum = 0.2126 * f64::from(bg.r) + 0.7152 * f64::from(bg.g) + 0.0722 * f64::from(bg.b);
    lum > 0.35
}

fn fully_constrained_color(light_bg: bool) -> Rgba {
    if light_bg {
        Rgba {
            r: 0.02,
            g: 0.42,
            b: 0.16,
            a: 1.0,
        }
    } else {
        Rgba {
            r: 0.24,
            g: 0.85,
            b: 0.40,
            a: 1.0,
        }
    }
}

fn curvature_color(light_bg: bool) -> Rgba {
    fully_constrained_color(light_bg)
}

fn construction_color(light_bg: bool) -> Rgba {
    if light_bg {
        Rgba {
            r: 0.05,
            g: 0.44,
            b: 0.62,
            a: 1.0,
        }
    } else {
        Rgba {
            r: 0.22,
            g: 0.76,
            b: 0.92,
            a: 1.0,
        }
    }
}

fn projected_color(light_bg: bool) -> Rgba {
    if light_bg {
        Rgba {
            r: 0.52,
            g: 0.14,
            b: 0.72,
            a: 1.0,
        }
    } else {
        Rgba {
            r: 0.80,
            g: 0.42,
            b: 0.96,
            a: 1.0,
        }
    }
}

#[cfg(test)]
#[path = "sketch_palette_tests.rs"]
mod tests;
