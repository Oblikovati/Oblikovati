// SPDX-License-Identifier: GPL-2.0-only
use crate::{native::NativeWindow, types::valid_extent};
use martensite_tkernel::standard::Handle;
use martensite_tkservice::aspect::{AspectNeutralWindow, AspectWindow, AspectWindowMembers};
pub(crate) enum ViewTarget {
    Native(Box<NativeWindow>),
    Offscreen(Handle<AspectNeutralWindow>),
}
impl ViewTarget {
    /// Create an offscreen virtual window target with the given pixel extent.
    pub fn offscreen(extent: [u32; 2]) -> Result<Self, String> {
        let [width, height] = valid_extent(extent)?;
        let window = Handle::new(AspectNeutralWindow::default());
        window.set_virtual(true);
        window.set_size(width, height);
        Ok(Self::Offscreen(window))
    }
    /// Take the window off the screen before its owner lets it go.
    ///
    /// The renderer can keep the native handle until it closes, and its release does not flush
    /// the connection. Thus a closed drawing window stayed on the screen (#4421). Windows and
    /// macOS remove the window when the owner drops it. Example: `target.retire()`.
    pub fn retire(self) {
        #[cfg(target_os = "linux")]
        if let Self::Native(window) = &self {
            // A display that is gone has already removed the window.
            drop(window.mapped(false));
        }
    }
    /// Return the underlying Martensite `AspectWindow` handle for this target.
    pub fn window(&self) -> Handle<dyn AspectWindow> {
        match self {
            #[cfg(any(target_os = "linux", target_os = "macos", target_arch = "wasm32"))]
            Self::Native(native) => native.window(),
            #[cfg(target_os = "windows")]
            Self::Native(native) => native.window.cast(),
            Self::Offscreen(window) => window.cast(),
        }
    }
    /// Return the current physical pixel extent of the target window.
    pub fn extent(&self) -> [u32; 2] {
        let window = self.window();
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        if let Self::Native(native) = self {
            native.refresh_extent();
        }
        let (width, height) = window.size();
        [width as u32, height as u32]
    }
    /// Resize the target to `extent` and return the resulting pixel extent.
    pub fn resize(&self, extent: [u32; 2]) -> Result<[u32; 2], String> {
        let [width, height] = valid_extent(extent)?;
        match self {
            Self::Native(native) => native.resize(extent)?,
            Self::Offscreen(window) => {
                window.set_size(width, height);
            }
        }
        Ok(self.extent())
    }
}

impl ViewTarget {
    /// A minimized or hidden native window has no drawable; an offscreen view always has one.
    pub fn is_presentable(&self) -> bool {
        match self {
            Self::Native(native) => native.is_mapped(),
            Self::Offscreen(_) => true,
        }
    }
    /// Fail when the target cannot currently be presented (for example, hidden or minimized).
    pub fn require_presentation(&self) -> Result<(), String> {
        if !self.is_presentable() {
            return Err("native viewport redraw: expected a mapped drawable; hidden view has no presentation".into());
        }
        Ok(())
    }
}
