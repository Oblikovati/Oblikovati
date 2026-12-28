// SPDX-License-Identifier: GPL-2.0-only
//! The navigation bar beside the orientation control: Pan, Zoom and Orbit as running commands.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction};
#[path = "navigation_bar_view.rs"]
mod navigation_bar_view;
#[path = "navigation_buttons.rs"]
mod navigation_buttons;
use imgui::{Key, MouseButton, StyleColor, Ui};

#[cfg(test)]
#[path = "navigation_bar_coverage_tests.rs"]
mod navigation_bar_coverage_tests;
#[path = "rotate_dialog.rs"]
mod rotate_dialog;
use rotate_dialog::DEFAULT_INCREMENT;

pub(super) const NAVIGATION_WINDOW: &str = "##navigation-bar";
pub(super) const NAVIGATION_SIZE: [f32; 2] = [30., 138.];
const ZOOM_MENU: &str = "##zoom-menu";
const ORBIT_MENU: &str = "##orbit-menu";
const VIEW_MENU: &str = "##navigation-menu";
const REPEAT_MENU: &str = "##navigation-repeat";
const BUTTON: [f32; 2] = [20., 22.];
/// A press that travels less than this is a click, not a drag.
const CLICK_REACH: f32 = 4.;
/// A pixel of drag, as a zoom factor and as an orbit turn in radians.
const ZOOM_PER_PIXEL: f64 = 1.01;
const ORBIT_PER_PIXEL: f64 = 0.01;
const GUIDE_SHARE: f32 = 0.35;
const GUIDE_MARK: f32 = 10.;
const GUIDE_COLOR: [f32; 4] = [0.85, 0.85, 0.9, 0.9];

