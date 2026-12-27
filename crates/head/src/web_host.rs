// SPDX-License-Identifier: GPL-2.0-only
//! Step-driven browser desktop host running the canonical `DesktopRuntime` and `GuiFrameEngine`
//! over a worker-owned WebGPU viewport (`#4308`, `#4326`).

use crate::{
    runtime::{DesktopRuntime, view_upload::upload_viewport_state},
    web_files,
};
use oblikovati_gui::GuiWindowChrome;
use oblikovati_viewport::{
    GuiFrameCompiler, GuiTextureResources, Viewport, ViewportCapture, ViewportEvent,
    ViewportRuntime,
};
use oblikovati_workspace::MemoryDocumentFiles;
use std::path::{Path, PathBuf};

const MAX_SETTLE_TICKS: usize = 8;
const WEB_FRAME_DT_SECONDS: f32 = 1.0 / 60.0;

/// Result of advancing the browser desktop host by one event/animation step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WebStepOutcome {
    /// Suggested delay in milliseconds before the next animation/caret tick, if any.
    pub wake_after_ms: Option<u32>,
    /// True once the window has accepted an application close request.
    pub closed: bool,
}

/// Owns the full Oblikovati desktop UI (`DesktopRuntime` + `GuiFrameEngine`) and WebGPU viewport in WASM.
pub struct WebDesktopHost {
    _runtime: ViewportRuntime,
    view: Viewport,
    desktop: DesktopRuntime<MemoryDocumentFiles>,
    compiler: GuiFrameCompiler,
    resources: GuiTextureResources,
    files: MemoryDocumentFiles,
    last_title: String,
    is_over_panel: bool,
}

impl WebDesktopHost {
    /// Initialize the full Oblikovati desktop UI around a worker-owned WebGPU viewport.
    /// Example: `let host = WebDesktopHost::new(runtime, view, false)?;`.
    pub fn new(
        runtime: ViewportRuntime,
        view: Viewport,
        _validate_webgpu: bool,
    ) -> Result<Self, String> {
        let files = MemoryDocumentFiles::default();
        let listed = files.clone();
        oblikovati_gui::show_stored_files(web_files::WEB_HOME, move || web_files::listing(&listed));
        let version = oblikovati_cli::BuildIdentity::parse(oblikovati_cli::BUILD_MANIFEST)
            .map(|id| id.version)
            .unwrap_or_else(|_| "0.1.0".into());
        let mut desktop = DesktopRuntime::new(files.clone(), version)?;
        desktop.set_window_chrome(GuiWindowChrome::Browser);
        desktop.set_auto_update_check(false);
        let resources = desktop.shell().resources().clone();
        let compiler = GuiFrameCompiler::with_resources(&resources)?;
        let mut host = Self {
            _runtime: runtime,
            view,
            desktop,
            compiler,
            resources,
            files,
            last_title: String::new(),
            is_over_panel: false,
        };
        let _ = host.step()?;
        Ok(host)
    }

    /// Push a translated DOM input or resize event into the desktop window queue.
    pub fn push_event(&mut self, event: ViewportEvent) {
        self.desktop.push_viewport_event(event);
    }

    /// Resize the browser WebGPU canvas backing store, update its DPR, and enqueue a resize event.
    pub fn resize(&mut self, extent: [u32; 2], device_pixel_ratio: f64) -> Result<(), String> {
        self.view.resize_with_scale(extent, device_pixel_ratio)?;
        self.desktop
            .push_viewport_event(ViewportEvent::Resized(extent));
        Ok(())
    }

    /// Report whether the pointer is over a panel or a window, not over the model; two fingers
    /// scroll there. Example: `let scrolls = host.is_over_panel();`.
    pub fn is_over_panel(&self) -> bool {
        self.is_over_panel
    }

    /// Return the active backing scale factor (browser device pixel ratio).
    pub fn backing_scale(&self) -> f32 {
        self.view.backing_scale()
    }

