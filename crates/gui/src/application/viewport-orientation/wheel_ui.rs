// SPDX-License-Identifier: GPL-2.0-only
//! Drawing, context menu, and options dialog for the Navigation Wheel.
use super::super::navigation_bar::GuiViewCommand;
use super::{
    BIG_SIZES, HOVER_FILL, INNER_REACH, MENU, MINI_SIZES, NavigationWheel, OPACITIES,
    OPACITY_ALPHAS, OPTIONS_SIZE, OPTIONS_TITLE, OUTER_REACH, RING_COLOR, RING_SHARE, WheelLayout,
    WheelOptions, tool_direction, wheel_decoration,
};
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Key, StyleColor, Ui};

impl NavigationWheel {
    pub(super) fn draw(&self, ui: &Ui, center: [f32; 2], side: f32, under: Option<&str>) {
        let list = ui.get_window_draw_list();
        let [r, g, b] = RING_COLOR;
        let fill = [r, g, b, OPACITY_ALPHAS[self.options.opacity]];
        let radius = side * RING_SHARE;
        let (rim, hub) = self.layout.tools();
        record_wheel_overlay(self.layout.label(), rim.len() + hub.len(), center, radius);
        list.add_circle(center, radius, fill)
            .num_segments(48)
            .filled(true)
            .build();
        if self.layout.is_mini() {
            return self.draw_mini_wheel(ui, list, (center, side), rim, under);
        }
        wheel_decoration::draw_partitions(&list, center, side, rim.len(), !hub.is_empty());
        let text = ui.style_color(StyleColor::Text);
        draw_tool_ring(ui, &list, (center, side, OUTER_REACH), rim, (under, text));
        draw_tool_ring(ui, &list, (center, side, INNER_REACH), hub, (under, text));
    }

    fn draw_mini_wheel(
        &self,
        ui: &Ui,
        list: imgui::DrawListMut<'_>,
        (center, side): ([f32; 2], f32),
        rim: &[&str],
        under: Option<&str>,
    ) {
        let pos = under.and_then(|tool| rim.iter().position(|row| *row == tool));
        wheel_decoration::draw_mini_segments(&list, center, side, rim.len(), pos);
        drop(list);
        if let Some(tool) = under.filter(|_| self.options.tool_tips) {
            ui.tip_text(tool);
        }
    }

    pub(super) fn context_menu(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_menu) = ui.popup_menu(MENU) else {
            return;
        };
        self.layout_menu_items(ui);
        ui.separator();
        view_menu_items(ui, state, actions);
        ui.separator();
        self.wheel_menu_tail(ui);
    }

    fn layout_menu_items(&mut self, ui: &Ui) {
        for layout in WheelLayout::ALL {
            if ui
                .menu_row_config(layout.label())
                .selected(self.layout == layout)
                .build()
            {
                self.layout = layout;
            }
        }
    }

    fn wheel_menu_tail(&mut self, ui: &Ui) {
        if ui.menu_row("Options") {
            self.editing = self.options;
            self.options_opening = true;
        }
        if ui.menu_row("Close Wheel") {
            self.open = false;
        }
        muted_row(ui, "Help Topics");
    }

    pub(super) fn options_dialog(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.options_opening) {
            self.options_visible.set_open(true);
        }
        if !self.options_visible.is_open() {
            return;
        }
        Self::center_dockable(ui, OPTIONS_TITLE, OPTIONS_SIZE);
        let (mut open, mut close) = (true, false);
        Self::dockable_window(ui, OPTIONS_TITLE, &mut open).build(|| {
            self.draw_options_fields(ui);
            ui.separator();
            let escape_closes = !self.popup_was_open
                && !crate::widget_abi::any_popup_open(ui)
                && ui.is_window_focused()
                && ui.is_key_pressed_no_repeat(Key::Escape);
            close = self.options_buttons(ui) || escape_closes;
        });
        self.options_visible.set_open(open && !close);
    }

    fn draw_options_fields(&mut self, ui: &Ui) {
        ui.check_row("Show Tool Messages", &mut self.editing.tool_messages);
        ui.check_row("Show Tool Tips", &mut self.editing.tool_tips);
        choice_list(
            ui,
            "Mini Wheel Size",
            &MINI_SIZES,
            &mut self.editing.mini_size,
        );
        choice_list(ui, "Big Wheel Size", &BIG_SIZES, &mut self.editing.big_size);
        choice_list(ui, "Wheel Opacity", &OPACITIES, &mut self.editing.opacity);
        self.draw_behavior_fields(ui);
    }

    fn draw_behavior_fields(&mut self, ui: &Ui) {
        ui.check_row(
            "Invert vertical axis for Look",
            &mut self.editing.invert_look,
        );
        ui.check_row("Zoom to the pointer", &mut self.editing.zoom_to_pointer);
        ui.check_row(
            "Keep scene upright while orbiting",
            &mut self.editing.keep_up_while_orbiting,
        );
        ui.check_row(
            "Constrain Walk to the ground plane",
            &mut self.editing.walk_on_plane,
        );
        ui.slider("Walk Speed Factor", 0.1, 10., &mut self.editing.walk_speed);
        ui.tell_field("Walk Speed Factor", &self.editing.walk_speed.to_string());
    }

    fn options_buttons(&mut self, ui: &Ui) -> bool {
        let mut close = false;
        if crate::widget_abi::button(ui, "Restore Defaults", [0.; 2]) {
            self.editing = WheelOptions::default();
        }
        ui.same_line();
        {
            let _muted = ui.begin_disabled(self.editing == self.options);
            if crate::widget_abi::button(ui, "OK##wheel-options", [80., 0.]) {
                self.options = self.editing;
                close = true;
            }
        }
        ui.same_line();
        close || crate::widget_abi::button(ui, "Cancel##wheel-options", [80., 0.])
    }
}

