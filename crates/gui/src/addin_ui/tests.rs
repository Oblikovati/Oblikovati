// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the colormaps, the overlay colors, and the legend layout.

use super::*;
use oblikovati_api::{
    types::{
        COLORMAP_CATEGORICAL, COLORMAP_CIVIDIS, COLORMAP_COOL_WARM, COLORMAP_PLASMA,
        COLORMAP_TURBO, COLORMAP_VIRIDIS, LEGEND_LOWER_RIGHT, LEGEND_UPPER_LEFT, OVERLAY_ROLE_LOAD,
        OVERLAY_ROLE_SUPPORT, THEME_DARK, THEME_LIGHT,
    },
    wire::ViewportLegendSpec,
};

#[test]
fn each_colormap_and_overlay_role_has_a_color() {
    for name in [
        COLORMAP_VIRIDIS,
        COLORMAP_CIVIDIS,
        COLORMAP_PLASMA,
        COLORMAP_COOL_WARM,
        COLORMAP_TURBO,
        COLORMAP_CATEGORICAL,
    ] {
        assert!(sample_builtin_colormap(name, 0.5).is_some(), "{name}");
    }
    assert_ne!(
        overlay_role_rgba(&OVERLAY_ROLE_SUPPORT, THEME_DARK),
        overlay_role_rgba(&OVERLAY_ROLE_SUPPORT, THEME_LIGHT)
    );
    assert!(overlay_role_rgba(&OVERLAY_ROLE_LOAD, THEME_DARK).is_some());
    assert_eq!(categorical_color(0), categorical_color(6));
    assert_ne!(categorical_color(0), categorical_color(1));
}

#[test]
fn a_legend_has_its_corner_and_decades_as_ticks() {
    let stress = ViewportLegendSpec {
        mapper_name: COLORMAP_VIRIDIS.into(),
        min: 1.0,
        max: 1000.0,
        tick_count: 4,
        log_scale: true,
        placement: LEGEND_LOWER_RIGHT,
        ..Default::default()
    };
    let heat = ViewportLegendSpec {
        placement: LEGEND_UPPER_LEFT,
        log_scale: false,
        ..stress.clone()
    };
    let view = [1280.0, 720.0];
    let [right, left] = [&stress, &heat].map(|one| layout_viewport_legend(one, view, 0));
    assert_eq!(right.ticks.len(), 4);
    assert!((right.ticks[1] - 10.0).abs() < 1e-6);
    assert!(left.x < right.x && left.y < right.y);
}
