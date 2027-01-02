// SPDX-License-Identifier: GPL-2.0-only
//! View navigation of [`DesktopRuntime`]: mouse gestures, the orientation control, and the
//! navigation bar all change the one camera of the workspace (#4308).

mod camera_math;
mod gestures;
mod held_command;
mod selection_view;

pub(super) use camera_math::ViewFrame;
pub(super) use gestures::ViewGestures;

use super::DesktopRuntime;
use oblikovati_api::types::{
    ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION,
};
use oblikovati_gui::{
    GuiCubeFace, GuiOrientCommand, GuiShellAction, GuiViewAxes, GuiViewCommand, GuiViewProjection,
};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportNavigation, ViewportPhysicalKey};
use oblikovati_workspace::{CameraState, DocumentFiles};

/// Part of the document area that the model fills after a fit.
const FIT_FILL: f64 = 0.9;
/// Number of views that View Previous can restore.
const VIEW_HISTORY_LIMIT: usize = 32;
/// Drawable size before the first frame.
const DEFAULT_EXTENT: [u32; 2] = [1280, 800];

/// Navigation state that is not part of a document.
#[derive(Default)]
pub(super) struct ViewNavigation {
    gestures: ViewGestures,
    history: Vec<CameraState>,
    marked: Option<CameraState>,
    /// The items that the orientation control keeps in the view; empty without a lock.
    locked: Vec<String>,
    /// Free part of the window for the model, as `[left, top, right, bottom]` in pixels.
    pub(super) document_area: Option<[u32; 4]>,
    /// The key that keeps a navigation command running until the user lets it go.
    held_key: Option<ViewportPhysicalKey>,
    /// The pointer is over a panel, thus the wheel belongs to the GUI.
    pub(super) gui_has_pointer: bool,
    /// A command such as Pan runs, thus a drag over the view belongs to it.
    pub(super) is_running: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Screen directions for the orientation control.
    pub(super) fn view_axes(&self) -> Option<GuiViewAxes> {
        camera_math::ViewFrame::of(self.workspace.camera()).map(|frame| frame.axes())
    }

    /// Apply a mouse gesture; `true` when the event must not go to other consumers.
    pub(super) fn try_route_navigation_event(&mut self, event: &ViewportEvent) -> bool {
        // A selection tool shares the middle button and the arrow keys with the view.
        self.try_route_view_tool(event)
            || self.try_route_pick_tool(event)
            || self.try_route_view_event(event)
    }

    fn try_route_view_event(&mut self, event: &ViewportEvent) -> bool {
        let navigation = &mut self.frame.navigation;
        if navigation.gui_has_pointer
            && !navigation.gestures.dragging()
            && matches!(event, ViewportEvent::Input(input) if !is_key(input))
        {
            return false;
        }
        let was_dragging = navigation.gestures.dragging();
        let command = navigation.gestures.command(event);
        if !was_dragging && self.frame.navigation.gestures.dragging() {
            self.remember_view();
        }
        let Some(command) = command else {
            return self.try_route_navigation_key(event);
        };
        self.navigate_view(command);
        true
    }

    /// Arrow keys turn the view when no command, no text field, no open list, and no chosen row of
    /// the browser uses them.
    fn try_route_navigation_key(&mut self, event: &ViewportEvent) -> bool {
        let Some(command) = gestures::arrow_navigation(event) else {
            return false;
        };
        let frame = &self.frame;
        let gui_has_keys = frame.want_text_input || frame.popup_open || frame.browser_has_arrows;
        if gui_has_keys || self.workspace.repl().active_tool().is_some() {
            return false;
        }
        self.navigate_view(command);
        true
    }

    fn navigate_view(&mut self, command: ViewportNavigation) {
        let extent = self.view_extent();
        let camera = self.workspace.camera();
        let next = match command {
            ViewportNavigation::Pan(pixels) => return self.pan_view(pixels.map(f64::from)),
            ViewportNavigation::Orbit { yaw, pitch } => camera_math::orbited(camera, yaw, pitch),
            ViewportNavigation::Zoom { factor, anchor } => {
                let anchor = anchor.map(|at| self.proportional_place(at));
                camera_math::zoomed(camera, factor, anchor, extent)
            }
            ViewportNavigation::Home { .. } => CameraState {
                optics: camera.optics,
                ..CameraState::default()
            },
            ViewportNavigation::Fit { .. } | ViewportNavigation::FitDepth => return,
        };
        self.show_view(next);
    }

    /// Move the model with the pointer, also in a window with two scales.
    pub(super) fn pan_view(&mut self, pixels: [f64; 2]) {
        let scales = self.window_scales();
        let pixels = [0, 1].map(|axis| pixels[axis] / scales[axis]);
        let next = camera_math::panned(self.workspace.camera(), pixels, self.view_extent());
        self.show_view(next);
    }

    /// Where the model point at a pixel is in a window without two scales.
    fn proportional_place(&self, at: [i32; 2]) -> [f64; 2] {
        let (scales, extent) = (self.window_scales(), self.view_extent());
        [0, 1].map(|axis| {
            let middle = f64::from(extent[axis]) / 2.0;
            middle + (f64::from(at[axis]) - middle) / scales[axis]
        })
    }