    /// Advance the desktop runtime/GUI/viewport loop by a single animation frame.
    pub fn step_frame(&mut self) -> Result<WebStepOutcome, String> {
        let extent = self.view.drawable_extent()?;
        let scale = [self.view.backing_scale(), self.view.backing_scale()];
        let output = self
            .desktop
            .step_frame(extent, scale, WEB_FRAME_DT_SECONDS)?;
        self.is_over_panel = output.capture.pointer;
        let next_res = self.desktop.shell().resources();
        if &self.resources != next_res {
            self.compiler = self.compiler.with_updated_resources(next_res)?;
            self.resources = next_res.clone();
        }
        upload_viewport_state(&mut self.view, &mut self.desktop, &mut self.last_title)?;
        self.view.submit_gui_frame(&self.compiler, &output.draws)?;
        let _ = self.view.present_frame()?;
        let wake_after_ms = if output.activity.needs_frame() {
            Some(0)
        } else {
            None
        };
        Ok(WebStepOutcome {
            wake_after_ms,
            closed: self.desktop.exit_requested(),
        })
    }

    /// Advance the desktop runtime/GUI/viewport frame loop until settled (up to `MAX_SETTLE_TICKS`).
    pub fn step(&mut self) -> Result<WebStepOutcome, String> {
        let mut outcome = WebStepOutcome::default();
        for _ in 0..MAX_SETTLE_TICKS {
            outcome = self.step_frame()?;
            if outcome.wake_after_ms != Some(0) || outcome.closed {
                break;
            }
        }
        Ok(outcome)
    }

    /// Stage an uploaded `.opd` file into virtual `/web/` storage and open it in the desktop UI.
    pub fn open_uploaded_document(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let name = if name.is_empty() {
            "Uploaded.opd"
        } else {
            name
        };
        let place = web_files::place_of(name)?;
        if self.files.read_with(&place, |old| old == bytes) != Some(true) {
            self.add_file(name, bytes.to_vec(), false)?;
        }
        self.desktop.open_initial_paths(&[place])?;
        Ok(())
    }

    /// Put a file of the user in the document store with its folders; it does not open. Another
    /// file with this path stays, unless the user agreed to `replace` it.
    /// Example: `let path = host.add_file("rig/parts/post.opd", bytes, false)?;`.
    pub fn add_file(
        &mut self,
        relative: &str,
        bytes: Vec<u8>,
        replace: bool,
    ) -> Result<String, String> {
        let place = web_files::place_of(relative)?;
        self.require_closed(&place)?;
        if !replace && self.files.contains(&place) {
            return Err(format!("file {relative:?}: a file with this name exists"));
        }
        let stored = self.files.insert(&place, bytes);
        let stored = stored.map_err(|cause| format!("file {relative:?}: {cause}"))?;
        Ok(stored.to_string_lossy().into_owned())
    }

    /// Put back a file that the page has in permanent storage.
    /// Example: `host.restore_file("/web/Part1.opd", bytes)?;`.
    pub fn restore_file(&mut self, path: &str, bytes: Vec<u8>) -> Result<(), String> {
        let restored = self.files.restore(path, bytes);
        restored
            .map(|_| ())
            .map_err(|cause| format!("file {path:?}: {cause}"))
    }

    /// Open a file of the document store. Example: `host.open_file("/web/rig/top.oad")?;`.
    pub fn open_file(&mut self, path: &str) -> Result<(), String> {
        self.desktop.open_initial_paths(&[PathBuf::from(path)])
    }

    /// Remove a file from the document store; an unknown file is no error.
    /// Example: `host.remove_file("/web/Part1.opd")?;`.
    pub fn remove_file(&mut self, path: &str) -> Result<(), String> {
        self.require_closed(Path::new(path))?;
        self.files.remove(path);
        Ok(())
    }

    /// An open document keeps its own contents, thus its file must not change behind it.
    fn require_closed(&self, path: &Path) -> Result<(), String> {
        let mut open = self.desktop.workspace().documents().values();
        match open.any(|document| document.path() == Some(path)) {
            true => Err(format!("file {path:?}: close the document first")),
            false => Ok(()),
        }
    }

    /// Report whether a document has changes without a save.
    /// Example: `let ask_before_the_page_closes = host.has_unsaved_documents();`.
    pub fn has_unsaved_documents(&self) -> bool {
        self.desktop.has_unsaved_documents()
    }

