// SPDX-License-Identifier: GPL-2.0-only
//! Position and draw the navigation controls beside the ViewCube.
use super::*;
use crate::GuiFrameRequest;
use navigation_bar::{NAVIGATION_SIZE, NAVIGATION_WINDOW};
use options::ScreenCorner;

pub(super) struct ViewControlPlacement {
    pub(super) cube: [f32; 2],
    pub(super) side: f32,
    pub(super) bar: [[f32; 2]; 2],
}

impl ViewControlPlacement {
    pub(super) fn new(
        area: WorkspaceArea,
        corner: ScreenCorner,
        preferred_side: f32,
        visibility: ViewControlVisibility,
    ) -> Self {
        let area = inset(area);
        let both = visibility.cube && visibility.navigation;
        let (side, adjacent) = fit_cube_side(area, preferred_side, both);
        let left = corner.is_left();
        let top = matches!(corner, ScreenCorner::TopLeft | ScreenCorner::TopRight);
        let cube = [
            if left { area.left } else { area.right - side },
            if top { area.top } else { area.bottom - side },
        ];
        let bar = place_bar(area, cube, side, both, adjacent, [left, top]);
        Self { cube, side, bar }
    }
}

fn fit_cube_side(area: WorkspaceArea, preferred: f32, both: bool) -> (f32, bool) {
    let (w, h) = (
        (area.right - area.left).max(1.),
        (area.bottom - area.top).max(1.),
    );
    let mut side = preferred.min(w).min(h);
    let [bar_w, bar_h] = NAVIGATION_SIZE;
    let adjacent = both && side + MARGIN + bar_h > h && w >= bar_w + MARGIN + 1.;
    if adjacent {
        side = side.min(w - bar_w - MARGIN);
    } else if both {
        side = side.min((h - MARGIN - 1.).max(1.));
    }
    (side, adjacent)
}

fn inset(area: WorkspaceArea) -> WorkspaceArea {
    let horizontal = ((area.right - area.left - 1.) * 0.5).clamp(0., MARGIN);
    let vertical = ((area.bottom - area.top - 1.) * 0.5).clamp(0., MARGIN);
    WorkspaceArea {
        left: area.left + horizontal,
        top: area.top + vertical,
        right: area.right - horizontal,
        bottom: area.bottom - vertical,
    }
}

fn place_bar(
    area: WorkspaceArea,
    cube: [f32; 2],
    side: f32,
    both: bool,
    adjacent: bool,
    [left, top]: [bool; 2],
) -> [[f32; 2]; 2] {
    let width = NAVIGATION_SIZE[0].min((area.right - area.left).max(1.));
    let reserve = if both && !adjacent { side + MARGIN } else { 0. };
    let height = NAVIGATION_SIZE[1].min((area.bottom - area.top - reserve).max(1.));
    let origin = if adjacent {
        adjacent_bar_origin(area, cube, side, [width, height], [left, top])
    } else {
        stacked_bar_origin(area, cube, side, [width, height], top)
    };
    [origin, [width, height]]
}

fn adjacent_bar_origin(
    area: WorkspaceArea,
    cube: [f32; 2],
    side: f32,
    [width, height]: [f32; 2],
    [left, top]: [bool; 2],
) -> [f32; 2] {
    let x = if left {
        cube[0] + side + MARGIN
    } else {
        cube[0] - width - MARGIN
    };
    let y = if top { area.top } else { area.bottom - height };
    [x, y]
}

fn stacked_bar_origin(
    area: WorkspaceArea,
    cube: [f32; 2],
    side: f32,
    [width, height]: [f32; 2],
    top: bool,
) -> [f32; 2] {
    let x = (cube[0] + (side - width) / 2.).clamp(area.left, (area.right - width).max(area.left));
    let y = if top {
        cube[1] + side + MARGIN
    } else {
        cube[1] - height - MARGIN
    };
    [x, y.clamp(area.top, (area.bottom - height).max(area.top))]
}

