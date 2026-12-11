// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_api::types::{
    Rgba, TOKEN_CHROME_DANGER, TOKEN_SKETCH_CANDIDATE, TOKEN_SKETCH_GEOMETRY, TOKEN_SKETCH_PREVIEW,
    TOKEN_SKETCH_SELECTED, TOKEN_VIEWPORT_BG, ThemeToken,
};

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
    /// Copy semantic sketch tokens via `lookup`; example: `ViewportSketchPalette::from_tokens(|t| theme.color(t))`.
    pub fn from_tokens(lookup: impl Fn(&ThemeToken) -> Rgba) -> Self {
        let light_bg = is_light_background(&lookup(&TOKEN_VIEWPORT_BG));
        Self {
            geometry: lookup(&TOKEN_SKETCH_GEOMETRY),
            fully_constrained: fully_constrained_color(light_bg),
            over_constrained: lookup(&TOKEN_CHROME_DANGER),
            construction: construction_color(light_bg),
            projected: projected_color(light_bg),
            preview: lookup(&TOKEN_SKETCH_PREVIEW),
            selected: lookup(&TOKEN_SKETCH_SELECTED),
            candidate: lookup(&TOKEN_SKETCH_CANDIDATE),
            curvature: curvature_color(light_bg),
        }
    }

    /// Default dark identity sketch palette matching `dark-identity.xml`.
    pub fn dark_default() -> Self {
        Self::from_tokens(dark_identity_token)
    }

    /// Colour for under-constrained sketch geometry.
    pub fn geometry(&self) -> &Rgba {
        &self.geometry
    }
    /// Colour for fully constrained sketch geometry.
    pub fn fully_constrained(&self) -> &Rgba {
        &self.fully_constrained
    }
    /// Colour for over-constrained or conflicting sketch geometry.
    pub fn over_constrained(&self) -> &Rgba {
        &self.over_constrained
    }
    /// Colour for construction sketch geometry.
    pub fn construction(&self) -> &Rgba {
        &self.construction
    }
    /// Colour for projected sketch geometry.
    pub fn projected(&self) -> &Rgba {
        &self.projected
    }
}

fn rgb_u8(r: u8, g: u8, b: u8) -> Rgba {
    Rgba {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: 1.0,
    }
}

fn dark_identity_token(token: &ThemeToken) -> Rgba {
    if *token == TOKEN_VIEWPORT_BG {
        rgb_u8(0x14, 0x16, 0x1b)
    } else if *token == TOKEN_SKETCH_GEOMETRY {
        rgb_u8(0x9b, 0x8c, 0xff)
    } else if *token == TOKEN_CHROME_DANGER {
        rgb_u8(0xf4, 0x3f, 0x5e)
    } else if *token == TOKEN_SKETCH_PREVIEW {
        rgb_u8(0x14, 0xb8, 0xa6)
    } else if *token == TOKEN_SKETCH_SELECTED || *token == TOKEN_SKETCH_CANDIDATE {
        rgb_u8(0x2d, 0xd4, 0xbf)
    } else {
        rgb_u8(0xff, 0xff, 0xff)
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
mod tests {
    use super::*;
    use oblikovati_model::theme::ThemeDefinition;

    #[test]
    fn palettes_copy_exact_go_tokens_and_ignore_unrelated_chrome_edits() {
        for theme in [
            ThemeDefinition::dark().unwrap(),
            ThemeDefinition::light().unwrap(),
        ] {
            let palette = ViewportSketchPalette::from_tokens(|t| theme.color(t));
            assert_eq!(palette.geometry, theme.color(&TOKEN_SKETCH_GEOMETRY));
            assert_eq!(palette.preview, theme.color(&TOKEN_SKETCH_PREVIEW));
            assert_eq!(palette.selected, theme.color(&TOKEN_SKETCH_SELECTED));
            assert_eq!(palette.candidate, theme.color(&TOKEN_SKETCH_CANDIDATE));
            assert!(
                palette.curvature.g > palette.curvature.r.max(palette.curvature.b) + 0.15,
                "expected green curvature comb color, got {:?}",
                palette.curvature
            );
            let mut custom = theme.duplicate("Workshop").unwrap();
            custom
                .set_color(
                    &oblikovati_api::types::TOKEN_CHROME_ACCENT,
                    Rgba {
                        r: 1.,
                        g: 0.,
                        b: 0.,
                        a: 0.5,
                    },
                )
                .unwrap();
            assert_eq!(
                ViewportSketchPalette::from_tokens(|t| custom.color(t)),
                palette
            );
        }
        let dark = ThemeDefinition::dark().unwrap();
        assert_eq!(
            ViewportSketchPalette::dark_default(),
            ViewportSketchPalette::from_tokens(|t| dark.color(t))
        );
    }
}
