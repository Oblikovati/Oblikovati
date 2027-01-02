// SPDX-License-Identifier: GPL-2.0-only
//! Built-in perceptual colormap LUTs and 2D screen-space `ViewportLegendSpec` HUD layout (#4261).

use oblikovati_api::{
    types::{
        COLORMAP_CATEGORICAL, COLORMAP_CIVIDIS, COLORMAP_COOL_WARM, COLORMAP_PLASMA,
        COLORMAP_TURBO, COLORMAP_VIRIDIS, LEGEND_LOWER_RIGHT, LEGEND_UPPER_LEFT,
    },
    wire::ViewportLegendSpec,
};

/// Computed 2D screen-space placement and tick labels for a viewport scalar colorbar card.
#[derive(Clone, Debug, PartialEq)]
pub struct LegendCardLayout {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub ticks: Vec<f64>,
}

const CARD_WIDTH: f32 = 168.0;
const CARD_HEIGHT: f32 = 204.0;
const SAFE_MARGIN_RIGHT: f32 = 64.0;
const SAFE_MARGIN_BOTTOM: f32 = 44.0;
const SAFE_MARGIN_LEFT: f32 = 16.0;
const SAFE_MARGIN_TOP: f32 = 16.0;

const VIRIDIS_STOPS: [[f32; 3]; 5] = [
    [0.267, 0.005, 0.329],
    [0.230, 0.322, 0.546],
    [0.128, 0.567, 0.551],
    [0.369, 0.789, 0.383],
    [0.993, 0.906, 0.144],
];

const CIVIDIS_STOPS: [[f32; 3]; 5] = [
    [0.000, 0.135, 0.305],
    [0.256, 0.304, 0.422],
    [0.488, 0.489, 0.471],
    [0.738, 0.684, 0.433],
    [0.996, 0.910, 0.220],
];

const PLASMA_STOPS: [[f32; 3]; 5] = [
    [0.050, 0.030, 0.528],
    [0.494, 0.012, 0.658],
    [0.798, 0.280, 0.470],
    [0.973, 0.586, 0.254],
    [0.940, 0.975, 0.131],
];

const COOLWARM_STOPS: [[f32; 3]; 5] = [
    [0.230, 0.299, 0.754],
    [0.552, 0.690, 0.996],
    [0.865, 0.865, 0.865],
    [0.958, 0.602, 0.480],
    [0.706, 0.016, 0.150],
];

const TURBO_STOPS: [[f32; 3]; 5] = [
    [0.190, 0.072, 0.232],
    [0.159, 0.630, 0.945],
    [0.478, 0.953, 0.354],
    [0.985, 0.528, 0.138],
    [0.480, 0.016, 0.011],
];

const CATEGORICAL_STOPS: [[f32; 3]; 6] = [
    [0.122, 0.467, 0.706],
    [1.000, 0.498, 0.055],
    [0.173, 0.627, 0.173],
    [0.839, 0.153, 0.157],
    [0.580, 0.404, 0.741],
    [0.549, 0.337, 0.294],
];

/// The color of the series `index` in a chart. After the last color the first one comes again.
pub(crate) fn categorical_color(index: usize) -> [f32; 4] {
    let [r, g, b] = CATEGORICAL_STOPS[index % CATEGORICAL_STOPS.len()];
    [r, g, b, 1.]
}

/// Sample one of the six built-in perceptual colormaps at normalized `t` in `[0.0, 1.0]`.
/// Example: `let rgba = sample_builtin_colormap(COLORMAP_VIRIDIS, 0.5)?;`.
pub fn sample_builtin_colormap(name: &str, t: f32) -> Option<[f32; 4]> {
    let clamped = t.clamp(0.0, 1.0);
    if name == COLORMAP_CATEGORICAL {
        return Some(sample_categorical_colormap(clamped));
    }
    let stops = builtin_colormap_stops(name)?;
    Some(lerp_colormap_stops(stops, clamped))
}

fn sample_categorical_colormap(clamped: f32) -> [f32; 4] {
    let idx = ((clamped * CATEGORICAL_STOPS.len() as f32).floor() as usize)
        .min(CATEGORICAL_STOPS.len() - 1);
    let [r, g, b] = CATEGORICAL_STOPS[idx];
    [r, g, b, 1.0]
}

fn builtin_colormap_stops(name: &str) -> Option<&'static [[f32; 3]]> {
    match name {
        COLORMAP_VIRIDIS => Some(&VIRIDIS_STOPS),
        COLORMAP_CIVIDIS => Some(&CIVIDIS_STOPS),
        COLORMAP_PLASMA => Some(&PLASMA_STOPS),
        COLORMAP_COOL_WARM => Some(&COOLWARM_STOPS),
        COLORMAP_TURBO => Some(&TURBO_STOPS),
        _ => None,
    }
}

fn lerp_colormap_stops(stops: &[[f32; 3]], clamped: f32) -> [f32; 4] {
    let scaled = clamped * (stops.len() - 1) as f32;
    let lo = (scaled.floor() as usize).min(stops.len() - 1);
    let hi = (lo + 1).min(stops.len() - 1);
    let frac = scaled - lo as f32;
    let (a, b) = (stops[lo], stops[hi]);
    [
        a[0] + (b[0] - a[0]) * frac,
        a[1] + (b[1] - a[1]) * frac,
        a[2] + (b[2] - a[2]) * frac,
        1.0,
    ]
}

/// Compute a safe screen-space HUD card rect and tick sequence for `legend`.
/// Example: `let layout = layout_viewport_legend(&spec, [1280.0, 720.0], 0);`.
pub fn layout_viewport_legend(
    legend: &ViewportLegendSpec,
    viewport_size: [f32; 2],
    stack_index: usize,
) -> LegendCardLayout {
    let upper_left = legend.placement == LEGEND_UPPER_LEFT;
    let (x, y) = legend_card_origin(upper_left, viewport_size, stack_index);
    let tick_count = usize::try_from(legend.tick_count).unwrap_or(0);
    let tick_count = if tick_count < 2 { 5 } else { tick_count };
    let ticks = legend_ticks(legend.min, legend.max, tick_count, legend.log_scale);
    LegendCardLayout {
        id: legend.id.clone(),
        x,
        y,
        width: CARD_WIDTH,
        height: CARD_HEIGHT,
        ticks,
    }
}

fn legend_card_origin(upper_left: bool, viewport_size: [f32; 2], stack_index: usize) -> (f32, f32) {
    let offset = stack_index as f32 * (CARD_WIDTH + 12.0);
    if upper_left {
        return (SAFE_MARGIN_LEFT + offset, SAFE_MARGIN_TOP);
    }
    let _ = LEGEND_LOWER_RIGHT;
    let rx = (viewport_size[0] - SAFE_MARGIN_RIGHT - CARD_WIDTH - offset).max(SAFE_MARGIN_LEFT);
    let ry = (viewport_size[1] - SAFE_MARGIN_BOTTOM - CARD_HEIGHT).max(SAFE_MARGIN_TOP);
    (rx, ry)
}

fn legend_ticks(min: f64, max: f64, count: usize, log_scale: bool) -> Vec<f64> {
    let steps = (count - 1).max(1) as f64;
    if log_scale && min > 0.0 && max > min {
        let lo = min.log10();
        let hi = max.log10();
        return (0..count)
            .map(|i| 10_f64.powf(lo + (hi - lo) * (i as f64 / steps)))
            .collect();
    }
    (0..count)
        .map(|i| min + (max - min) * (i as f64 / steps))
        .collect()
}
