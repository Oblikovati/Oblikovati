// SPDX-License-Identifier: GPL-2.0-only
//! The palette copies the sketch tokens of the theme and nothing else.
use super::*;
use std::collections::BTreeMap;

#[test]
fn palettes_copy_exact_tokens_and_ignore_unrelated_chrome_edits() {
    let mut tokens = BTreeMap::from([
        (
            TOKEN_VIEWPORT_BG.0.as_ref(),
            Rgba {
                r: 0.1,
                g: 0.1,
                b: 0.12,
                a: 1.0,
            },
        ),
        (
            TOKEN_SKETCH_GEOMETRY.0.as_ref(),
            Rgba {
                r: 0.4,
                g: 0.7,
                b: 1.0,
                a: 1.0,
            },
        ),
        (
            TOKEN_CHROME_DANGER.0.as_ref(),
            Rgba {
                r: 0.95,
                g: 0.25,
                b: 0.25,
                a: 1.0,
            },
        ),
        (
            TOKEN_SKETCH_PREVIEW.0.as_ref(),
            Rgba {
                r: 0.9,
                g: 0.6,
                b: 0.2,
                a: 0.8,
            },
        ),
        (
            TOKEN_SKETCH_SELECTED.0.as_ref(),
            Rgba {
                r: 0.1,
                g: 0.5,
                b: 0.9,
                a: 1.0,
            },
        ),
        (
            TOKEN_SKETCH_CANDIDATE.0.as_ref(),
            Rgba {
                r: 1.0,
                g: 0.8,
                b: 0.1,
                a: 1.0,
            },
        ),
    ]);
    let palette = SketchOverlayPalette::from_tokens(|token| tokens[token.0.as_ref()].clone());
    assert_eq!(palette.geometry, tokens[TOKEN_SKETCH_GEOMETRY.0.as_ref()]);
    assert_eq!(palette.preview, tokens[TOKEN_SKETCH_PREVIEW.0.as_ref()]);
    assert_eq!(palette.selected, tokens[TOKEN_SKETCH_SELECTED.0.as_ref()]);
    assert_eq!(palette.candidate, tokens[TOKEN_SKETCH_CANDIDATE.0.as_ref()]);
    assert!(
        palette.curvature.g > palette.curvature.r.max(palette.curvature.b) + 0.15,
        "expected green curvature comb color, got {:?}",
        palette.curvature
    );
    tokens.insert(
        oblikovati_api::types::TOKEN_CHROME_ACCENT.0.as_ref(),
        Rgba {
            r: 1.,
            g: 0.,
            b: 0.,
            a: 0.5,
        },
    );
    assert_eq!(
        SketchOverlayPalette::from_tokens(|token| tokens[token.0.as_ref()].clone()),
        palette
    );
    let dark = SketchOverlayPalette::dark_default();
    assert!(dark.curvature.g > dark.curvature.r.max(dark.curvature.b) + 0.15);
}
