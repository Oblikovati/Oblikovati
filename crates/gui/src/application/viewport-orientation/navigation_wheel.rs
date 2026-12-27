// SPDX-License-Identifier: GPL-2.0-only
//! The navigation wheel: a floating ring of view tools, opened from the navigation bar.
use super::navigation_bar::{GuiNavigationMode, GuiViewCommand, drag_command};
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Key, MouseButton, Ui, WindowFlags};
#[path = "wheel_decoration.rs"]
mod wheel_decoration;
#[path = "wheel_ui.rs"]
mod wheel_ui;

const WINDOW: &str = "##navigation-wheel";
const MENU: &str = "##wheel-menu";
const OPTIONS_TITLE: &str = "Navigation Wheel Options";
const OPTIONS_SIZE: [f32; 2] = [420., 420.];
/// The ring's side at Normal; the other big sizes scale from it.
const FULL_SIDE: f32 = 220.;
const BASIC_SIDE: f32 = 240.;
const MINI_SIDE: f32 = 64.;
const BIG_SCALES: [f32; 3] = [0.75, 1., 1.3];
const MINI_SCALES: [f32; 4] = [0.75, 1., 1.3, 1.7];
const OUTER_REACH: f32 = 0.38;
const INNER_REACH: f32 = 0.16;
const RING_SHARE: f32 = 0.48;
const HUB_SHARE: f32 = 0.27;
const RING_COLOR: [f32; 3] = [0.2, 0.23, 0.28];
const HOVER_FILL: [f32; 4] = [0.2, 0.55, 0.3, 0.95];
const SEGMENT_REACH: f32 = 0.5;
const MINI_SIZES: [&str; 4] = ["Small", "Normal", "Large", "Extra Large"];
const BIG_SIZES: [&str; 3] = ["Small", "Normal", "Large"];
const OPACITIES: [&str; 4] = ["25%", "50%", "75%", "90%"];
const OPACITY_ALPHAS: [f32; 4] = [0.25, 0.5, 0.75, 0.9];

