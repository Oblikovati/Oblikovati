// SPDX-License-Identifier: GPL-2.0-only
//! The color of each vertex: explicit colors, then scalars through a color mapper, then one color.

use oblikovati_api::{
    types::{
        COLORMAP_CATEGORICAL, COLORMAP_CIVIDIS, COLORMAP_COOL_WARM, COLORMAP_PLASMA,
        COLORMAP_TURBO, COLORMAP_VIRIDIS, GRAPHICS_COLOR_OVERALL, GRAPHICS_COLOR_PER_ITEM,
        OverlayColorRole, ThemeToken,
    },
    wire::{GraphicsColorMapper, GraphicsNode, GraphicsPrimitive, ViewportLegendSpec},
};
use std::collections::BTreeMap;

/// The color maps that each host has.
const BUILTIN_COLORMAPS: [&str; 6] = [
    COLORMAP_VIRIDIS,
    COLORMAP_CIVIDIS,
    COLORMAP_PLASMA,
    COLORMAP_COOL_WARM,
    COLORMAP_TURBO,
    COLORMAP_CATEGORICAL,
];
const WHITE: [f32; 4] = [1.0; 4];

pub(super) fn is_builtin(name: &str) -> bool {
    BUILTIN_COLORMAPS.contains(&name)
}

/// The colors that only the window knows, because they follow its theme.
pub trait GraphicsColors {
    /// The color of a theme token.
    fn token(&self, token: &ThemeToken) -> Option<[f32; 4]>;
    /// The color of an overlay role, such as a load or a support.
    fn role(&self, role: &OverlayColorRole) -> Option<[f32; 4]>;
    /// The color of a built-in color map at a position from 0 to 1.
    fn colormap(&self, name: &str, at: f32) -> Option<[f32; 4]>;
}

/// A pick needs only the shapes.
pub(super) struct Uncolored;
impl GraphicsColors for Uncolored {
    fn token(&self, _: &ThemeToken) -> Option<[f32; 4]> {
        None
    }
    fn role(&self, _: &OverlayColorRole) -> Option<[f32; 4]> {
        None
    }
    fn colormap(&self, _: &str, _: f32) -> Option<[f32; 4]> {
        None
    }
}

pub(super) fn check_mapper(mapper: &GraphicsColorMapper) -> Result<(), String> {
    let values = mapper.values.as_deref().unwrap_or_default();
    let colors = mapper.colors.as_deref().unwrap_or_default();
    if values.len() < 2 || colors.len() != values.len() * 4 {
        return Err(format!(
            "color mapper with {} values and {} color cells: expected 2 or more values and 4 cells for each",
            values.len(),
            colors.len()
        ));
    }
    if !values.is_sorted() || values.iter().any(|value| !value.is_finite()) {
        return Err(format!(
            "color mapper values {values:?}: expected finite values in ascending order"
        ));
    }
    match colors.iter().find(|cell| !(0.0..=1.0).contains(*cell)) {
        Some(cell) => Err(format!("color mapper cell {cell}: expected 0 to 1")),
        None => Ok(()),
    }
}

/// How the colors of one group are found.
pub(super) struct ColorSource<'a> {
    pub(super) client: &'a str,
    pub(super) mappers: &'a BTreeMap<String, GraphicsColorMapper>,
    pub(super) legends: &'a [ViewportLegendSpec],
    pub(super) palette: &'a dyn GraphicsColors,
}

/// The colors of one primitive.
pub(super) enum PrimitiveColors {
    One([f32; 4]),
    Items(Vec<[f32; 4]>),
    Vertices(Vec<[f32; 4]>),
}

impl PrimitiveColors {
    pub(super) fn at(&self, item: usize, vertex: usize) -> [f32; 4] {
        match self {
            Self::One(color) => *color,
            Self::Items(colors) => colors[item],
            Self::Vertices(colors) => colors[vertex],
        }
    }
}

