// SPDX-License-Identifier: GPL-2.0-only
//! The sheet, the tab, and the tab menu of one drawing in its own window (#4421).
//!
//! Dear ImGui draws one window for each context, thus each drawing window has its own context.
//! That context is active only between two frames of the main window.

use super::drawing_sheet::SheetView;
use crate::accessibility::{GuiAccessibleWidget, begin_frame_capture, finish_frame_capture};
use crate::accessible_controls::AccessibleControls;
use crate::application::{document_creation::workspaces::WorkspaceArea, document_tabs::TabMenu};
use crate::{GuiCommandState, GuiFrame, GuiInputEvent, GuiShellAction, GuiTextureResources};
use imgui::{Condition, Context, SuspendedContext, Ui, WindowFlags, sys};
use oblikovati_api::wire::{ActivateDocumentArgs, DocumentInfo};

#[cfg(test)]
#[path = "detached_drawing_tests.rs"]
mod tests;

/// The picture of one drawing window and what the user did in it.
pub struct GuiDetachedDrawingFrame {
    pub draws: GuiFrame,
    pub actions: Vec<GuiShellAction>,
    /// The controls of this window for a screen reader, in pixels of the window.
    pub accessible_widgets: Vec<GuiAccessibleWidget>,
}

/// The size and the pixel density of a drawing window, and the time since its last frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiDrawingWindowFrame {
    pub extent: [u32; 2],
    pub backing_scale: f32,
    pub delta_seconds: f32,
}

/// The controls of one drawing window.
pub struct GuiDetachedDrawing {
    document: u64,
    menu: TabMenu,
    sheet_view: SheetView,
    context: Option<SuspendedContext>,
    resources: GuiTextureResources,
    raster_scale: f32,
}

impl GuiDetachedDrawing {
    /// Prepare the controls for the drawing `document`.
    ///
    /// ```
    /// let drawing = oblikovati_gui::GuiDetachedDrawing::new(7).unwrap();
    /// drop(drawing);
    /// ```
    pub fn new(document: u64) -> Result<Self, String> {
        let _restore = RestorePrimaryContext::park();
        let mut context = crate::context_owner::create_owner_context()?;
        let atlas = crate::engine::configure_owner_context(&mut context)?;
        Ok(Self {
            document,
            menu: TabMenu::default(),
            sheet_view: SheetView::default(),
            resources: GuiTextureResources::new(atlas, [])?,
            raster_scale: 1.,
            context: Some(context.suspend()),
        })
    }

    /// Draw the window after the frame of the main window.
    ///
    /// ```
    /// use oblikovati_gui::{GuiCommandState, GuiDetachedDrawing, GuiDrawingWindowFrame};
    /// let mut drawing = GuiDetachedDrawing::new(7).unwrap();
    /// let window = GuiDrawingWindowFrame { extent: [640, 480], backing_scale: 1., delta_seconds: 0.016 };
    /// let closed = drawing.frame(window, &GuiCommandState::default(), &[]);
    /// assert!(closed.is_err());
    /// ```
    pub fn frame(
        &mut self,
        window: GuiDrawingWindowFrame,
        state: &GuiCommandState,
        events: &[GuiInputEvent],
    ) -> Result<GuiDetachedDrawingFrame, String> {
        let scale = window.backing_scale * state.ui_scale.unwrap_or_default().font();
        crate::ui_scale::check_font_pixels(scale)?;
        let row = state.documents.iter().find(|row| row.id == self.document);
        let row = row.ok_or_else(|| {
            let id = self.document;
            format!("drawing window of document {id}: expected an open drawing")
        })?;
        let _restore = RestorePrimaryContext::park();
        let mut context = activate(&mut self.context)?;
        let drawn = self
            .fit_font(&mut context, scale)
            .and_then(|()| self.draw(&mut context, (window, scale), (state, row), events));
        self.context = Some(context.suspend());
        drawn
    }

    fn fit_font(&mut self, context: &mut Context, scale: f32) -> Result<(), String> {
        if self.raster_scale == scale {
            return Ok(());
        }
        let atlas = crate::ui_scale::rebuild_font_atlas(context, scale);
        self.resources = self.resources.with_font(atlas)?;
        self.raster_scale = scale;
        Ok(())
    }