/// Which ring of tools the wheel shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum WheelLayout {
    MiniViewObject,
    MiniTourBuilding,
    MiniFull,
    #[default]
    Full,
    BasicViewObject,
    BasicTourBuilding,
}
impl WheelLayout {
    const ALL: [Self; 6] = [
        Self::MiniViewObject,
        Self::MiniTourBuilding,
        Self::MiniFull,
        Self::Full,
        Self::BasicViewObject,
        Self::BasicTourBuilding,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::MiniViewObject => "Mini View Object Wheel",
            Self::MiniTourBuilding => "Mini Tour Building Wheel",
            Self::MiniFull => "Mini Full Navigation Wheel",
            Self::Full => "Full Navigation Wheel",
            Self::BasicViewObject => "Basic View Object Wheel",
            Self::BasicTourBuilding => "Basic Tour Building Wheel",
        }
    }
    fn side(self) -> f32 {
        match self {
            Self::Full => FULL_SIDE,
            Self::BasicViewObject | Self::BasicTourBuilding => BASIC_SIDE,
            _ => MINI_SIDE,
        }
    }
    fn is_mini(self) -> bool {
        self.side() == MINI_SIDE
    }
    /// The ring's tools, clockwise from the top: at the rim, then round the hub.
    fn tools(self) -> (&'static [&'static str], &'static [&'static str]) {
        match self {
            Self::Full => (
                &["Zoom", "Orbit", "Pan", "Rewind"],
                &["Center", "Walk", "Look", "Up Down"],
            ),
            Self::MiniFull => (
                &[
                    "Zoom", "Pan", "Orbit", "Rewind", "Center", "Walk", "Look", "Up Down",
                ],
                &[],
            ),
            Self::BasicViewObject => (&["Center", "Zoom", "Rewind", "Orbit"], &[]),
            Self::BasicTourBuilding => (&["Forward", "Look", "Rewind", "Up Down"], &[]),
            Self::MiniViewObject | Self::MiniTourBuilding => {
                (&["Zoom", "Rewind", "Pan", "Orbit"], &[])
            }
        }
    }
}
/// Which way a tool sits on the ring, by its place among `count`, clockwise from the top.
fn tool_direction(place: usize, count: usize) -> [f32; 2] {
    let angle = std::f32::consts::TAU * place as f32 / count as f32;
    [angle.sin(), -angle.cos()]
}
/// The tool at a pointer offset from the middle, as a share of the wheel's side.
fn tool_at(layout: WheelLayout, [x, y]: [f32; 2]) -> Option<&'static str> {
    let reach = x.hypot(y);
    if reach > SEGMENT_REACH {
        return None;
    }
    let (rim, hub) = layout.tools();
    let in_hub = reach < HUB_SHARE && !hub.is_empty();
    let tools = if in_hub { hub } else { rim };
    let angle = x.atan2(-y).rem_euclid(std::f32::consts::TAU);
    let share = std::f32::consts::TAU / tools.len() as f32;
    let place = if in_hub {
        angle / share
    } else {
        (angle + share / 2.) / share
    };
    let place = place as usize % tools.len();
    Some(tools[place])
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct WheelOptions {
    tool_messages: bool,
    tool_tips: bool,
    mini_size: usize,
    big_size: usize,
    opacity: usize,
    invert_look: bool,
    zoom_to_pointer: bool,
    keep_up_while_orbiting: bool,
    walk_on_plane: bool,
    walk_speed: f32,
}
impl DockableWindow for NavigationWheel {}
impl Default for WheelOptions {
    fn default() -> Self {
        Self {
            tool_messages: true,
            tool_tips: true,
            mini_size: 1,
            big_size: 1,
            opacity: 1,
            invert_look: false,
            zoom_to_pointer: false,
            keep_up_while_orbiting: true,
            walk_on_plane: true,
            walk_speed: 1.,
        }
    }
}
#[derive(Default)]
pub(super) struct NavigationWheel {
    open: bool,
    used: bool,
    /// Follows the pointer until a click sets it down.
    placed: Option<[f32; 2]>,
    layout: WheelLayout,
    options: WheelOptions,
    editing: WheelOptions,
    options_opening: bool,
    options_visible: crate::dockable_lifecycle::DockableState,
    dragging: Option<GuiNavigationMode>,
    popup_was_open: bool,
}
impl NavigationWheel {
    pub(super) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(OPTIONS_TITLE, &self.options_visible)
    }
    pub(super) fn set_suspended(&self, suspended: bool) {
        self.options_visible.set_suspended(suspended);
    }
    pub(super) fn request(&mut self) {
        self.open = true;
        self.used = true;
        self.placed = None;
        self.options_visible.set_open(false);
        self.options_opening = false;
        self.popup_was_open = false;
    }
    /// It has been up since the part opened, so the view's menu can bring it back.
    pub(super) fn can_repeat(&self) -> bool {
        self.used && !self.open
    }
    /// The wheel is up, so a click on the view belongs to it.
    pub(super) fn is_open(&self) -> bool {
        self.open
    }
    pub(super) fn needs_frame(&self) -> bool {
        self.options_opening
    }
    /// Draw while open; example: each frame, over the view.
    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.open {
            return;
        }
        let geom = self.place_wheel_window(ui);
        let flags = wheel_flags()
            | if self.placed.is_some() {
                WindowFlags::empty()
            } else {
                WindowFlags::NO_INPUTS
            };
        ui.window(WINDOW)
            .flags(flags)
            .build(|| self.contents(ui, state, geom, actions));
        self.finish_wheel_frame(ui, actions);
    }
    fn place_wheel_window(&mut self, ui: &Ui) -> ([f32; 2], f32) {
        let pointer = ui.io().mouse_pos;
        let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
        if self.placed.is_none() && !over_panel && ui.is_mouse_clicked(MouseButton::Left) {
            self.placed = Some(pointer);
        }
        let center = self.placed.unwrap_or(pointer);
        let side = self.side();
        let pos = [center[0] - side / 2., center[1] - side / 2.];
        crate::widget_abi::window_geometry(ui, pos, [side, side], imgui::Condition::Always);
        (center, side)
    }
    fn finish_wheel_frame(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let options_were_open = self.options_visible.is_open() || self.options_opening;
        self.options_dialog(ui);
        let popup_open = crate::widget_abi::any_popup_open(ui);
        if !options_were_open && !self.popup_was_open && !popup_open {
            self.close_on_escape(ui);
        }
        self.popup_was_open = popup_open;
        if !self.open {
            actions.push(GuiShellAction::ViewCommand(GuiViewCommand::Prompt(None)));
        }
    }
    fn side(&self) -> f32 {
        let scale = if self.layout.is_mini() {
            MINI_SCALES[self.options.mini_size]
        } else {
            BIG_SCALES[self.options.big_size]
        };
        self.layout.side() * scale
    }
    fn close_on_escape(&mut self, ui: &Ui) {
        if !crate::widget_abi::any_popup_open(ui) && ui.is_key_pressed_no_repeat(Key::Escape) {
            self.open = false;
        }
    }
    fn contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (center, side): ([f32; 2], f32),
        actions: &mut Vec<GuiShellAction>,
    ) {
        let off = [
            (ui.io().mouse_pos[0] - center[0]) / side,
            (ui.io().mouse_pos[1] - center[1]) / side,
        ];
        let under = ui
            .is_window_hovered()
            .then(|| tool_at(self.layout, off))
            .flatten();
        self.draw(ui, center, side, under);
        let cursor = ui.cursor_screen_pos();
        if !self.layout.is_mini() {
            self.wheel_controls(ui, center, side);
        }
        ui.set_cursor_screen_pos(cursor);
        self.handle_wheel_area(ui, state, (side, off), actions);
    }
    fn handle_wheel_area(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (side, off): (f32, [f32; 2]),
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::widget_abi::invisible_button(ui, c"##wheel-area", [side, side]);
        let hovered = ui.is_item_hovered();
        let right_clicked = ui.is_item_clicked_with_button(MouseButton::Right);
        let under = hovered.then(|| tool_at(self.layout, off)).flatten();
        self.press_tools(ui, under, actions);
        if right_clicked {
            ui.open_popup(MENU);
        }
        self.context_menu(ui, state, actions);
    }
    fn wheel_controls(&mut self, ui: &Ui, center: [f32; 2], side: f32) {
        let top = center[1] - side / 2. + 4.;
        ui.set_cursor_screen_pos([center[0] + side / 2. - 48., top]);
        if ui.small_sign_button("v##wheel-menu-button", "Wheel menu") {
            ui.open_popup(MENU);
        }
        ui.same_line();
        if ui.small_sign_button("x##wheel-close-button", "Close wheel") {
            self.open = false;
        }
    }
    /// A press on a view tool drags as that tool does; the rest have nothing to move yet.
    fn press_tools(&mut self, ui: &Ui, under: Option<&str>, actions: &mut Vec<GuiShellAction>) {
        if ui.is_mouse_clicked(MouseButton::Left) {
            self.start_tool_press(under, actions);
        }
        if !ui.is_mouse_down(MouseButton::Left) {
            self.dragging = None;
            return;
        }
        let [dx, dy] = ui.io().mouse_delta;
        if let (Some(mode), true) = (self.dragging, (dx, dy) != (0., 0.)) {
            actions.push(GuiShellAction::ViewCommand(drag_command(mode, [dx, dy])));
        }
    }
    fn start_tool_press(&mut self, under: Option<&str>, actions: &mut Vec<GuiShellAction>) {
        self.dragging = match under {
            Some("Pan") => Some(GuiNavigationMode::Pan),
            Some("Zoom") => Some(GuiNavigationMode::Zoom),
            Some("Orbit") => Some(GuiNavigationMode::Orbit),
            _ => None,
        };
        if under == Some("Rewind") {
            actions.push(GuiShellAction::ViewCommand(GuiViewCommand::Previous));
        }
        if under == Some("Center") {
            actions.push(GuiShellAction::ViewCommand(GuiViewCommand::FitAll));
        }
    }
}
fn wheel_flags() -> WindowFlags {
    WindowFlags::NO_DECORATION
        | WindowFlags::NO_BACKGROUND
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_NAV
}

#[cfg(test)]
#[path = "navigation_wheel_tests.rs"]
mod tests;
