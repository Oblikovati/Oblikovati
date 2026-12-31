// SPDX-License-Identifier: GPL-2.0-only
use super::{NativeWindow, ViewTarget, Viewport};

impl Viewport {
    /// Dispatch an application-bar window action; example: `view.window_action(ViewportWindowAction::Minimize)?`.
    pub fn window_action(&mut self, action: crate::ViewportWindowAction) -> Result<(), String> {
        self.live()?;
        let Some(ViewTarget::Native(native)) = &self.target else {
            return Err(format!(
                "viewport {}: expected a native window for {action:?}",
                self.id
            ));
        };
        native.window_action(action)
    }

    /// Request foreground focus for an assistive technology action.
    /// Example: `view.request_accessible_focus()?` before focusing a control.
    pub fn request_accessible_focus(&self) -> Result<(), String> {
        self.live()?;
        let Some(ViewTarget::Native(native)) = &self.target else {
            return Err(format!(
                "viewport {}: expected a native focus target",
                self.id
            ));
        };
        native.request_accessible_focus()
    }
    /// Read the native maximize state; example: `view.window_maximized()?` before drawing Restore.
    pub fn window_maximized(&self) -> Result<bool, String> {
        self.live()?;
        let Some(ViewTarget::Native(native)) = &self.target else {
            return Err(format!(
                "viewport {}: expected a native window for maximize state",
                self.id
            ));
        };
        native.window_maximized()
    }

    /// The display that shows the window, for the settings of each display. `None` when the window
    /// system does not tell it; example: `view.display_name()`.
    pub fn display_name(&self) -> Option<String> {
        match self.target.as_ref()? {
            ViewTarget::Native(native) => native.display_name(),
            _ => None,
        }
    }

    /// Read physical screen bounds after a native geometry event; example: `view.window_screen_bounds()?`.
    #[cfg(target_os = "linux")]
    pub fn window_screen_bounds(&self) -> Result<[i32; 4], String> {
        self.live()?;
        let Some(ViewTarget::Native(native)) = &self.target else {
            return Err(format!(
                "viewport {}: expected a native window for screen bounds",
                self.id
            ));
        };
        native.window_screen_bounds()
    }

    /// Update native presentation status without changing geometry; example: `view.set_title("Oblikovati - feature failed")?`.
    pub fn set_title(&mut self, title: &str) -> Result<(), String> {
        self.native_title_target()?.set_title(title)
    }
    /// Publish the title owned by the frame loop, coalescing unchanged titles on the same X11 target.
    /// Example: `view.publish_owned_title("Oblikovati - active part")?`.
    pub fn publish_owned_title(&mut self, title: &str) -> Result<(), String> {
        let target = self.native_title_target()?;
        #[cfg(target_os = "linux")]
        {
            target.publish_owned_title(title)
        }
        #[cfg(not(target_os = "linux"))]
        {
            target.set_title(title)
        }
    }
    /// Access the owning macOS window's UTF-8 pasteboard clipboard.
    #[cfg(target_os = "macos")]
    pub fn native_clipboard(&self) -> Result<crate::MacosClipboard, String> {
        self.live()?;
        match self.target.as_ref().expect("live target") {
            ViewTarget::Native(native) => Ok(native.clipboard()),
            ViewTarget::Offscreen(_) => Err("clipboard: expected a native owner window".into()),
        }
    }

    /// Access the owning Win32 window's Unicode clipboard.
    #[cfg(target_os = "windows")]
    pub fn native_clipboard(&self) -> Result<crate::WindowsClipboard, String> {
        self.live()?;
        match self.target.as_ref().expect("live target") {
            ViewTarget::Native(native) => Ok(native.clipboard()),
            ViewTarget::Offscreen(_) => Err("clipboard: expected a native owner window".into()),
        }
    }

    /// Read the actual native window title; example: `view.native_title()?` checks displayed status metadata.
    pub fn native_title(&self) -> Result<String, String> {
        self.native_title_target()?.title()
    }
    fn native_title_target(&self) -> Result<&NativeWindow, String> {
        self.live()?;
        let Some(ViewTarget::Native(native)) = &self.target else {
            return Err(format!(
                "viewport {}: expected a native title target",
                self.id
            ));
        };
        Ok(native)
    }
}