    /// Apply an action of the orientation control or the navigation bar.
    pub(super) fn try_view_shell_action(&mut self, action: &GuiShellAction) -> bool {
        match action {
            GuiShellAction::Home => self.show_home_view(),
            GuiShellAction::OrientView { command, fit, .. } => self.orient_view(*command, *fit),
            GuiShellAction::SetViewProjection(mode) => self.set_view_projection(*mode),
            GuiShellAction::ViewCommand(command) => self.run_view_command(command),
            _ => return false,
        }
        true
    }

    pub(super) fn show_home_view(&mut self) {
        self.remember_view();
        let shown = self.workspace.camera();
        let home = CameraState {
            orthographic: shown.orthographic,
            optics: shown.optics,
            ..CameraState::default()
        };
        self.show_view(home);
        self.fit_view();
        self.status_message = "Home view".into();
    }

    pub(super) fn orient_view(&mut self, command: GuiOrientCommand, fit: bool) {
        self.remember_view();
        let next = camera_math::oriented(self.workspace.camera(), command);
        self.show_view(next);
        if !self.show_locked_items() && fit {
            self.fit_view();
        }
    }

    /// Run a view command by its catalog ID.
    pub(super) fn try_view_command(&mut self, command_id: &str) -> bool {
        match command_id {
            "View.Home" | "view.home" | "View.Orient.Iso" => self.show_home_view(),
            "View.ZoomAll" | "View.FitAll" | "view.fit_all" => self.show_all(),
            "View.Previous" => self.show_previous_view(),
            _ => match cube_face(command_id) {
                Some(face) => self.orient_view(GuiOrientCommand::Face(face), true),
                None => return false,
            },
        }
        true
    }

    fn set_view_projection(&mut self, mode: GuiViewProjection) {
        self.workspace.set_camera_projection(match mode {
            GuiViewProjection::Orthographic => ORTHOGRAPHIC_PROJECTION,
            GuiViewProjection::Perspective => PERSPECTIVE_PROJECTION,
            GuiViewProjection::PerspectiveWithOrthoFaces => PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION,
        });
        self.sync_camera_from_workspace();
    }

    fn run_view_command(&mut self, command: &GuiViewCommand) {
        use GuiViewCommand as C;
        match command {
            C::Prompt(text) => self.show_view_prompt(*text),
            C::Pan(pixels) => self.navigate_view(ViewportNavigation::Pan(*pixels)),
            C::Zoom(factor) => self.navigate_view(ViewportNavigation::Zoom {
                factor: *factor,
                anchor: None,
            }),
            C::Orbit { yaw, pitch } => {
                self.navigate_view(ViewportNavigation::Orbit {
                    yaw: *yaw,
                    pitch: *pitch,
                });
            }
            C::Roll(angle) => self.show_view(camera_math::rolled(self.workspace.camera(), *angle)),
            C::MarkView => self.frame.navigation.marked = Some(self.workspace.camera().clone()),
            other => self.run_framing_command(other),
        }
    }

    /// Escape ends the navigation too, and a request for a feature goes on (scale-29).
    fn show_view_prompt(&mut self, prompt: Option<&str>) {
        let shown = prompt.or_else(|| self.feature_pick_prompt());
        self.status_message = shown.unwrap_or("Ready").to_owned();
    }

    fn run_framing_command(&mut self, command: &GuiViewCommand) {
        match command {
            GuiViewCommand::FitAll => self.show_all(),
            GuiViewCommand::Previous => self.show_previous_view(),
            GuiViewCommand::RestoreMarkedView => self.show_marked_view(),
            GuiViewCommand::ZoomWindow { corners, extent } => self.zoom_window(*corners, *extent),
            GuiViewCommand::ZoomSelected { .. } => {
                let zoomed = self.zoom_selected();
                self.finish_zoom_result(zoomed);
            }
            GuiViewCommand::ZoomFaceAt { pixel, .. } => {
                let zoomed = self.zoom_face_at(*pixel);
                self.finish_zoom_result(zoomed);
            }
            _ => {}
        }
    }

    fn finish_zoom_result(&mut self, zoomed: Result<(), String>) {
        if zoomed.is_ok() {
            self.status_message = "Ready".into();
            self.shell
                .request_action(GuiShellAction::ViewCommand(GuiViewCommand::Navigate(None)));
        }
        self.report_view(zoomed);
    }

    fn report_view(&mut self, shown: Result<(), String>) {
        if let Err(cause) = shown {
            self.status_message = cause;
        }
    }

    /// Fit the visible model, and keep the old view for View Previous.
    /// Show the full model, or the full sheet of the drawing in front.
    pub(super) fn show_all(&mut self) {
        if self.active_sheet().is_some() {
            self.frame.sheet_tool.fits = self.frame.sheet_tool.fits.wrapping_add(1);
            return;
        }
        self.remember_view();
        self.fit_view();
    }