/// A command the bar keeps running until it ends or is cancelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiNavigationMode {
    Pan,
    Zoom,
    Orbit,
    ConstrainedOrbit,
    ZoomWindow,
    ZoomSelected,
}
impl GuiNavigationMode {
    /// What the user can do while the command runs.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_gui::GuiNavigationMode::Pan.prompt().starts_with("Pan: drag"));
    /// ```
    pub fn prompt(self) -> &'static str {
        match self {
            Self::Pan => "Pan: drag to pan the current view. Escape cancels.",
            Self::Zoom => "Zoom: drag to zoom in or out. Escape cancels.",
            Self::Orbit => "Free Rotation: drag to rotate the view. Escape cancels.",
            Self::ConstrainedOrbit => "Constrained Orbit: drag to turn the view. Escape cancels.",
            Self::ZoomWindow => "Zoom Window: select the window's first corner. Escape cancels.",
            Self::ZoomSelected => "Zoom Selected: select an entity to zoom. Escape cancels.",
        }
    }
}
/// What the bar asks of the view or the status area.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiViewCommand {
    /// Start this command of the bar, as a click on its button does; `None` ends the running one.
    Navigate(Option<GuiNavigationMode>),
    /// The status area reads this prompt, or Ready when there is none.
    Prompt(Option<&'static str>),
    Pan([i32; 2]),
    Zoom(f64),
    Orbit {
        yaw: f64,
        pitch: f64,
    },
    /// Turn the screen about the viewer, in radians.
    Roll(f64),
    /// Remember this view, for a dialog that may put it back.
    MarkView,
    /// Put the remembered view back.
    RestoreMarkedView,
    FitAll,
    Previous,
    /// Frame the view on the rectangle between these pixels.
    ZoomWindow {
        corners: [[i32; 2]; 2],
        extent: [u32; 2],
    },
    /// Frame the view on the chosen face.
    ZoomSelected {
        extent: [u32; 2],
    },
    /// Frame the view on the face under this pixel, without choosing it.
    ZoomFaceAt {
        pixel: [i32; 2],
        extent: [u32; 2],
    },
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ZoomAction {
    #[default]
    Zoom,
    All,
    Window,
    Selected,
}
impl ZoomAction {
    pub(crate) const ALL: [Self; 4] = [Self::Zoom, Self::All, Self::Window, Self::Selected];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Zoom => "Zoom",
            Self::All => "Zoom All",
            Self::Window => "Zoom Window",
            Self::Selected => "Zoom Selected",
        }
    }
}
impl super::OrientationControl {
    pub(crate) fn run_zoom(
        &mut self,
        zoom: ZoomAction,
        request: &GuiFrameRequest,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.navigation
            .run_zoom_action(zoom, &request.commands, request.extent, actions);
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum OrbitAction {
    #[default]
    Orbit,
    Constrained,
    RotateAtAngle,
}
#[derive(Default)]
pub(super) struct NavigationBar {
    wheel: super::navigation_wheel::NavigationWheel,
    mode: Option<GuiNavigationMode>,
    zoom_action: ZoomAction,
    orbit_action: OrbitAction,
    rotate_opening: bool,
    rotate_document: Option<u64>,
    rotate_dock: crate::dockable_lifecycle::DockableState,
    increment: Option<f32>,
    /// Where the current press began, and whether it has travelled far enough to be a drag.
    press: Option<([f32; 2], bool)>,
    window_corner: Option<[i32; 2]>,
}
impl crate::dockable_window::DockableWindow for NavigationBar {}
impl NavigationBar {
    pub(super) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.wheel.register_dockable(registry)?;
        registry.register::<Self>("Incremental View Rotate", &self.rotate_dock)
    }
    pub(super) fn set_suspended(&self, suspended: bool) {
        self.wheel.set_suspended(suspended);
        self.rotate_dock.set_suspended(suspended);
    }
    fn is_rotating(&self) -> bool {
        matches!(
            self.mode,
            Some(GuiNavigationMode::Orbit | GuiNavigationMode::ConstrainedOrbit)
        )
    }
    /// A command is running, so a click on the view belongs to it; example: before selection.
    pub(super) fn is_running(&self) -> bool {
        self.mode.is_some() || self.wheel.is_open()
    }
    pub(super) fn can_repeat_wheel(&self) -> bool {
        self.wheel.can_repeat()
    }
    pub(super) fn repeat_wheel(&mut self) {
        self.wheel.request();
    }
    #[cfg(test)]
    pub(super) fn open_test_wheel(&mut self) {
        self.wheel.request();
    }
    /// The wheel over the view; example: each frame, after the bar.
    pub(super) fn wheel_panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.wheel.panel(ui, state, actions);
    }
    fn start(&mut self, mode: GuiNavigationMode, actions: &mut Vec<GuiShellAction>) {
        self.mode = Some(mode);
        self.window_corner = None;
        self.press = None;
        actions.push(GuiShellAction::ViewCommand(GuiViewCommand::Prompt(Some(
            mode.prompt(),
        ))));
    }
    fn end(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.mode = None;
        self.window_corner = None;
        self.press = None;
        actions.push(GuiShellAction::ViewCommand(GuiViewCommand::Prompt(None)));
    }
    fn orbit_menu(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let Some(_menu) = ui.popup_menu(ORBIT_MENU) else {
            return;
        };
        for (label, action) in [
            ("Orbit", OrbitAction::Orbit),
            ("Constrained Orbit", OrbitAction::Constrained),
            ("Rotate at Angle", OrbitAction::RotateAtAngle),
        ] {
            let row = ui
                .menu_row_config(label)
                .selected(self.orbit_action == action)
                .build();
            if row {
                self.orbit_action = action;
                self.run_orbit_action(actions);
            }
        }
    }
    fn run_orbit_action(&mut self, actions: &mut Vec<GuiShellAction>) {
        match self.orbit_action {
            OrbitAction::Orbit => self.start(GuiNavigationMode::Orbit, actions),
            OrbitAction::Constrained => self.start(GuiNavigationMode::ConstrainedOrbit, actions),
            OrbitAction::RotateAtAngle => {
                self.rotate_opening = true;
                self.increment = Some(DEFAULT_INCREMENT);
                actions.push(GuiShellAction::ViewCommand(GuiViewCommand::MarkView));
            }
        }
    }
    /// Take the commands that a key or the Command Window asks of the bar.
    pub(super) fn take_requests(&mut self, actions: &mut Vec<GuiShellAction>) {
        let mut asked = Vec::new();
        actions.retain(|action| match action {
            GuiShellAction::ViewCommand(GuiViewCommand::Navigate(mode)) => {
                asked.push(*mode);
                false
            }
            _ => true,
        });
        for mode in asked {
            match mode {
                // The key repeats while the user holds it, and a restart would drop the drag.
                Some(mode) if self.mode == Some(mode) => {}
                Some(mode) => self.start(mode, actions),
                None => self.end(actions),
            }
        }
    }
    /// A frame must follow so the dialog opens without waiting for an event.
    pub(super) fn needs_frame(&self) -> bool {
        self.rotate_opening || self.wheel.needs_frame()
    }
    fn zoom_menu(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        extent: [u32; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(_menu) = ui.popup_menu(ZOOM_MENU) {
            for action in ZoomAction::ALL {
                let on = self.zoom_action == action;
                if ui.menu_row_config(action.label()).selected(on).build() {
                    self.zoom_action = action;
                    self.run_zoom_action(action, state, extent, actions);
                }
            }
        }
    }
    fn run_zoom_action(
        &mut self,
        action: ZoomAction,
        state: &GuiCommandState,
        extent: [u32; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        match action {
            ZoomAction::Zoom => self.start(GuiNavigationMode::Zoom, actions),
            ZoomAction::Window => self.start(GuiNavigationMode::ZoomWindow, actions),
            ZoomAction::All => self.finish_view_command(GuiViewCommand::FitAll, actions),
            ZoomAction::Selected if state.model_face_chosen => {
                self.finish_view_command(GuiViewCommand::ZoomSelected { extent }, actions);
            }
            ZoomAction::Selected => self.start(GuiNavigationMode::ZoomSelected, actions),
        }
    }
    fn finish_view_command(&mut self, cmd: GuiViewCommand, actions: &mut Vec<GuiShellAction>) {
        actions.push(GuiShellAction::ViewCommand(cmd));
        self.end(actions);
    }
    #[cfg(test)]
    pub(super) fn owns_viewport_input(&self) -> bool {
        self.mode.is_some()
    }
    fn view_menu(&mut self, ui: &Ui, mode: GuiNavigationMode, actions: &mut Vec<GuiShellAction>) {
        let Some(_menu) = ui.popup_menu(VIEW_MENU) else {
            return;
        };
        if ui.menu_row("Done") || ui.menu_row("OK") {
            self.end(actions);
        }
        if ui.menu_row("Home View") {
            actions.push(GuiShellAction::Home);
        }
        self.view_menu_modes(ui, mode, actions);
        if ui.menu_row("Previous View") {
            actions.push(GuiShellAction::ViewCommand(GuiViewCommand::Previous));
        }
    }
    fn view_menu_modes(
        &mut self,
        ui: &Ui,
        mode: GuiNavigationMode,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let modes = [
            ("Pan", GuiNavigationMode::Pan),
            ("Zoom", GuiNavigationMode::Zoom),
            ("Orbit", GuiNavigationMode::Orbit),
        ];
        for (label, other) in modes {
            let orbit =
                other == GuiNavigationMode::Orbit && mode == GuiNavigationMode::ConstrainedOrbit;
            if other != mode && !orbit && ui.menu_row(label) {
                self.start(other, actions);
            }
        }
    }
    /// Free rotation shows its guide over the view: a ring, a cross and radial marks.
    pub(super) fn draw_guide(&self, ui: &Ui, center: [f32; 2], reach: f32) {
        if !self.is_rotating() {
            return;
        }
        let radius = reach * GUIDE_SHARE;
        record_orbit_guide(center, radius);
        draw_guide_ring(&ui.get_background_draw_list(), center, radius);
    }
}

fn draw_guide_ring(list: &imgui::DrawListMut<'_>, [x, y]: [f32; 2], radius: f32) {
    list.add_circle([x, y], radius, GUIDE_COLOR)
        .num_segments(64)
        .build();
    list.add_line([x - GUIDE_MARK, y], [x + GUIDE_MARK, y], GUIDE_COLOR)
        .build();
    list.add_line([x, y - GUIDE_MARK], [x, y + GUIDE_MARK], GUIDE_COLOR)
        .build();
    for [across, down] in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
        let outer = [x + across * radius, y + down * radius];
        let inner = [outer[0] - across * GUIDE_MARK, outer[1] - down * GUIDE_MARK];
        list.add_line(inner, outer, GUIDE_COLOR).build();
    }
}

fn record_orbit_guide([x, y]: [f32; 2], radius: f32) {
    let bounds = [x - radius, y - radius, x + radius, y + radius];
    crate::declarative::accessible_values::record_annotation(
        "Orbit Guide",
        "ring,cross,marks",
        bounds,
        None,
    );
}
fn pointer_pixel(ui: &Ui, request: &GuiFrameRequest) -> [i32; 2] {
    let scale = request.layout_scale();
    let [x, y] = ui.io().mouse_pos;
    [(x * scale[0]) as i32, (y * scale[1]) as i32]
}
pub(super) fn drag_command(mode: GuiNavigationMode, [dx, dy]: [f32; 2]) -> GuiViewCommand {
    match mode {
        GuiNavigationMode::Pan => GuiViewCommand::Pan([dx as i32, dy as i32]),
        GuiNavigationMode::Orbit => GuiViewCommand::Orbit {
            yaw: f64::from(dx) * ORBIT_PER_PIXEL,
            pitch: f64::from(dy) * ORBIT_PER_PIXEL,
        },
        GuiNavigationMode::ConstrainedOrbit => GuiViewCommand::Orbit {
            yaw: f64::from(dx) * ORBIT_PER_PIXEL,
            pitch: 0.,
        },
        _ => GuiViewCommand::Zoom(ZOOM_PER_PIXEL.powf(f64::from(dy))),
    }
}

#[cfg(test)]
#[path = "navigation_bar_tests.rs"]
mod tests;
