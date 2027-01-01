// SPDX-License-Identifier: GPL-2.0-only
//! Selection of the sketch stroke colours from the active theme.
use crate::SketchOverlayPalette;
use oblikovati_api::types::{
    Rgba, TOKEN_CHROME_DANGER, TOKEN_SKETCH_CANDIDATE, TOKEN_SKETCH_GEOMETRY, TOKEN_SKETCH_PREVIEW,
    TOKEN_SKETCH_SELECTED, TOKEN_VIEWPORT_BG, ThemeToken,
};

impl SketchOverlayPalette {
    /// Copy semantic sketch tokens via `lookup`; example: `SketchOverlayPalette::from_tokens(|t| theme.color(t))`.
    ///
    /// The colours stay independent of the geometry and of the document history.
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

/// White tells that a curve cannot move (fix-07, fix-10, and the 3D scenarios of Fix). White is
/// invisible on a light background, thus a light theme keeps the dark green.
fn fully_constrained_color(light_bg: bool) -> Rgba {
    match light_bg {
        true => curvature_color(true),
        false => rgb_u8(0xff, 0xff, 0xff),
    }
}

fn curvature_color(light_bg: bool) -> Rgba {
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

/// Yellow tells that a curve follows its source. After Break Link the curve has the color of the
/// other geometry again (project-geometry-09).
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
            r: 1.0,
            g: 1.0,
            b: 0.0,
            a: 1.0,
        }
    }
}

#[cfg(test)]
#[path = "sketch_palette_tests.rs"]
mod tests;
