// SPDX-License-Identifier: GPL-2.0-only
//! Routes of `styles.*` and `model.highlightSets.*`.

mod highlight_sets;
mod styles;

use oblikovati_api::{Error, wire::*};

/// Color style and style library methods (`styles.*`).
pub const STYLES_METHODS: [&str; 5] = [
    METHOD_STYLES_LIST,
    METHOD_STYLES_GET,
    METHOD_STYLES_SET,
    METHOD_STYLES_DELETE,
    METHOD_STYLES_LIST_LIBRARIES,
];

/// Highlight-set methods (`model.highlightSets.*`).
pub const HIGHLIGHT_SET_METHODS: [&str; 5] = [
    METHOD_MODEL_HIGHLIGHT_SET_CREATE,
    METHOD_MODEL_HIGHLIGHT_SET_DELETE,
    METHOD_MODEL_HIGHLIGHT_SET_ADD_ITEMS,
    METHOD_MODEL_HIGHLIGHT_SET_SET_COLOR,
    METHOD_MODEL_HIGHLIGHT_SET_LIST,
];

#[derive(Default)]
pub(crate) struct ViewsStylesState {
    styles: styles::StylesState,
    pub(crate) highlight_sets: highlight_sets::HighlightSetsState,
}

impl ViewsStylesState {
    pub(crate) fn dispatch(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        self.dispatch_styles(method, request)
            .or_else(|| self.dispatch_highlight_sets(method, request))
    }

    fn dispatch_styles(&mut self, method: &str, request: &[u8]) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_STYLES_LIST => Some(self.styles.list()),
            METHOD_STYLES_GET => Some(self.styles.get(method, request)),
            METHOD_STYLES_SET => Some(self.styles.set(method, request)),
            METHOD_STYLES_DELETE => Some(self.styles.delete(method, request)),
            METHOD_STYLES_LIST_LIBRARIES => Some(styles::list_libraries()),
            _ => None,
        }
    }

    fn dispatch_highlight_sets(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_MODEL_HIGHLIGHT_SET_CREATE => {
                Some(self.highlight_sets.create_highlight_set(method, request))
            }
            METHOD_MODEL_HIGHLIGHT_SET_DELETE => {
                Some(self.highlight_sets.delete_highlight_set(method, request))
            }
            METHOD_MODEL_HIGHLIGHT_SET_ADD_ITEMS => {
                Some(self.highlight_sets.add_highlight_items(method, request))
            }
            METHOD_MODEL_HIGHLIGHT_SET_SET_COLOR => {
                Some(self.highlight_sets.set_highlight_set_color(method, request))
            }
            METHOD_MODEL_HIGHLIGHT_SET_LIST => Some(self.highlight_sets.list_highlight_sets()),
            _ => None,
        }
    }
}
