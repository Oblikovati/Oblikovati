// SPDX-License-Identifier: GPL-2.0-only
//! Present the main GUI and any detached document windows on the desktop thread.
use super::*;

impl NativeGui {
    pub(in crate::native) fn set_update_snapshot(
        &mut self,
        snapshot: oblikovati_gui::SoftwareUpdateSnapshot,
    ) {
        self.engine.set_update_snapshot(snapshot);
        self.parameter_changed = true;
        self.deadline = Some(Duration::ZERO);
    }
    pub(in crate::native) fn open_software_update(&mut self) {
        self.engine.open_software_update();
        self.parameter_changed = true;
        self.deadline = Some(Duration::ZERO);
    }
    pub(in crate::native) fn open_shell_panel(&mut self, kind: oblikovati_gui::ShellPanelKind) {
        self.engine.open_shell_panel(kind);
        self.parameter_changed = true;
        self.deadline = Some(Duration::ZERO);
    }
    pub(in crate::native) fn clear_document_area(&mut self) {
        self.document_area = None;
    }
    pub(in crate::native) fn home_in_front(&self) -> bool {
        self.engine.home_in_front()
    }
    pub(in crate::native) fn request_revolve(&mut self) {
        self.engine.request_revolve();
        self.deadline = Some(Duration::ZERO);
    }
    pub(in crate::native) fn request_extrusion(&mut self) {
        self.engine.request_extrusion();
        self.deadline = Some(Duration::ZERO);
    }
    pub(in crate::native) fn extrude_profile_target(
        &self,
    ) -> Option<oblikovati_gui::GuiExtrudeProfilePick> {
        self.extrude_profile_target
    }
    pub(in crate::native) fn reject_extrusion(
        &mut self,
        request: &oblikovati_gui::GuiExtrudePreview,
        cause: &str,
    ) {
        self.engine.reject_extrusion(request, cause);
        self.deadline = Some(Duration::ZERO);
    }
    pub(super) fn refresh_gui_resources(&mut self) -> Result<(), String> {
        let resources = self.engine.resources();
        if &self.textures == resources {
            return Ok(());
        }
        self.compiler = self.compiler.with_updated_resources(resources)?;
        self.textures = resources.clone();
        self.dirty = true;
        Ok(())
    }
}

#[cfg(target_os = "linux")]
impl NativeGui {
    pub(in crate::native) fn needs_immediate_preview_capture(
        &self,
        completed: Option<[u64; 4]>,
    ) -> bool {
        self.engine.needs_immediate_preview_capture(completed)
    }
    pub(in crate::native) fn note_presented_without_preview(
        &mut self,
        completed: Option<[u64; 4]>,
    ) {
        self.engine.note_presented_without_preview(completed);
    }
    pub(in crate::native) fn front_preview_changes(&self, commands: &GuiCommandState) -> bool {
        self.engine.front_preview_changes(commands)
    }
    pub(in crate::native) fn note_window_preview_pixels(
        &mut self,
        extent: [u32; 2],
        generations: [u64; 4],
        pixels: oblikovati_viewport::ViewportPreviewPixels<'_>,
    ) {
        self.engine
            .note_presented_window_preview(extent, generations, pixels);
    }
}