impl ColorSource<'_> {
    pub(super) fn of(&self, node: &GraphicsNode, primitive: &GraphicsPrimitive) -> PrimitiveColors {
        let opacity = [primitive.opacity, node.opacity];
        let opacity = opacity.into_iter().find(|value| *value > 0.0);
        let seen = |[r, g, b, a]: [f32; 4]| [r, g, b, opacity.unwrap_or(a)];
        let all = |colors: Vec<[f32; 4]>| colors.into_iter().map(seen).collect();
        let binding = primitive.color_binding.as_str();
        if binding == GRAPHICS_COLOR_OVERALL.0 {
            return PrimitiveColors::One(seen(self.overall(primitive)));
        }
        let own = quads(primitive.colors.as_deref().unwrap_or_default());
        if own.is_empty() {
            let mapped = self.mapped(primitive).map(all);
            let one = || PrimitiveColors::One(seen(self.overall(primitive)));
            return mapped.map_or_else(one, PrimitiveColors::Vertices);
        }
        if binding == GRAPHICS_COLOR_PER_ITEM.0 {
            return PrimitiveColors::Items(all(own));
        }
        PrimitiveColors::Vertices(all(own))
    }

    /// A token and a role follow the theme, thus they win over the fixed color.
    fn overall(&self, primitive: &GraphicsPrimitive) -> [f32; 4] {
        let first =
            |cells: &Option<Vec<f32>>| quads(cells.as_deref().unwrap_or_default()).first().copied();
        let token = self.palette.token(&primitive.color_token);
        token
            .or_else(|| self.palette.role(&primitive.color_role))
            .or_else(|| first(&primitive.color))
            .or_else(|| first(&primitive.colors))
            .unwrap_or(WHITE)
    }

    fn mapped(&self, primitive: &GraphicsPrimitive) -> Option<Vec<[f32; 4]>> {
        let scalars = primitive.scalars.as_deref().filter(|all| !all.is_empty())?;
        let name = primitive.mapper_name.as_str();
        let mapper = primitive.color_mapper.as_deref();
        if let Some(mapper) = mapper.or_else(|| self.mappers.get(name)) {
            return scalars.iter().map(|value| sample(mapper, *value)).collect();
        }
        let range = self.builtin_range(name, scalars);
        let at = |value: &f64| self.palette.colormap(name, range.position(*value));
        scalars.iter().map(at).collect()
    }

    /// A built-in map has no values of its own. The legend of the client with the same map gives
    /// the range, so that the view and the legend agree; without one the scalars give it.
    fn builtin_range(&self, name: &str, scalars: &[f64]) -> ScalarRange {
        let own = |legend: &&ViewportLegendSpec| {
            legend.mapper_name == name && [self.client, ""].contains(&legend.client_id.as_str())
        };
        if let Some(legend) = self.legends.iter().find(own) {
            return ScalarRange::of(legend);
        }
        ScalarRange {
            min: scalars.iter().copied().fold(f64::INFINITY, f64::min),
            max: scalars.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            log: false,
        }
    }
}

/// The colors of the bar of a legend from its least to its greatest value.
pub(super) fn bar_colors(
    legend: &ViewportLegendSpec,
    mappers: &BTreeMap<String, GraphicsColorMapper>,
    palette: &dyn GraphicsColors,
    count: usize,
) -> Vec<[f32; 4]> {
    let range = ScalarRange::of(legend);
    let own = legend.mapper.as_deref();
    let mapper = own.or_else(|| mappers.get(&legend.mapper_name));
    let color = |step: usize| {
        let part = step as f64 / count.saturating_sub(1).max(1) as f64;
        match mapper {
            Some(mapper) => sample(mapper, range.value(part)),
            None => palette.colormap(&legend.mapper_name, part as f32),
        }
    };
    (0..count).filter_map(color).collect()
}

struct ScalarRange {
    min: f64,
    max: f64,
    log: bool,
}

impl ScalarRange {
    fn of(legend: &ViewportLegendSpec) -> Self {
        Self {
            min: legend.min,
            max: legend.max,
            log: legend.log_scale,
        }
    }

    /// The value at a part of the range; the opposite of [`Self::position`].
    fn value(&self, part: f64) -> f64 {
        if self.log {
            return self.min * (self.max / self.min).powf(part);
        }
        self.min + (self.max - self.min) * part
    }

    fn position(&self, value: f64) -> f32 {
        let scale = |x: f64| if self.log { x.log10() } else { x };
        let inside = value.clamp(self.min, self.max);
        let span = scale(self.max) - scale(self.min);
        if span > 0.0 {
            return ((scale(inside) - scale(self.min)) / span) as f32;
        }
        0.0
    }
}

fn quads(cells: &[f32]) -> Vec<[f32; 4]> {
    cells.as_chunks::<4>().0.to_vec()
}

/// Linear between two values, and the end color outside the values.
fn sample(mapper: &GraphicsColorMapper, value: f64) -> Option<[f32; 4]> {
    let values = mapper.values.as_deref()?;
    let colors = quads(mapper.colors.as_deref()?);
    let above = values.partition_point(|stop| *stop <= value);
    if above == 0 || above == values.len() {
        return colors.get(above.saturating_sub(1)).copied();
    }
    let (low, high) = (values[above - 1], values[above]);
    let part = ((value - low) / (high - low)) as f32;
    let (from, to) = (colors.get(above - 1)?, colors.get(above)?);
    Some(std::array::from_fn(|cell| {
        from[cell] + (to[cell] - from[cell]) * part
    }))
}
