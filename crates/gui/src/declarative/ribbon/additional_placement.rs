// SPDX-License-Identifier: GPL-2.0-only
//! The additional commands do not cover the panel of the command that runs (#4429).

/// The left, top corner and the right, bottom corner of the panel of the command.
pub(crate) type PanelBounds = Option<[[f32; 2]; 2]>;

/// The left side of an area: where it wants to be, or beside the panel that it would cover.
pub(crate) fn beside_command_panel(
    [x, y]: [f32; 2],
    [width, height]: [f32; 2],
    right: f32,
    panel: PanelBounds,
) -> f32 {
    let Some([from, to]) = panel else {
        return x;
    };
    let covers = x < to[0] && x + width > from[0] && y < to[1] && y + height > from[1];
    if !covers {
        return x;
    }
    if to[0] + width <= right {
        return to[0];
    }
    if from[0] >= width { from[0] - width } else { x }
}

#[cfg(test)]
#[path = "additional_placement_tests.rs"]
mod tests;
