// SPDX-License-Identifier: GPL-2.0-only
//! Remember successful title dispatches on this native window instance.
use std::cell::RefCell;
use x11_dl::xlib::Window;

#[derive(Default)]
pub(super) struct TitlePublication(RefCell<Option<(Window, String)>>);

impl TitlePublication {
    pub(super) fn contains(&self, window: Window, title: &str) -> bool {
        self.0
            .borrow()
            .as_ref()
            .is_some_and(|(id, last)| *id == window && last == title)
    }

    pub(super) fn store(
        &self,
        window: Window,
        title: &str,
        write: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        write()?;
        self.0.replace(Some((window, title.to_owned())));
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../tests/x11_title_publication.rs"]
mod tests;
