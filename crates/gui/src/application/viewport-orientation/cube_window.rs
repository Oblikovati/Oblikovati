// SPDX-License-Identifier: GPL-2.0-only
//! Cube overlay body, click handling, and context menu for the viewport orientation control.
use super::hotspots::CubeHit;
use super::*;

impl OrientationControl {
    pub(super) fn draw_cube_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        axes: &GuiViewAxes,
        (position, side): ([f32; 2], f32),
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::widget_abi::invisible_button(ui, c"##orientation-area", [side, side]);
        let layout = GuiOrientationLayout::for_side(side);
        let hovered = ui.is_item_hovered();
        let alpha = self.step_chrome_alpha(ui, hovered);
        let (local, faces, hit) = cube_pointer_state(ui, axes, &layout, position, hovered);
        let overlay_text = push_overlay_text_color(ui, state);
        self.render_cube_and_compass(ui, axes, &layout, (position, alpha), (&faces, hit.as_ref()));
        self.handle_cube_clicks(ui, local, axes, &layout, hit.map(|h| h.command), actions);
        draw_lock_caption(ui, state, &layout, position);
        drop(overlay_text);
        self.context_menu(ui, state, actions);
    }

    fn step_chrome_alpha(&mut self, ui: &Ui, hovered: bool) -> f32 {
        let step = ui.io().delta_time / 0.08;
        self.chrome_alpha = if hovered {
            (self.chrome_alpha + step).min(1.)
        } else {
            (self.chrome_alpha - step).max(0.)
        };
        self.fading = self.chrome_alpha != if hovered { 1. } else { 0. };
        let idle = self.options.inactive_alpha();
        idle + (1. - idle) * self.chrome_alpha
    }

    fn render_cube_and_compass(
        &self,
        ui: &Ui,
        axes: &GuiViewAxes,
        layout: &GuiOrientationLayout,
        (pos, alpha): ([f32; 2], f32),
        (faces, hit): (&[ShownFace], Option<&CubeHit>),
    ) {
        let alphas = [alpha, self.chrome_alpha];
        draw_control(ui, axes, layout, pos, faces, hit, alphas);
        if self.options.compass_shown() {
            draw_compass(ui, layout, pos, alpha, self.options.north_angle());
        }
    }

    fn handle_cube_clicks(
        &self,
        ui: &Ui,
        local: [f32; 2],
        axes: &GuiViewAxes,
        layout: &GuiOrientationLayout,
        picked: Option<GuiOrientCommand>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if ui.is_item_clicked_with_button(MouseButton::Left) {
            if near(local, layout.menu) {
                ui.open_popup(CONTROL_MENU);
            } else {
                press(local, axes, layout, picked, &self.options, actions);
            }
        }
        if ui.is_item_clicked_with_button(MouseButton::Right) {
            ui.open_popup(CONTROL_MENU);
        }
    }

    pub(super) fn draw_context_menu_items(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if ui.menu_row("Home") {
            actions.push(GuiShellAction::Home);
        }
        self.projection_rows(ui, actions);
        Self::lock_row(ui, state, actions);
        draw_set_view_submenus(ui);
        if ui.menu_row("Options") {
            self.options.request();
        }
        // Dear ImGui lets one Escape take back one level; here it leaves the whole menu.
        if ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            ui.close_current_popup();
        }
    }

    fn projection_rows(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        for mode in GuiViewProjection::ALL {
            let row = ui
                .menu_row_config(mode.label())
                .selected(self.projection == mode)
                .build();
            if row {
                self.projection = mode;
                actions.push(GuiShellAction::SetViewProjection(mode));
            }
        }
    }
}

fn cube_pointer_state(
    ui: &Ui,
    axes: &GuiViewAxes,
    layout: &GuiOrientationLayout,
    position: [f32; 2],
    hovered: bool,
) -> ([f32; 2], Vec<ShownFace>, Option<CubeHit>) {
    let point = ui.io().mouse_pos;
    let local = [point[0] - position[0], point[1] - position[1]];
    let faces = shown_faces(axes, layout, position);
    let hit = hovered
        .then(|| cube_hit(point, axes, layout, &faces, position))
        .flatten();
    (local, faces, hit)
}

fn push_overlay_text_color<'ui>(
    ui: &'ui Ui,
    state: &GuiCommandState,
) -> imgui::ColorStackToken<'ui> {
    let text = ui.style_color(StyleColor::Text);
    let ink = state
        .color_scheme
        .as_ref()
        .map_or(text, |scheme| scheme.contrasting_ink(text));
    ui.push_style_color(StyleColor::Text, ink)
}

fn draw_lock_caption(
    ui: &Ui,
    state: &GuiCommandState,
    layout: &GuiOrientationLayout,
    origin: [f32; 2],
) {
    if !state.orientation_selection_locked {
        return;
    }
    let [x, y] = layout.step_down;
    let local = [x - layout.half, y - LOCK_CAPTION_RISE];
    ui.set_cursor_pos(local);
    ui.plain_text(LOCK_CAPTION);
    record_lock_annotation(ui, [origin[0] + local[0], origin[1] + local[1]]);
}

fn record_lock_annotation(ui: &Ui, [sx, sy]: [f32; 2]) {
    let [w, h] = ui.calc_text_size(LOCK_CAPTION);
    let bounds = [sx, sy, sx + w.max(24.), sy + h.max(12.)];
    crate::declarative::accessible_values::record_annotation(
        "ViewCube Locked",
        LOCK_CAPTION,
        bounds,
        None,
    );
}

fn draw_set_view_submenus(ui: &Ui) {
    for (menu, rows) in [
        ("Set Current View as", ["Top", "Front"]),
        (
            "Set Current View as Home",
            ["Fixed Distance", "Fit to View"],
        ),
    ] {
        let open = ui.sub_menu(menu);
        let shown = rows.into_iter().filter(|_| open.is_some());
        shown.for_each(|row| muted_row(ui, row));
    }
}
