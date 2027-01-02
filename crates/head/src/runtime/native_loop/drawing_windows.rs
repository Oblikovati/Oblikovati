// SPDX-License-Identifier: GPL-2.0-only
//! The native windows of the drawings that the user moved out of the tab strip (#4421).

use super::{
    DesktopRuntime, EVENT_POLL_LIMIT,
    drawing_accessibility::window_semantics,
    platform::{
        PlatformAccessibility, follow_window_focus, open_drawing_viewport, update_accessibility,
    },
};
use crate::runtime::input_routing::viewport_event_to_gui;
use oblikovati_gui::{
    GuiCommandState, GuiDetachedDrawing, GuiDrawingWindowFrame, GuiFrame, GuiShellAction,
};
use oblikovati_viewport::{
    GuiFrameCompiler, Viewport, ViewportEvent, ViewportGuiSubmission, ViewportInput,
    ViewportRuntime, ViewportScene,
};
use oblikovati_workspace::DocumentFiles;
use std::collections::{BTreeMap, btree_map::Entry};

const NEW_WINDOW_EXTENT: [u32; 2] = [960, 720];

/// One window for each detached drawing. The windows close before their renderer.
#[derive(Default)]
pub(in crate::runtime) struct DrawingWindows(BTreeMap<u64, DrawingWindow>);

/// What the user did in one window during one step.
#[derive(Default)]
struct WindowInput {
    closed: bool,
    actions: Vec<GuiShellAction>,
    keys: Vec<ViewportEvent>,
}

impl DrawingWindows {
    /// Open, draw, and close the windows to agree with the tab strip.
    ///
    /// Example: `windows.step(&mut desktop, &renderer, dt)` after the frame of the main window.
    pub(in crate::runtime) fn step<F: DocumentFiles>(
        &mut self,
        desktop: &mut DesktopRuntime<F>,
        renderer: &ViewportRuntime,
        delta_seconds: f32,
    ) {
        let detached = desktop.shell().detached_drawings().to_vec();
        self.0.retain(|id, _| detached.contains(id));
        if detached.is_empty() {
            return;
        }
        desktop.refresh_shown_sheets();
        let state = desktop.build_frame_commands();
        for id in detached {
            let input = self.step_window(id, renderer, &state, delta_seconds);
            self.apply(desktop, id, input);
        }
    }

    /// Tells if the active document is in a window of its own, thus not in the main window.
    ///
    /// Example: `windows.hold(desktop.active_document_number())`.
    pub(in crate::runtime) fn hold(&self, active: Option<u64>) -> bool {
        active.is_some_and(|id| self.0.contains_key(&id))
    }

    /// The open windows, to wait for their events.
    ///
    /// Example: `main.wait_events_for_windows(&windows.views(), &wake, None)?`.
    pub(super) fn views(&self) -> Vec<&Viewport> {
        self.0.values().map(|window| &window.view).collect()
    }

    fn step_window(
        &mut self,
        id: u64,
        renderer: &ViewportRuntime,
        state: &GuiCommandState,
        delta_seconds: f32,
    ) -> Result<WindowInput, String> {
        let name = state.documents.iter().find(|row| row.id == id);
        let name = &name
            .ok_or_else(|| format!("drawing window {id}: expected an open document"))?
            .name;
        let window = match self.0.entry(id) {
            Entry::Occupied(open) => open.into_mut(),
            Entry::Vacant(new) => new.insert(DrawingWindow::open(renderer, id, name)?),
        };
        window.show_title(name)?;
        window.step(state, delta_seconds)
    }

    /// A window that closes or fails gives its tab back to the main window.
    fn apply<F: DocumentFiles>(
        &mut self,
        desktop: &mut DesktopRuntime<F>,
        id: u64,
        input: Result<WindowInput, String>,
    ) {
        let input = input.unwrap_or_else(|cause| {
            desktop.status_message = cause;
            WindowInput {
                closed: true,
                ..WindowInput::default()
            }
        });
        if input.closed {
            self.0.remove(&id);
            desktop.shell_mut().restore_detached_drawing(id);
            return;
        }
        desktop.take_drawing_window_input(id, input.actions, input.keys);
    }

    #[cfg(test)]
    pub(in crate::runtime) fn open_windows(&self) -> Vec<u64> {
        self.0.keys().copied().collect()
    }