    fn fit_view(&mut self) {
        let mirror = self.view_mirror();
        let has_curves = self.front_lines().has_curves;
        let curves = self.curve_outlines().into_iter();
        let curves = curves
            .filter(|_| has_curves)
            .flat_map(|(_, lines)| lines)
            .flatten();
        let curves = curves.map(|point| mirror.shown_point(point));
        let triangles = self.current_scene.triangles.iter();
        let points = triangles.flat_map(|t| t.positions.map(|point| point.map(f64::from)));
        let points = points.chain(curves);
        let points = points.chain(self.frame.sketches.model_points());
        let points = points.chain(self.point_cloud_corners()).collect();
        self.fit_points(points);
    }

    /// The part of the window without the ribbon and the panels: left, top, right, bottom.
    fn free_area(&self) -> [u32; 4] {
        let [width, height] = self.view_extent();
        let area = self.frame.navigation.document_area;
        area.unwrap_or([0, 0, width, height])
    }

    /// Fit `points` when the window does not show all of them now; else the view stays.
    pub(super) fn show_hidden_points(&mut self, points: Vec<[f64; 3]>) {
        let extent = self.view_extent();
        let [left, top, right, bottom] = self.free_area().map(i64::from);
        let is_visible = |point: &[f64; 3]| {
            let pixel = self.current_camera.model_pixel(*point, extent);
            pixel.ok().flatten().is_some_and(|[x, y]| {
                (left..right).contains(&i64::from(x)) && (top..bottom).contains(&i64::from(y))
            })
        };
        if !points.iter().all(is_visible) {
            self.fit_points(points);
        }
    }

    fn fit_points(&mut self, points: Vec<[f64; 3]>) {
        let extent = self.view_extent();
        let area = self.free_area();
        let camera = self.workspace.camera();
        let framed = camera_math::framed(camera, points.into_iter(), area, extent, FIT_FILL);
        if let Some(next) = framed {
            self.show_view(next);
        }
    }

    fn zoom_window(&mut self, corners: [[i32; 2]; 2], extent: [u32; 2]) {
        let [a, b] = corners.map(|corner| corner.map(f64::from));
        let share = [0, 1].map(|axis| (a[axis] - b[axis]).abs() / f64::from(extent[axis].max(1)));
        let factor = share[0].max(share[1]);
        if factor <= 0.0 {
            self.status_message = "Zoom Window: drag a rectangle that has an area".into();
            return;
        }
        self.remember_view();
        let centre = [0, 1].map(|axis| ((a[axis] + b[axis]) / 2.0) as i32);
        let middle = extent.map(|size| (size / 2) as i32);
        let shift = [middle[0] - centre[0], middle[1] - centre[1]];
        let centred = camera_math::panned(self.workspace.camera(), shift.map(f64::from), extent);
        self.show_view(camera_math::zoomed(&centred, factor, None, extent));
    }

    pub(super) fn show_previous_view(&mut self) {
        if self.active_sheet().is_some() {
            self.frame.sheet_tool.returns = self.frame.sheet_tool.returns.wrapping_add(1);
            return;
        }
        match self.frame.navigation.history.pop() {
            Some(camera) => self.show_view(self.with_present_looks(camera)),
            None => self.status_message = "View Previous: there is no earlier view".into(),
        }
    }

    fn show_marked_view(&mut self) {
        match self.frame.navigation.marked.clone() {
            Some(camera) => {
                self.remember_view();
                self.show_view(self.with_present_looks(camera));
            }
            None => self.status_message = "Restore View: no view is marked".into(),
        }
    }

    pub(super) fn remember_view(&mut self) {
        let camera = self.workspace.camera().clone();
        let history = &mut self.frame.navigation.history;
        if history.last() == Some(&camera) {
            return;
        }
        if history.len() == VIEW_HISTORY_LIMIT {
            history.remove(0);
        }
        history.push(camera);
    }

    pub(super) fn show_view(&mut self, camera: CameraState) {
        *self.workspace.camera_mut() = camera;
        self.sync_camera_from_workspace();
    }

    /// The camera that shows in `to` what `camera` shows in `from`; both are pixel rectangles.
    pub(super) fn view_in_area(
        &self,
        camera: &CameraState,
        from: [u32; 4],
        to: [u32; 4],
    ) -> CameraState {
        camera_math::moved_to_area(camera, [from, to], self.view_extent())
    }

    pub(super) fn view_extent(&self) -> [u32; 2] {
        self.frame.pick.extent.unwrap_or(DEFAULT_EXTENT)
    }
}

fn cube_face(command_id: &str) -> Option<GuiCubeFace> {
    let name = command_id.strip_prefix("View.")?;
    match name.strip_prefix("Orient.").unwrap_or(name) {
        "Front" => Some(GuiCubeFace::Front),
        "Back" => Some(GuiCubeFace::Back),
        "Left" => Some(GuiCubeFace::Left),
        "Right" => Some(GuiCubeFace::Right),
        "Top" => Some(GuiCubeFace::Top),
        "Bottom" => Some(GuiCubeFace::Bottom),
        _ => None,
    }
}

fn is_key(input: &ViewportInput) -> bool {
    !matches!(
        input,
        ViewportInput::Button { .. } | ViewportInput::Motion { .. } | ViewportInput::Wheel { .. }
    )
}
