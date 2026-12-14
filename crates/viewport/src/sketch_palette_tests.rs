// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for viewport sketch color palettes.

use super::*;

#[test]
fn palettes_copy_exact_go_tokens_and_ignore_unrelated_chrome_edits() {
    let dark_theme = ThemeDefinition::dark().unwrap();
    let light_theme = ThemeDefinition::light().unwrap();
    let dark = ViewportSketchPalette::from_theme(&dark_theme);
    let light = ViewportSketchPalette::from_theme(&light_theme);

    for (theme, palette) in [(&dark_theme, &dark), (&light_theme, &light)] {
        assert_eq!(
            palette.geometry(),
            &theme.color(&oblikovati_api::types::TOKEN_SKETCH_GEOMETRY)
        );
        assert_eq!(
            palette.over_constrained(),
            &theme.color(&oblikovati_api::types::TOKEN_CHROME_DANGER)
        );
        assert_eq!(
            palette.preview,
            theme.color(&oblikovati_api::types::TOKEN_SKETCH_PREVIEW)
        );
        assert_eq!(
            palette.selected,
            theme.color(&oblikovati_api::types::TOKEN_SKETCH_SELECTED)
        );
        assert_eq!(
            palette.candidate,
            theme.color(&oblikovati_api::types::TOKEN_SKETCH_CANDIDATE)
        );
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
        assert_eq!(ViewportSketchPalette::from_theme(&custom), *palette);
    }

    assert_ne!(light.fully_constrained(), dark.fully_constrained());
    assert_ne!(light.construction(), dark.construction());
    assert_ne!(light.projected(), dark.projected());
}