impl NativeHeadWindow {
    pub(in crate::native) fn apply_update_snapshot(
        &mut self,
        snapshot: oblikovati_gui::SoftwareUpdateSnapshot,
    ) {
        if let Some(gui) = self.gui.as_mut() {
            gui.set_update_snapshot(snapshot);
        } else {
            self.pending_update_snapshot = Some(snapshot);
        }
    }
    pub(in crate::native) fn wait_native_events(
        &mut self,
        timeout: Option<Duration>,
    ) -> Result<bool, String> {
        #[cfg(target_arch = "wasm32")]
        return {
            let _ = timeout;
            self.wake.consume()
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let windows = self.drawing_windows.targets();
            #[cfg(target_os = "linux")]
            let ready = match self.clipboard.endpoint() {
                Some(cb) => self
                    .view
                    .wait_events_for_windows_with_clipboard(&windows, &self.wake, cb, timeout),
                None => self
                    .view
                    .wait_events_for_windows(&windows, &self.wake, timeout),
            }?;
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            let ready = self
                .view
                .wait_events_for_windows(&windows, &self.wake, timeout)?;
            Ok(ready.worker_wake)
        }
    }
    pub(in crate::native) fn show_software_update_modal(&mut self) {
        if let Some(gui) = self.gui.as_mut() {
            gui.open_software_update();
        }
    }
    pub(in crate::native) fn show_shell_panel(&mut self, kind: oblikovati_gui::ShellPanelKind) {
        if let Some(gui) = self.gui.as_mut() {
            gui.open_shell_panel(kind);
        }
    }
    pub(in crate::native) fn show_sketch_panel(&mut self, kind: oblikovati_gui::SketchPanelKind) {
        if let Some(gui) = self.gui.as_mut() {
            gui.engine
                .open_sketch_panel(kind, oblikovati_command_core::ToolLaunchMode::Create);
        }
    }
    pub(in crate::native) fn poll_native_events(
        &mut self,
        limit: usize,
    ) -> Result<Vec<ViewportEvent>, String> {
        #[cfg(target_os = "linux")]
        self.clipboard.service_pending(limit);
        let queued = limit.min(self.injected_events.len());
        let mut events: Vec<_> = self.injected_events.drain(..queued).collect();
        if events.len() < limit {
            events.extend(self.view.poll_events(limit - events.len())?);
        }
        if std::mem::take(&mut self.exit_requested) {
            events.push(ViewportEvent::CloseRequested);
        }
        Ok(events)
    }
    pub(in crate::native) fn finish_native_window(&mut self) -> Result<(), String> {
        let profile_error = match (&mut self.gui, &self.ribbon_settings_directory) {
            (Some(gui), Some(directory)) => gui.save_profile(directory).err(),
            _ => None,
        };
        self.drawing_windows.close();
        self.gui.take();
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        self.accessibility.take();
        self.capture_requests.clear();
        #[cfg(target_os = "linux")]
        let clipboard = self.clipboard.handoff_on_shutdown();
        self.view.close();
        let mut errors = if self.validate_vulkan {
            self.runtime.validation_errors()?
        } else {
            Vec::new()
        };
        #[cfg(target_os = "linux")]
        errors.extend(clipboard.err());
        errors.extend(profile_error);
        if errors.is_empty() {
            return Ok(());
        }
        Err(format!(
            "head shutdown {errors:?}: expected saved workspace settings, completed clipboard retirement, and no renderer errors"
        ))
    }
    pub(in crate::native) fn advance_native_gui(
        &mut self,
        event: Option<&ViewportEvent>,
        commands: &mut GuiCommandState,
    ) -> Result<HeadGuiUpdate, String> {
        if self.gui.is_none() && event == Some(&ViewportEvent::CloseRequested) {
            return Ok(Default::default());
        }
        let extent = self.view.drawable_extent()?;
        self.publish_status_telemetry(event, extent, commands);
        let backing_scale = desktop_gui_scale(self.view.backing_scale(), commands.ui_scale);
        self.ensure_native_gui()?;
        #[cfg(target_os = "linux")]
        self.capture_pending_preview_if_needed(event, commands)?;
        let elapsed = self.gui_epoch.elapsed();
        let last_frame = self.gui.as_ref().and_then(|gui| gui.last_frame);
        let now = monotonic_gui_now(
            elapsed,
            last_frame,
            &mut self.input_batch_now,
            event.is_some(),
        );
        let notice = self.native_gui_notice()?;
        let gui = self.gui.as_mut().expect("initialized GUI");
        let previous_area = gui.document_area;
        let mut update = gui.step_scaled(
            now,
            extent,
            backing_scale,
            event,
            commands,
            notice.as_deref(),
        )?;
        if previous_area != gui.document_area
            && let Some((layout_extent, Some(area))) = gui.document_area
            && self.view.set_document_projection(layout_extent, area)?
        {
            // Annotation coordinates were prepared from the previous projection.
            gui.dirty = true;
            gui.deadline = Some(now);
            update.changed = true;
            update.deferred = true;
            update.wake_after = Some(Duration::ZERO);
        } else if gui.dirty {
            publish_gui(&mut self.view, gui, now, &mut update)?;
        }
        let drawing = self.drawing_windows.advance(
            &self.runtime,
            gui.engine.detached_drawings(),
            commands,
            now,
        );
        if let Some((document, cause)) = drawing.failure {
            self.command_notice =
                Some(crate::DesktopCommandNotice::DrawingWindowFailed { document, cause });
        }
        for id in drawing.restored {
            gui.engine.restore_detached_drawing(id);
            gui.parameter_changed = true;
            update.wake_after = Some(Duration::ZERO);
        }
        update.actions.extend(drawing.actions);
        self.pending_declarative_events
            .append(&mut update.declarative_events);
        update.wake_after = update
            .wake_after
            .into_iter()
            .chain(drawing.wake_after)
            .min();
        Ok(update)
    }

