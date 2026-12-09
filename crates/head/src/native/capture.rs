// SPDX-License-Identifier: GPL-2.0-only
use super::*;
impl NativeHeadWindow {
    /// Write the current composed image using the window's capture destination.
    /// Example: `window.capture_window_png(path)?`.
    pub fn capture_window_png(
        &mut self,
        path: &std::path::Path,
    ) -> Result<oblikovati_viewport::ViewportCapture, String> {
        let capture = self.view.capture()?;
        self.capture_files.write_capture(path, &capture)?;
        Ok(capture)
    }
    pub(super) fn capture_diag_summary(&self) -> String {
        let gens = self.view.completed_generations();
        let Some((compiler, frame)) = self.gui.as_ref().and_then(|gui| gui.diag_draws()) else {
            return format!("draws=none gens={gens:?}");
        };
        let indices: usize = frame.batches.iter().map(|b| b.indices.len()).sum();
        #[cfg(not(target_arch = "wasm32"))]
        let off = probe_offscreen_gui(&self.runtime, compiler, frame, self.preview_background);
        #[cfg(target_arch = "wasm32")]
        let off = {
            let _ = compiler;
            "wasm".to_owned()
        };
        format!(
            "draws=({:?},batches={},idx={indices}) gens={gens:?} off={off}",
            frame.extent,
            frame.batches.len()
        )
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn probe_offscreen_gui(
    runtime: &ViewportRuntime,
    compiler: &oblikovati_viewport::GuiFrameCompiler,
    frame: &oblikovati_viewport::GuiFrame,
    bg: Option<oblikovati_viewport::ViewportBackground>,
) -> String {
    let Ok(mut view) = runtime.open_offscreen(frame.extent) else {
        return "open_err".into();
    };
    let empty = ViewportScene {
        background: [0.0137, 0.0137, 0.0176],
        triangles: Vec::new(),
    };
    let _ = view.submit(&empty);
    let _ = bg.map(|bg| view.set_background(bg));
    if let Err(err) = view.submit_gui_frame(compiler, frame) {
        return format!("submit_err({err})");
    }
    view.redraw().map_or_else(
        |e| format!("redraw_err({e})"),
        |c| summarize_probe_pixels(&c.rgba),
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn summarize_probe_pixels(rgba: &[u8]) -> String {
    let first = rgba.get(0..4).unwrap_or(&[]);
    let mid = rgba.get(rgba.len() / 2..rgba.len() / 2 + 4).unwrap_or(&[]);
    let distinct = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .step_by(37)
        .filter(|px| **px != [31, 31, 36, 255])
        .count();
    format!("non_clear={distinct} first={first:?} mid={mid:?}")
}
impl NativeHeadWindow {
    pub(super) fn present_native_frame(&mut self) -> Result<HeadPresentation, String> {
        #[cfg(target_arch = "wasm32")]
        {
            let completed = self.view.present_frame()?;
            return self.finish_native_presentation(completed);
        }
        #[cfg(target_os = "linux")]
        if self.capture_requests.is_empty() {
            let last = self.view.completed_generations();
            let completed = match self
                .gui
                .as_mut()
                .filter(|gui| gui.needs_immediate_preview_capture(last))
            {
                Some(gui) => self
                    .view
                    .present_with_preview(|extent, generations, pixels| {
                        gui.note_window_preview_pixels(extent, generations, pixels);
                    }),
                None => self.present_without_preview_capture(),
            }?;
            return self.finish_native_presentation(completed);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let ViewportPresentation::Completed(capture) = self.view.present()? else {
                return self.finish_native_presentation(false);
            };
            let completed = self.finish_native_presentation(true)?;
            if let Some(gui) = &mut self.gui {
                gui.note_presented_frame(&capture);
            }
            self.publish_window_captures(&capture)?;
            Ok(completed)
        }
    }

    #[cfg(target_os = "linux")]
    fn present_without_preview_capture(&mut self) -> Result<bool, String> {
        let completed = self.view.present_without_capture()?;
        if completed && let Some(gui) = &mut self.gui {
            gui.note_presented_without_preview(self.view.completed_generations());
        }
        Ok(completed)
    }

    fn finish_native_presentation(&mut self, completed: bool) -> Result<HeadPresentation, String> {
        self.refresh_title()?;
        if completed {
            self.note_orientation_presented();
            self.note_spatial_source_presented();
            return Ok(HeadPresentation::Completed);
        }
        if let Some(gui) = &mut self.gui {
            gui.require_publication();
        }
        Ok(HeadPresentation::SurfaceChanged)
    }

    fn publish_window_captures(
        &mut self,
        capture: &oblikovati_viewport::ViewportCapture,
    ) -> Result<(), String> {
        for request in std::mem::take(&mut self.capture_requests) {
            let outcome = matching_capture_extent(&request, capture)
                .and_then(|()| self.capture_files.write_capture(&request.path, capture));
            if let Err(cause) = outcome {
                self.show_command_notice(crate::DesktopCommandNotice::WindowCaptureFailed {
                    path: request.path,
                    cause,
                })?;
            }
        }
        Ok(())
    }
}
fn matching_capture_extent(
    request: &crate::WindowCaptureJob,
    capture: &oblikovati_viewport::ViewportCapture,
) -> Result<(), String> {
    if request.extent != capture.extent {
        return Err(format!(
            "window capture path {:?}, extent {:?}: expected the requested drawable size {:?}; request a new capture after resize",
            request.path, capture.extent, request.extent
        ));
    }
    Ok(())
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests;