    fn draw(
        &mut self,
        context: &mut Context,
        (window, scale): (GuiDrawingWindowFrame, f32),
        (state, row): (&GuiCommandState, &DocumentInfo),
        events: &[GuiInputEvent],
    ) -> Result<GuiDetachedDrawingFrame, String> {
        prepare(context, (window, scale), state, events);
        let size = context.io().display_size;
        let mut actions = Vec::new();
        let told = begin_frame_capture();
        let ui = context.frame();
        crate::widget_abi::window_geometry(ui, [0.; 2], size, Condition::Always);
        ui.window("##detached-drawing")
            .flags(
                WindowFlags::NO_DECORATION
                    | WindowFlags::NO_MOVE
                    | WindowFlags::NO_DOCKING
                    | WindowFlags::NO_SAVED_SETTINGS
                    | WindowFlags::NO_SCROLL_WITH_MOUSE
                    | WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS,
            )
            .build(|| self.tab_and_sheet(ui, size, (state, row), &mut actions));
        let properties = self.menu.properties.panel(ui, state);
        let accessible_widgets = finish_frame_capture(told, [scale; 2]);
        let draws = context.render();
        properties?;
        let draws = crate::snapshot::capture_frame(draws, window.extent, &self.resources)?;
        Ok(GuiDetachedDrawingFrame {
            draws,
            actions,
            accessible_widgets,
        })
    }

    fn tab_and_sheet(
        &mut self,
        ui: &Ui,
        size: [f32; 2],
        (state, row): (&GuiCommandState, &DocumentInfo),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(_bar) = ui.tab_bar("##detached-tabs") {
            let _tab = ui.page_tab(&row.name);
            self.menu.popup(ui, state, row, actions);
        }
        let area = WorkspaceArea {
            left: 0.,
            top: ui.cursor_screen_pos()[1],
            right: size[0],
            bottom: size[1],
        };
        let mut on_sheet = Vec::new();
        self.sheet_view
            .show(ui, (area, row.id), state, &mut on_sheet);
        let clicked = ui.is_window_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Left);
        if clicked && state.document != Some(row.id) {
            // The first click gives the browser and the ribbon to the drawing.
            let id = row.id;
            actions.push(GuiShellAction::ActivateDocument(ActivateDocumentArgs {
                id,
            }));
            return;
        }
        actions.extend(on_sheet);
    }
}

impl Drop for GuiDetachedDrawing {
    fn drop(&mut self) {
        let _restore = RestorePrimaryContext::park();
        // imgui-rs 0.12 ends the current frame when any context drops.
        drop(self.context.take());
    }
}

fn prepare(
    context: &mut Context,
    (window, scale): (GuiDrawingWindowFrame, f32),
    state: &GuiCommandState,
    events: &[GuiInputEvent],
) {
    if let Some(theme) = &state.theme {
        crate::theme::apply_chrome_theme(&mut context.style_mut().colors, theme.palette());
    }
    let io = context.io_mut();
    io.display_size = window.extent.map(|value| value as f32 / scale);
    io.display_framebuffer_scale = [scale; 2];
    io.delta_time = window.delta_seconds;
    for event in events {
        crate::input::apply_input(io, event, [scale; 2]);
    }
}

fn activate(context: &mut Option<SuspendedContext>) -> Result<Context, String> {
    let parked = context
        .take()
        .ok_or("drawing window: expected a parked GUI context")?;
    parked.activate().map_err(|parked| {
        *context = Some(parked);
        "drawing window: expected no other active GUI context".to_owned()
    })
}

/// Takes the context of the main window away, and gives it back at the end of the scope.
struct RestorePrimaryContext {
    primary: *mut sys::ImGuiContext,
    #[cfg(test)]
    _lease: crate::test_context::TestContextLease,
}

impl RestorePrimaryContext {
    fn park() -> Self {
        #[cfg(test)]
        let _lease = crate::test_context::acquire();
        // SAFETY: all contexts belong to the one GUI thread, and the main frame has ended.
        let primary = unsafe { sys::igGetCurrentContext() };
        unsafe { sys::igSetCurrentContext(std::ptr::null_mut()) };
        Self {
            primary,
            #[cfg(test)]
            _lease,
        }
    }
}

impl Drop for RestorePrimaryContext {
    fn drop(&mut self) {
        // SAFETY: the main window keeps its context alive longer than any drawing frame.
        unsafe { sys::igSetCurrentContext(self.primary) };
    }
}