    /// Use the contents of a file. Example: `host.read_file("/web/Part1.opd", <[u8]>::len);`.
    pub fn read_file<R>(&self, path: &str, read: impl FnOnce(&[u8]) -> R) -> Option<R> {
        self.files.read_with(path, read)
    }

    /// The path and the size of each file. Example: `let files = host.files();`.
    pub fn files(&self) -> Vec<(PathBuf, u64)> {
        web_files::listing(&self.files)
    }

    /// Give each changed file to the page, which must store it; one without contents was removed.
    /// Example: `host.keep_changes(|path, bytes| store(path, bytes))?;`.
    pub fn keep_changes<E>(
        &self,
        keep: impl FnMut(&str, Option<&[u8]>) -> Result<(), E>,
    ) -> Result<(), E> {
        web_files::keep_changes(&self.files, keep)
    }

    /// Capture the current composed WebGPU framebuffer asynchronously for verification.
    pub async fn capture_async(&self) -> Result<ViewportCapture, String> {
        self.view.capture_async().await
    }

    /// Return the active WebGPU adapter/device name.
    pub fn device_name(&self) -> String {
        self._runtime.device_name()
    }

    /// Return accumulated WebGPU validation errors.
    pub fn validation_errors(&self) -> Result<Vec<String>, String> {
        self._runtime.validation_errors()
    }

    /// Return the current drawable framebuffer extent.
    pub fn drawable_extent(&mut self) -> Result<[u32; 2], String> {
        self.view.drawable_extent()
    }

    /// Return the current open document count for diagnostics.
    pub fn open_document_count(&mut self) -> Result<usize, String> {
        Ok(self.desktop.workspace().documents().len())
    }

    /// Cleanly retire the WebGPU viewport.
    pub fn finish(&mut self) -> Result<(), String> {
        self.view.close();
        Ok(())
    }

    /// Return the Oblikovati public API major and minor version supported by this host.
    pub fn api_version(&self) -> (i32, i32) {
        (oblikovati_api::API_MAJOR, oblikovati_api::API_MINOR)
    }

    /// Validate an add-in's compiled API version against this host using the shared handshake.
    pub fn check_addin_compatibility(major: i32, minor: i32) -> Result<(), String> {
        oblikovati_addin_host::check_api_version(
            Some((major, minor)),
            (oblikovati_api::API_MAJOR, oblikovati_api::API_MINOR),
        )
        .map(|_| ())
        .map_err(|cause| cause.to_string())
    }

    /// Install a previously persisted portable icon bank before or during desktop initialization.
    pub fn install_cached_icon_bank(bytes: &[u8]) -> bool {
        oblikovati_gui::install_portable_icon_bank(bytes)
    }

    /// Drain the most recently composed `(cache_key, bytes)` icon bank for browser IndexedDB persistence.
    pub fn take_composed_icon_bank() -> Option<(String, Vec<u8>)> {
        oblikovati_gui::take_newly_composed_icon_bank()
    }

    /// Dispatch a public JSON automation call from a browser WebAssembly add-in.
    pub fn call_api(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, String> {
        let mut capture = || self.view.capture();
        let reply = self
            .desktop
            .dispatch_wire(method, request, &mut capture)
            .map_err(|cause| cause.to_string())?;
        let _ = self.step()?;
        Ok(reply)
    }
}

#[cfg(test)]
mod tests {
    use super::WebDesktopHost;

    #[test]
    fn wasm_addin_compatibility_uses_shared_handshake() {
        let host_major = oblikovati_api::API_MAJOR;
        let host_minor = oblikovati_api::API_MINOR;
        assert!(WebDesktopHost::check_addin_compatibility(host_major, host_minor).is_ok());
        assert!(WebDesktopHost::check_addin_compatibility(host_major, 0).is_ok());
        assert!(WebDesktopHost::check_addin_compatibility(host_major, host_minor + 1).is_err());
        assert!(WebDesktopHost::check_addin_compatibility(host_major + 1, 0).is_err());
        assert!(WebDesktopHost::check_addin_compatibility(-1, 0).is_err());
    }
}
