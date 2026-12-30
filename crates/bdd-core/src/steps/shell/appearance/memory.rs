// SPDX-License-Identifier: GPL-2.0-only
//! What a scenario must remember between its steps.

use crate::steps::shell::appearance::pictures::Picture;
use std::collections::BTreeMap;

/// The words "its", "the slot" and "the preview changes" of a step need the steps before it.
#[derive(Clone, Debug, Default)]
pub struct AppearanceMemory {
    /// The section that the last step used.
    pub section: Option<String>,
    /// The list or the menu that is open.
    pub list: Option<String>,
    /// The texture that the user chose last.
    pub texture: Option<String>,
    /// The name of the appearance that the user edited.
    pub edited: Option<String>,
    /// The pictures of the windows before the last change.
    pub before: BTreeMap<String, Picture>,
    /// The areas of controls before the last action.
    pub places: BTreeMap<String, [i16; 4]>,
    /// The asset browser that the user closed.
    pub closed_browser: Option<&'static str>,
}

impl AppearanceMemory {
    /// Keep a picture for a later step; example: `memory.keep("drop target", picture)`.
    pub fn keep(&mut self, name: &str, picture: Picture) {
        self.before.insert(name.to_owned(), picture);
    }

    /// The picture that a step before kept; example: `memory.kept("drop target")`.
    pub fn kept(&self, name: &str) -> Picture {
        let kept = self.before.get(name).cloned();
        kept.unwrap_or_else(|| panic!("picture {name:?}: expected it before the last change"))
    }
}
