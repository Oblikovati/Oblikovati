// SPDX-License-Identifier: GPL-2.0-only
//! What a scenario must remember between its steps.

use super::pictures::Picture;
use std::collections::BTreeMap;

/// The words "its", "the slot" and "the preview changes" of a step need the steps before it.
#[derive(Clone, Debug, Default)]
pub(crate) struct AppearanceMemory {
    /// The section that the last step used.
    pub(super) section: Option<String>,
    /// The list or the menu that is open.
    pub(super) list: Option<String>,
    /// The texture that the user chose last.
    pub(super) texture: Option<String>,
    /// The name of the appearance that the user edited.
    pub(super) edited: Option<String>,
    /// The pictures of the windows before the last change.
    pub(super) before: BTreeMap<String, Picture>,
    /// The areas of controls before the last action.
    pub(super) places: BTreeMap<String, [i16; 4]>,
    /// The asset browser that the user closed.
    pub(crate) closed_browser: Option<&'static str>,
}
