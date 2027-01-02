// SPDX-License-Identifier: GPL-2.0-only
//! The orientation control: a small cube in the viewport's corner that shows and sets the view.
use crate::accessible_controls::AccessibleControls;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{MouseButton, StyleColor, Ui, WindowFlags};

#[path = "axis_triad.rs"]
mod axis_triad;
mod hotspots;
mod pick_arrows;
use hotspots::cube_hit;
use pick_arrows::{arrow_at, is_face_on, near};
#[path = "cube.rs"]
mod cube;
#[path = "drawing.rs"]
mod drawing;
use cube::{ShownFace, shown_faces};
#[path = "navigation_bar.rs"]
mod navigation_bar;
#[path = "navigation_wheel.rs"]
mod navigation_wheel;
use navigation_bar::NavigationBar;
pub(crate) use navigation_bar::ZoomAction;
pub use navigation_bar::{GuiNavigationMode, GuiViewCommand};
mod navigation_capsule;
#[path = "options.rs"]
mod options;
use drawing::{draw_compass, draw_control};
use oblikovati_api::wire::DisplayOptionsView;
use options::OrientationOptions;

#[derive(Clone, Copy, Debug)]
pub(crate) struct ViewControlVisibility {
    pub cube: bool,
    pub navigation: bool,
}

const CONTROL_WINDOW: &str = "##orientation-control";
const CONTROL_MENU: &str = "##orientation-menu";
const MARGIN: f32 = 8.;
/// The cube's half width, as a share of the control's side; the arrows use the rest.
const CUBE_SHARE: f32 = 64. / 240.;
const LABEL_SHOWS_FROM: f32 = 0.3;
const FACING_VIEWER: f32 = 0.02;
const FACE_ON: f32 = 0.999;
const ARROW_REACH: f32 = 9.;
const LOCK_CAPTION: &str = "Locked";
const LOCK_CAPTION_RISE: f32 = 4.;
/// The compass ring's distance outside the cube, past its arrows.
const COMPASS_REACH: f32 = 14.;

