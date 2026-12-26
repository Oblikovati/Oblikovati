// SPDX-License-Identifier: GPL-2.0-only
//! Colors and layouts that the add-in graphics and the add-in panels share (#4261, #4411).

mod legend;

pub(crate) use legend::categorical_color;
pub use legend::{LegendCardLayout, layout_viewport_legend, sample_builtin_colormap};

#[cfg(test)]
mod tests;
