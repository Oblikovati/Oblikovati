// SPDX-License-Identifier: GPL-2.0-only
//! The palette copies the sketch tokens of the theme and nothing else.
use super::*;
use oblikovati_api::types::{TOKEN_DIMENSION_DRIVEN, TOKEN_DIMENSION_DRIVING, TOKEN_PLANE_HOVER};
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

#[test]
fn a_fully_constrained_curve_is_white_on_a_dark_theme_and_dark_on_a_light_one() {
    let background = |level: f32| {
        SketchOverlayPalette::from_tokens(|_| Rgba {
            r: level,
            g: level,
            b: level,
            a: 1.0,
        })
    };
    let fixed = background(0.1).fully_constrained;
    assert_eq!([fixed.r, fixed.g, fixed.b], [1.0; 3]);
    assert!(!is_light_background(&background(0.9).fully_constrained));
}

fn largest_difference(one: &Rgba, other: &Rgba) -> f32 {
    let channels = [one.r - other.r, one.g - other.g, one.b - other.b];
    channels.into_iter().map(f32::abs).fold(0.0, f32::max)
}

#[test]
fn a_projected_curve_is_yellow_and_different_from_each_other_color_on_a_dark_theme() {
    const VISIBLE: f32 = 0.25;
    let library = crate::ThemeLibrary::new(Vec::new(), "").expect("the built-in themes");
    let is_dark =
        |theme: &&crate::ThemeDefinition| !is_light_background(&theme.color(&TOKEN_VIEWPORT_BG));
    let dark: Vec<_> = library.themes().iter().filter(is_dark).collect();
    assert!(
        dark.len() >= 2,
        "expected the dark and the high-contrast theme"
    );
    for theme in dark {
        let palette = SketchOverlayPalette::from_tokens(|token| theme.color(token));
        let yellow = &palette.projected;
        assert_eq!([yellow.r, yellow.g, yellow.b], [1.0, 1.0, 0.0]);
        let others = [
            ("geometry", palette.geometry.clone()),
            ("fully constrained", palette.fully_constrained.clone()),
            ("over-constrained", palette.over_constrained.clone()),
            ("construction", palette.construction.clone()),
            ("preview", palette.preview.clone()),
            ("selected", palette.selected.clone()),
            ("candidate", palette.candidate.clone()),
            ("driven dimension", theme.color(&TOKEN_DIMENSION_DRIVEN)),
            ("driving dimension", theme.color(&TOKEN_DIMENSION_DRIVING)),
            ("plane under the pointer", theme.color(&TOKEN_PLANE_HOVER)),
        ];
        for (name, other) in others {
            let difference = largest_difference(yellow, &other);
            assert!(difference >= VISIBLE, "{} {name}: {other:?}", theme.name());
        }
    }
}