/// How the view looks at the model: unit vectors along the screen and toward the viewer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiViewAxes {
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub toward: [f32; 3],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiCubeFace {
    Front,
    Back,
    Right,
    Left,
    Top,
    Bottom,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiViewStep {
    Right,
    Left,
    Up,
    Down,
}
/// How the view projects the model; the hybrid keeps a face-on view flat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiViewProjection {
    #[default]
    Orthographic,
    Perspective,
    PerspectiveWithOrthoFaces,
}
impl GuiViewProjection {
    const ALL: [Self; 3] = [
        Self::Orthographic,
        Self::Perspective,
        Self::PerspectiveWithOrthoFaces,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Orthographic => "Orthographic",
            Self::Perspective => "Perspective",
            Self::PerspectiveWithOrthoFaces => "Perspective with Ortho Faces",
        }
    }
}
/// What a press on the control asks of the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiOrientCommand {
    Face(GuiCubeFace),
    /// Look from the corner of the current face on this side of the screen.
    Corner {
        right: bool,
        up: bool,
    },
    /// Model-space normal of an edge or corner picked from an oblique view.
    Bevel([i8; 3]),
    Step(GuiViewStep),
    Roll {
        clockwise: bool,
    },
}
impl GuiCubeFace {
    const ALL: [Self; 6] = [
        Self::Front,
        Self::Back,
        Self::Right,
        Self::Left,
        Self::Top,
        Self::Bottom,
    ];
    /// The name the face carries; example: `GuiCubeFace::Top.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Front => "Front",
            Self::Back => "Back",
            Self::Right => "Right",
            Self::Left => "Left",
            Self::Top => "Top",
            Self::Bottom => "Bottom",
        }
    }
    /// The model direction that points out of this face.
    pub fn normal(self) -> [f32; 3] {
        match self {
            Self::Front => [0., 0., 1.],
            Self::Back => [0., 0., -1.],
            Self::Right => [1., 0., 0.],
            Self::Left => [-1., 0., 0.],
            Self::Top => [0., 1., 0.],
            Self::Bottom => [0., -1., 0.],
        }
    }
    /// The direction its label reads along.
    fn reading(self) -> [f32; 3] {
        match self {
            Self::Back => [-1., 0., 0.],
            Self::Right => [0., 0., -1.],
            Self::Left => [0., 0., 1.],
            _ => [1., 0., 0.],
        }
    }
    /// The face a model direction points out of most.
    fn nearest(direction: [f32; 3]) -> Self {
        Self::ALL
            .into_iter()
            .max_by(|first, second| {
                dot(first.normal(), direction).total_cmp(&dot(second.normal(), direction))
            })
            .unwrap_or(Self::Front)
    }
    fn corners(self) -> [[f32; 3]; 4] {
        let normal = self.normal();
        let reading = self.reading();
        let upward = cross(normal, reading);
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(along, over)| {
            std::array::from_fn(|axis| normal[axis] + reading[axis] * along + upward[axis] * over)
        })
    }
}
fn dot(first: [f32; 3], second: [f32; 3]) -> f32 {
    (0..3).map(|axis| first[axis] * second[axis]).sum()
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
/// Where each of the control's parts sits inside its window, by the window's side.
/// Example: `GuiOrientationLayout::for_side(110.).home` for the Home action's centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiOrientationLayout {
    pub center: [f32; 2],
    pub half: f32,
    pub home: [f32; 2],
    pub menu: [f32; 2],
    pub step_right: [f32; 2],
    pub step_left: [f32; 2],
    pub step_up: [f32; 2],
    pub step_down: [f32; 2],
    pub roll_upper: [f32; 2],
    pub roll_lower: [f32; 2],
}
impl GuiOrientationLayout {
    /// Computes the ViewCube and navigation button positions for a square widget of length `side`.
    pub fn for_side(side: f32) -> Self {
        let middle = side / 2.;
        let half = side * CUBE_SHARE;
        let beyond = half + ARROW_REACH + 2.;
        Self {
            center: [middle, middle],
            half,
            home: [ARROW_REACH, ARROW_REACH],
            menu: [side - ARROW_REACH, side - ARROW_REACH],
            step_right: [middle + beyond, middle],
            step_left: [middle - beyond, middle],
            step_up: [middle, middle - beyond],
            step_down: [middle, middle + beyond],
            roll_upper: [side - ARROW_REACH, ARROW_REACH],
            roll_lower: [side - ARROW_REACH, ARROW_REACH * 3.2],
        }
    }
}
#[derive(Default)]
pub(crate) struct OrientationControl {
    options: OrientationOptions,
    projection: GuiViewProjection,
    navigation: NavigationBar,
    chrome_alpha: f32,
    fading: bool,
}
impl OrientationControl {
    pub(crate) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.options.register_dockable(registry)?;
        self.navigation.register_dockable(registry)
    }
    pub(crate) fn set_suspended(&mut self, suspended: bool) {
        if suspended {
            self.chrome_alpha = 0.;
            self.fading = false;
        }
        self.options.set_suspended(suspended);
        self.navigation.set_suspended(suspended);
    }
    /// Draw over a part's view; example: each frame, once the document area is known.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        icons: &crate::icons::GuiRibbonIcons,
        request: &crate::GuiFrameRequest,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
        vis: ViewControlVisibility,
    ) {
        let Some(axes) = active_model_axes(&request.commands) else {
            return self.set_suspended(true);
        };
        self.set_suspended(false);
        axis_triad::draw(ui, area, &axes);
        let p = self.view_placement(area, vis);
        self.draw_cube_panel(ui, &request.commands, &axes, (&p, vis.cube), actions);
        self.finish_overlays(ui, icons, request, (area, p.bar, vis.navigation), actions);
    }

    fn view_placement(
        &self,
        area: WorkspaceArea,
        vis: ViewControlVisibility,
    ) -> navigation_capsule::ViewControlPlacement {
        navigation_capsule::ViewControlPlacement::new(
            area,
            self.options.corner(),
            self.options.side(),
            vis,
        )
    }

    fn draw_cube_panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        axes: &GuiViewAxes,
        (p, visible): (&navigation_capsule::ViewControlPlacement, bool),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !visible {
            (self.chrome_alpha, self.fading) = (0., false);
            return;
        }
        let (pos, side) = (p.cube, p.side);
        let _min = ui.push_style_var(imgui::StyleVar::WindowMinSize([1., 1.]));
        let _pad = ui.push_style_var(imgui::StyleVar::WindowPadding([0., 0.]));
        crate::widget_abi::window_geometry(ui, pos, [side, side], imgui::Condition::Always);
        ui.window(CONTROL_WINDOW)
            .flags(control_flags())
            .build(|| self.draw_cube_body(ui, state, axes, (pos, side), actions));
    }

    fn finish_overlays(
        &mut self,
        ui: &Ui,
        icons: &crate::icons::GuiRibbonIcons,
        req: &crate::GuiFrameRequest,
        (area, bar, show_nav): (WorkspaceArea, [[f32; 2]; 2], bool),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if show_nav {
            self.navigation_bar(ui, icons, req, bar, actions);
        }
        self.navigation.take_requests(actions);
        self.navigation.follow_view(ui, req, actions);
        let center = [(area.left + area.right) / 2., (area.top + area.bottom) / 2.];
        let reach = (area.right - area.left).min(area.bottom - area.top);
        self.navigation.draw_guide(ui, center, reach);
        self.navigation.rotate_dialog(ui, &req.commands, actions);
        self.navigation.wheel_panel(ui, &req.commands, actions);
        self.options.panel(ui);
    }
    /// Available with something to lock to; once locked, it stays to let the lock go.
    fn lock_row(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let locked = state.orientation_selection_locked;
        let row = ui
            .menu_row_config("Lock to Current Selection")
            .selected(locked)
            .enabled(state.orientation_selection_available || locked)
            .build();
        if row {
            actions.push(GuiShellAction::SetOrientationSelectionLock(!locked));
        }
    }
    fn context_menu(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_menu) = ui.popup_menu(CONTROL_MENU) else {
            return;
        };
        self.draw_context_menu_items(ui, state, actions);
    }
    /// A frame must follow so the dialog opens without waiting for an event.
    pub(crate) fn needs_frame(&self) -> bool {
        self.fading || self.options.needs_frame() || self.navigation.needs_frame()
    }
    /// A navigation command is running, so a click on the view belongs to it.
    pub(crate) fn owns_view_clicks(&self) -> bool {
        self.navigation.is_running()
    }
    /// The navigation wheel was used and closed, so the viewport context menu can repeat it.
    pub(crate) fn can_repeat_wheel(&self) -> bool {
        self.navigation.can_repeat_wheel()
    }
    /// Reopen the navigation wheel from the viewport context menu.
    pub(crate) fn repeat_wheel(&mut self) {
        self.navigation.repeat_wheel();
    }
    #[cfg(test)]
    pub(crate) fn open_test_dialogs(&mut self) {
        self.options.request();
        self.navigation.open_test_wheel();
    }
}
/// Listed as observed; no view definition can be stored in this build.
fn muted_row(ui: &Ui, label: &str) {
    let _muted = ui.begin_disabled(true);
    ui.menu_row(label);
}
fn control_flags() -> WindowFlags {
    WindowFlags::NO_DECORATION
        | WindowFlags::NO_BACKGROUND
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_NAV
        | WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS
}
mod cube_window;
fn active_model_axes(state: &GuiCommandState) -> Option<GuiViewAxes> {
    let axes = state.view_axes?;
    let model = matches!(
        state.authoring,
        crate::GuiAuthoringContext::Part | crate::GuiAuthoringContext::Sketch
    ) || state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY);
    model.then_some(axes)
}
fn press(
    local: [f32; 2],
    axes: &GuiViewAxes,
    layout: &GuiOrientationLayout,
    picked: Option<GuiOrientCommand>,
    options: &OrientationOptions,
    actions: &mut Vec<GuiShellAction>,
) {
    if near(local, layout.home) {
        return actions.push(GuiShellAction::Home);
    }
    if let Some(command) = arrow_at(local, axes, layout).or(picked) {
        let action = GuiShellAction::OrientView {
            command,
            fit: options.fits_on_change(),
            animate: options.animates_transitions(),
        };
        actions.push(action);
    }
}
impl OrientationControl {
    pub(crate) fn show_options(&mut self, options: &DisplayOptionsView) {
        self.options.show(options);
    }
    pub(crate) fn write_options(&self, options: &mut DisplayOptionsView) {
        self.options.write_into(options);
    }
}
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
