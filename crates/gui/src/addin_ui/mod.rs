// SPDX-License-Identifier: GPL-2.0-only
//! Colors and layouts that the add-in graphics and the add-in panels share (#4261, #4411).

mod legend;
mod overlay_colors;

pub(crate) use legend::categorical_color;
pub use legend::{LegendCardLayout, layout_viewport_legend, sample_builtin_colormap};
pub use overlay_colors::overlay_role_rgba;

#[cfg(test)]
mod tests;
