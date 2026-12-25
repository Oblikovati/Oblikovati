// SPDX-License-Identifier: GPL-2.0-only
//! The additional commands do not cover the panel of the command that runs (#4429).

/// The left, top corner and the right, bottom corner of the panel of the command.
pub(super) type PanelBounds = Option<[[f32; 2]; 2]>;

/// The left side of an area: where it wants to be, or beside the panel that it would cover.
pub(super) fn beside_command_panel(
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
mod tests {
    use super::beside_command_panel;

    #[test]
    fn an_area_goes_to_the_side_of_the_panel_that_has_room() {
        let place = |panel, right| beside_command_panel([300., 150.], [230., 400.], right, panel);
        let below = Some([[370., 160.], [680., 580.]]);
        assert_eq!(place(None, 1440.), 300.);
        assert_eq!(place(below, 1440.), 680.);
        assert_eq!(place(below, 800.), 140.);
        assert_eq!(place(Some([[100., 160.], [680., 580.]]), 800.), 300.);
        assert_eq!(place(Some([[900., 160.], [1200., 580.]]), 1440.), 300.);
    }
}