    #[cfg(target_os = "linux")]
    fn capture_pending_preview_if_needed(
        &mut self,
        event: Option<&ViewportEvent>,
        commands: &GuiCommandState,
    ) -> Result<(), String> {
        let Some(completed) = self.view.completed_generations() else {
            return Ok(());
        };
        let Some(gui) = self.gui.as_mut() else {
            return Ok(());
        };
        if !gui.needs_frame_pixels(Some(completed)) {
            return Ok(());
        }
        if !gui.front_preview_changes(commands) && !event_requires_preview_flush(event) {
            return Ok(());
        }
        let sampled = self
            .view
            .capture_preview_pixels(|extent, generations, pixels| {
                gui.note_window_preview_pixels(extent, generations, pixels);
            })?;
        if !sampled {
            gui.require_publication();
        }
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn event_requires_preview_flush(event: Option<&ViewportEvent>) -> bool {
    use oblikovati_viewport::{ViewportInput, ViewportKey};
    matches!(
        event,
        Some(
            ViewportEvent::CloseRequested
                | ViewportEvent::Input(
                    ViewportInput::Button { pressed: true, .. }
                        | ViewportInput::Key {
                            key: ViewportKey::Save,
                            pressed: true,
                        }
                        | ViewportInput::PhysicalKey { pressed: true, .. }
                )
        )
    )
}

pub(super) fn desktop_gui_scale(
    backing_scale: f32,
    options: Option<oblikovati_model::ui_scale::UiScaleOptions>,
) -> f32 {
    if cfg!(target_os = "linux")
        && backing_scale > 1.
        && options.is_some_and(|options| options.saved_font().is_none())
    {
        return 1. + (backing_scale - 1.) * 0.5;
    }
    backing_scale
}

fn monotonic_gui_now(
    elapsed: Duration,
    last_frame: Option<Duration>,
    input_batch_now: &mut Option<Duration>,
    has_event: bool,
) -> Duration {
    let floor = last_frame.map_or(elapsed, |previous| elapsed.max(previous));
    if has_event {
        let batch = match *input_batch_now {
            Some(previous) => floor.max(previous + Duration::from_millis(1)),
            None => floor,
        };
        *input_batch_now = Some(batch);
        batch
    } else {
        input_batch_now
            .take()
            .map_or(floor, |previous| floor.max(previous))
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::{desktop_gui_scale, monotonic_gui_now};
    use oblikovati_model::ui_scale::UiScaleOptions;
    use std::time::Duration;

    #[test]
    fn automatic_layout_softens_only_x11_upscaling() {
        let automatic = Some(UiScaleOptions::default());
        let explicit = Some(UiScaleOptions::new(1., 1.).unwrap());
        for (backing, layout) in [(0.75, 0.75), (1., 1.), (1.5, 1.25), (2., 1.5)] {
            assert_eq!(desktop_gui_scale(backing, automatic), layout);
            assert_eq!(desktop_gui_scale(backing, explicit), backing);
            assert_eq!(desktop_gui_scale(backing, None), backing);
        }
    }

    #[test]
    fn monotonic_gui_now_never_regresses_after_fast_input_batch() {
        let mut batch = None;
        let mut last_frame = None;
        for _ in 0..10 {
            let t = monotonic_gui_now(Duration::from_millis(100), last_frame, &mut batch, true);
            last_frame = Some(t);
        }
        assert_eq!(last_frame, Some(Duration::from_millis(109)));
        let flush = monotonic_gui_now(Duration::from_millis(101), last_frame, &mut batch, false);
        assert_eq!(flush, Duration::from_millis(109));
        last_frame = Some(flush);
        let next = monotonic_gui_now(Duration::from_millis(102), last_frame, &mut batch, false);
        assert_eq!(next, Duration::from_millis(109));
        let next_event =
            monotonic_gui_now(Duration::from_millis(103), last_frame, &mut batch, true);
        assert_eq!(next_event, Duration::from_millis(109));
    }
}