fn draw_tool_ring(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    (center, side, reach): ([f32; 2], f32, f32),
    tools: &[&str],
    (under, text): (Option<&str>, [f32; 4]),
) {
    for (place, tool) in tools.iter().enumerate() {
        let [dx, dy] = ring_direction(reach, place, tools.len());
        let at = [center[0] + dx * side * reach, center[1] + dy * side * reach];
        let [w, h] = ui.calc_text_size(tool);
        if under == Some(*tool) {
            draw_hover_ring(list, at, h, text);
        }
        let pos = [at[0] - w / 2., at[1] - h / 2.];
        list.add_text(pos, text, tool);
        record_tool_label(tool, pos, [w, h]);
    }
}

fn record_wheel_overlay(label: &str, segments: usize, center: [f32; 2], radius: f32) {
    let bounds = [
        center[0] - radius,
        center[1] - radius,
        center[0] + radius,
        center[1] + radius,
    ];
    let val = format!("{label} ({segments})");
    crate::declarative::accessible_values::record_annotation(
        "Navigation Wheel Overlay",
        &val,
        bounds,
        None,
    );
}

fn record_tool_label(tool: &str, pos: [f32; 2], [w, h]: [f32; 2]) {
    crate::accessibility::record_widget(
        crate::GuiAccessibleRole::StaticText,
        tool,
        [pos[0], pos[1], pos[0] + w, pos[1] + h],
        true,
        false,
    );
}

fn ring_direction(reach: f32, place: usize, count: usize) -> [f32; 2] {
    if reach == INNER_REACH {
        wheel_decoration::hub_direction(place, count)
    } else {
        tool_direction(place, count)
    }
}

fn draw_hover_ring(list: &imgui::DrawListMut<'_>, at: [f32; 2], h: f32, text: [f32; 4]) {
    list.add_circle(at, h, HOVER_FILL)
        .num_segments(16)
        .filled(true)
        .build();
    list.add_circle(at, h + 2., text).num_segments(16).build();
}

fn view_menu_items(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    if ui.menu_row("Go Home") && state.document.is_some() {
        actions.push(GuiShellAction::Home);
    }
    if ui.menu_row("Fit to Window") {
        actions.push(GuiShellAction::ViewCommand(GuiViewCommand::FitAll));
    }
    muted_row(ui, "Restore Original Center");
}

fn muted_row(ui: &Ui, label: &str) {
    let _muted = ui.begin_disabled(true);
    ui.menu_row(label);
}

fn choice_list(ui: &Ui, label: &str, choices: &[&str], chosen: &mut usize) {
    let Some(_list) = ui.drop_list(label, choices[*chosen]).open() else {
        return;
    };
    for (index, row) in choices.iter().enumerate() {
        if ui.choice_row_config(row).selected(index == *chosen).build() {
            *chosen = index;
        }
    }
}