impl OrientationControl {
    /// The bar keeps to the control's side of the view, under or over it.
    pub(super) fn navigation_bar(
        &mut self,
        ui: &Ui,
        icons: &crate::icons::GuiRibbonIcons,
        request: &GuiFrameRequest,
        [position, size]: [[f32; 2]; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _style = push_navigation_capsule_style(ui);
        crate::widget_abi::window_geometry(ui, position, size, imgui::Condition::Always);
        let flags = control_flags() - WindowFlags::NO_BACKGROUND;
        ui.window(NAVIGATION_WINDOW).flags(flags).build(|| {
            record_nav_bar_annotation(position, size);
            self.navigation
                .buttons(ui, icons, &request.commands, request.extent, actions)
        });
    }
}

const CAPSULE_ALPHA: f32 = 0.88;
const CAPSULE_ROUNDING: f32 = 6.;

fn capsule_accessibility_value() -> String {
    format!("capsule alpha={CAPSULE_ALPHA:.2} border=1 rounding={CAPSULE_ROUNDING:.0}")
}

fn record_nav_bar_annotation(position: [f32; 2], size: [f32; 2]) {
    let bounds = [
        position[0],
        position[1],
        position[0] + size[0],
        position[1] + size[1],
    ];
    let value = capsule_accessibility_value();
    crate::declarative::accessible_values::record_annotation(
        "Navigation Bar",
        &value,
        bounds,
        None,
    );
}

fn push_navigation_capsule_style(
    ui: &Ui,
) -> (
    [imgui::ColorStackToken<'_>; 2],
    [imgui::StyleStackToken<'_>; 3],
) {
    let mut glass = ui.style_color(StyleColor::PopupBg);
    glass[3] = CAPSULE_ALPHA;
    let colors = [
        ui.push_style_color(StyleColor::WindowBg, glass),
        ui.push_style_color(StyleColor::Border, crate::theme::border_subtle(ui)),
    ];
    let vars = [
        ui.push_style_var(imgui::StyleVar::WindowPadding([5., 6.])),
        ui.push_style_var(imgui::StyleVar::WindowMinSize([1., 1.])),
        ui.push_style_var(imgui::StyleVar::WindowRounding(CAPSULE_ROUNDING)),
    ];
    (colors, vars)
}

#[cfg(test)]
mod tests {
    use super::*;
    const BOTH: ViewControlVisibility = ViewControlVisibility {
        cube: true,
        navigation: true,
    };
    const SHORT: WorkspaceArea = WorkspaceArea {
        left: 142.,
        top: 149.,
        right: 498.,
        bottom: 410.,
    };

    #[test]
    fn short_viewports_put_the_full_bar_inside_the_cube_corner() {
        let right = ViewControlPlacement::new(SHORT, ScreenCorner::TopRight, 120., BOTH);
        assert_eq!(right.cube, [370., 157.]);
        assert_eq!(right.bar, [[332., 157.], [30., 138.]]);
        let left = ViewControlPlacement::new(SHORT, ScreenCorner::BottomLeft, 120., BOTH);
        assert_eq!(left.cube, [150., 282.]);
        assert_eq!(left.bar, [[278., 264.], [30., 138.]]);
    }

    #[test]
    fn tall_viewports_keep_the_bar_centered_below_the_cube() {
        let area = WorkspaceArea {
            bottom: 850.,
            ..SHORT
        };
        let layout = ViewControlPlacement::new(area, ScreenCorner::TopRight, 120., BOTH);
        assert_eq!(layout.cube, [370., 157.]);
        assert_eq!(layout.bar, [[415., 285.], [30., 138.]]);
    }

    #[test]
    fn capsule_accessibility_value_reports_semi_opaque_bordered_style() {
        assert_eq!(
            capsule_accessibility_value(),
            "capsule alpha=0.88 border=1 rounding=6"
        );
    }
}
