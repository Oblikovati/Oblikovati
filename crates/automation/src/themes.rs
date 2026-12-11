// SPDX-License-Identifier: GPL-2.0-only
//! Delegation shim for `ThemeQueryHost` onto `WorkspaceWireExtensions::apply_theme` (#4308).

use oblikovati_api::{Error, client::Caller};
use oblikovati_model::theme::ThemeLibrary;
use oblikovati_workspace::WorkspaceWireExtensions;

/// Read-only theme calls share the application library, independent of document focus.
pub const THEME_QUERY_METHODS: [&str; 2] = WorkspaceWireExtensions::THEME_QUERY_METHODS;

/// An immutable view of the owner's semantic theme library.
pub struct ThemeQueryHost<'a> {
    library: &'a ThemeLibrary,
}

impl<'a> ThemeQueryHost<'a> {
    /// Borrow the active application library; example: `Client::new(ThemeQueryHost::new(&library))`.
    pub fn new(library: &'a ThemeLibrary) -> Self {
        Self { library }
    }
}

impl Caller for ThemeQueryHost<'_> {
    fn call(&self, method: &str, _request: &[u8]) -> Result<Vec<u8>, Error> {
        WorkspaceWireExtensions::apply_theme(self.library, method)
    }
}