    #[cfg(test)]
    pub(in crate::runtime) fn view(&mut self, id: u64) -> Option<&mut Viewport> {
        self.0.get_mut(&id).map(|window| &mut window.view)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The next frame of the main window does the actions as if its own tab strip sent them.
    /// The shortcuts work on the active document, thus only an active drawing sends its keys.
    fn take_drawing_window_input(
        &mut self,
        id: u64,
        actions: Vec<GuiShellAction>,
        keys: Vec<ViewportEvent>,
    ) {
        for action in actions {
            self.shell.request_action(action);
        }
        if self.active_document_number() == Some(id) {
            self.frame.pending_events.extend(keys);
        }
    }
}

struct DrawingWindow {
    view: Viewport,
    gui: GuiDetachedDrawing,
    compiler: Option<GuiFrameCompiler>,
    accessibility: PlatformAccessibility,
    document: u64,
    title: String,
    /// The picture on the screen. An equal frame needs no second presentation.
    shown: Option<GuiFrame>,
}

impl DrawingWindow {
    fn open(renderer: &ViewportRuntime, id: u64, title: &str) -> Result<Self, String> {
        let (mut view, accessibility) = open_drawing_viewport(renderer, title, NEW_WINDOW_EXTENT)?;
        view.submit(&ViewportScene {
            background: [0.; 3],
            dotted_faces: Default::default(),
            edge_colors: Default::default(),
            triangles: Vec::new(),
        })?;
        Ok(Self {
            view,
            gui: GuiDetachedDrawing::new(id)?,
            compiler: None,
            accessibility,
            document: id,
            title: title.to_owned(),
            shown: None,
        })
    }

    fn show_title(&mut self, title: &str) -> Result<(), String> {
        if self.title != title {
            self.view.set_title(title)?;
            title.clone_into(&mut self.title);
        }
        Ok(())
    }

    fn step(&mut self, state: &GuiCommandState, delta_seconds: f32) -> Result<WindowInput, String> {
        let events = self.take_events()?;
        let closed = events.contains(&ViewportEvent::CloseRequested);
        if closed || !self.view.is_presentable() {
            return Ok(WindowInput {
                closed,
                ..WindowInput::default()
            });
        }
        if events.iter().any(damages_picture) {
            self.shown = None;
        }
        let actions = self.render_drawing_frame(state, delta_seconds, &events)?;
        let keys = events.into_iter().filter(is_key).collect();
        Ok(WindowInput {
            closed: false,
            actions,
            keys,
        })
    }

    fn render_drawing_frame(
        &mut self,
        state: &GuiCommandState,
        delta_seconds: f32,
        events: &[ViewportEvent],
    ) -> Result<Vec<GuiShellAction>, String> {
        let window = GuiDrawingWindowFrame {
            extent: self.view.drawable_extent()?,
            backing_scale: self.view.backing_scale(),
            delta_seconds,
        };
        let gui_events: Vec<_> = events.iter().flat_map(viewport_event_to_gui).collect();
        let frame = self.gui.frame(window, state, &gui_events)?;
        let semantics = window_semantics(&self.title, &frame.accessible_widgets);
        let active = state.document == Some(self.document);
        update_accessibility(&mut self.accessibility, &self.view, semantics, active)?;
        self.present(frame.draws)?;
        Ok(frame.actions)
    }

    fn take_events(&mut self) -> Result<Vec<ViewportEvent>, String> {
        let events = self.view.poll_events(EVENT_POLL_LIMIT)?;
        for event in &events {
            follow_window_focus(&mut self.accessibility, event);
        }
        Ok(events)
    }

    fn present(&mut self, frame: GuiFrame) -> Result<(), String> {
        if self.shown.as_ref() == Some(&frame) {
            return Ok(());
        }
        let compiler = match self.compiler.take() {
            Some(known) if self.shown_resources() == Some(&frame.resources) => known,
            Some(known) => known.with_updated_resources(&frame.resources)?,
            None => GuiFrameCompiler::with_resources(&frame.resources)?,
        };
        let submitted = self.view.submit_gui_frame_checked(&compiler, &frame);
        self.compiler = Some(compiler);
        let accepted = matches!(submitted?, ViewportGuiSubmission::Accepted);
        let complete = accepted && present_view(&mut self.view)?;
        self.shown = complete.then_some(frame);
        Ok(())
    }

    fn shown_resources(&self) -> Option<&oblikovati_gui::GuiTextureResources> {
        self.shown.as_ref().map(|frame| &frame.resources)
    }
}

/// `false` says that the window changed its size during the frame.
#[cfg(target_os = "linux")]
fn present_view(view: &mut Viewport) -> Result<bool, String> {
    view.present_without_capture()
}

#[cfg(not(target_os = "linux"))]
fn present_view(view: &mut Viewport) -> Result<bool, String> {
    let presented = view.present()?;
    Ok(matches!(
        presented,
        oblikovati_viewport::ViewportPresentation::Completed(_)
    ))
}

/// Tells if the screen lost the picture of the window.
///
/// Example: `damages_picture(&ViewportEvent::Expose)` is true, a pointer move is not.
pub(super) fn damages_picture(event: &ViewportEvent) -> bool {
    matches!(
        event,
        ViewportEvent::Resized(_) | ViewportEvent::Mapped(true) | ViewportEvent::Expose
    )
}

fn is_key(event: &ViewportEvent) -> bool {
    matches!(
        event,
        ViewportEvent::Input(ViewportInput::PhysicalKey { .. } | ViewportInput::Key { .. })
    )
}
