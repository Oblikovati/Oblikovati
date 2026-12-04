// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3C `Oblikovati.API` routes: `styles.*`, `lighting.*`, `views.*`, `view.*`,
//! `display.*`, `document.*DisplaySettings`, `clientGraphics.*`, `fonts.*`,
//! and remaining `model.*` (selection mutation and highlight sets).

mod display;
mod graphics;
mod lighting;
mod model_ext;
mod styles;
mod view_camera;
mod views;

use oblikovati_api::{Error, wire::*};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Color style and style library methods (`styles.*`).
pub const STYLES_METHODS: [&str; 6] = [
    METHOD_STYLES_LIST,
    METHOD_STYLES_GET,
    METHOD_STYLES_SET,
    METHOD_STYLES_DELETE,
    METHOD_STYLES_LIST_LIBRARIES,
    METHOD_STYLES_IMPORT_LIBRARY,
];

/// Scene lighting style and light rig methods (`lighting.*`).
pub const LIGHTING_METHODS: [&str; 6] = [
    METHOD_LIGHTING_GET_STYLE,
    METHOD_LIGHTING_SET_STYLE,
    METHOD_LIGHTING_LIST_STYLES,
    METHOD_LIGHTING_LIST_LIGHTS,
    METHOD_LIGHTING_ADD_LIGHT,
    METHOD_LIGHTING_SET_LIGHT,
];

/// Document view collection, tiling layout, and named view methods (`views.*`).
pub const VIEWS_METHODS: [&str; 11] = [
    METHOD_VIEWS_LIST,
    METHOD_VIEWS_ADD,
    METHOD_VIEWS_ACTIVATE,
    METHOD_VIEWS_CLOSE,
    METHOD_VIEWS_RENAME,
    METHOD_VIEWS_GET_LAYOUT,
    METHOD_VIEWS_SET_LAYOUT,
    METHOD_VIEWS_CAPTURE_NAMED,
    METHOD_VIEWS_LIST_NAMED,
    METHOD_VIEWS_RESTORE_NAMED,
    METHOD_VIEWS_DELETE_NAMED,
];

/// Active viewport camera, orientation, display mode, and shadow methods (`view.*`).
pub const VIEW_METHODS: [&str; 8] = [
    METHOD_VIEW_GET_CAMERA,
    METHOD_VIEW_SET_CAMERA,
    METHOD_VIEW_SET_ORIENTATION,
    METHOD_VIEW_GET_DISPLAY_MODE,
    METHOD_VIEW_SET_DISPLAY_MODE,
    METHOD_VIEW_LIST_DISPLAY_MODES,
    METHOD_VIEW_GET_SHADOWS,
    METHOD_VIEW_SET_SHADOWS,
];

/// Application-level display options methods (`display.*`).
pub const DISPLAY_METHODS: [&str; 2] = [METHOD_DISPLAY_GET_OPTIONS, METHOD_DISPLAY_SET_OPTIONS];

/// Per-document display settings methods (`document.*DisplaySettings`).
pub const DOCUMENT_DISPLAY_METHODS: [&str; 2] = [
    METHOD_DOCUMENT_GET_DISPLAY_SETTINGS,
    METHOD_DOCUMENT_SET_DISPLAY_SETTINGS,
];

/// Client-graphics overlay, legend, scalar update, and color-mapper methods (`clientGraphics.*`).
pub const CLIENT_GRAPHICS_METHODS: [&str; 10] = [
    METHOD_CLIENT_GRAPHICS_SET,
    METHOD_CLIENT_GRAPHICS_LIST,
    METHOD_CLIENT_GRAPHICS_DELETE,
    METHOD_CLIENT_GRAPHICS_SET_VISIBLE,
    METHOD_CLIENT_GRAPHICS_REGISTER_MAPPER,
    METHOD_CLIENT_GRAPHICS_LIST_MAPPERS,
    METHOD_CLIENT_GRAPHICS_SET_LEGEND,
    METHOD_CLIENT_GRAPHICS_DELETE_LEGEND,
    METHOD_CLIENT_GRAPHICS_LIST_LEGENDS,
    METHOD_CLIENT_GRAPHICS_UPDATE_SCALARS,
];

/// Host font enumeration methods (`fonts.*`).
pub const FONTS_METHODS: [&str; 1] = [METHOD_FONTS_LIST];

/// Model selection mutation and highlight-set methods (`model.*`).
pub const MODEL_EXT_METHODS: [&str; 8] = [
    METHOD_MODEL_SELECT,
    METHOD_MODEL_DESELECT,
    METHOD_MODEL_CLEAR_SELECTION,
    METHOD_MODEL_HIGHLIGHT_SET_CREATE,
    METHOD_MODEL_HIGHLIGHT_SET_DELETE,
    METHOD_MODEL_HIGHLIGHT_SET_ADD_ITEMS,
    METHOD_MODEL_HIGHLIGHT_SET_SET_COLOR,
    METHOD_MODEL_HIGHLIGHT_SET_LIST,
];

pub(super) trait DocAccess {
    fn active_document(&self) -> Option<u64>;
    fn has_open_document(&self, id: u64) -> bool;
}

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> DocAccess
    for FileWorkspace<O, W, F>
{
    fn active_document(&self) -> Option<u64> {
        self.workspace().active_document()
    }
    fn has_open_document(&self, id: u64) -> bool {
        self.workspace().session(id).is_ok()
    }
}

#[derive(Default)]
pub(crate) struct ViewsStylesState {
    styles: styles::StylesState,
    lighting: lighting::LightingState,
    views: views::ViewsState,
    display: display::DisplayState,
    graphics: graphics::ClientGraphicsState,
    model_ext: model_ext::ModelExtState,
}

impl ViewsStylesState {
    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_STYLES_LIST => Some(self.styles.list()),
            METHOD_STYLES_GET => Some(self.styles.get(method, request)),
            METHOD_STYLES_SET => Some(self.styles.set(method, request)),
            METHOD_STYLES_DELETE => Some(self.styles.delete(method, request)),
            METHOD_STYLES_LIST_LIBRARIES => Some(self.styles.list_libraries()),
            METHOD_STYLES_IMPORT_LIBRARY => Some(self.styles.import_library(method, request)),

            METHOD_LIGHTING_GET_STYLE => Some(self.lighting.get_style()),
            METHOD_LIGHTING_SET_STYLE => Some(self.lighting.set_style(method, request)),
            METHOD_LIGHTING_LIST_STYLES => Some(self.lighting.list_styles()),
            METHOD_LIGHTING_LIST_LIGHTS => Some(self.lighting.list_lights()),
            METHOD_LIGHTING_ADD_LIGHT => Some(self.lighting.add_light(method, request)),
            METHOD_LIGHTING_SET_LIGHT => Some(self.lighting.set_light(method, request)),

            METHOD_VIEWS_LIST => Some(self.views.list(files, method, request)),
            METHOD_VIEWS_ADD => Some(self.views.add(files, method, request)),
            METHOD_VIEWS_ACTIVATE => Some(self.views.activate(files, method, request)),
            METHOD_VIEWS_CLOSE => Some(self.views.close(files, method, request)),
            METHOD_VIEWS_RENAME => Some(self.views.rename(files, method, request)),
            METHOD_VIEWS_GET_LAYOUT => Some(self.views.get_layout(files, method, request)),
            METHOD_VIEWS_SET_LAYOUT => Some(self.views.set_layout(files, method, request)),
            METHOD_VIEWS_CAPTURE_NAMED => Some(self.views.capture_named(files, method, request)),
            METHOD_VIEWS_LIST_NAMED => Some(self.views.list_named(files, method, request)),
            METHOD_VIEWS_RESTORE_NAMED => Some(self.views.restore_named(files, method, request)),
            METHOD_VIEWS_DELETE_NAMED => Some(self.views.delete_named(files, method, request)),

            METHOD_VIEW_GET_CAMERA => Some(self.views.get_camera(files, method, request)),
            METHOD_VIEW_SET_CAMERA => Some(self.views.set_camera(files, method, request)),
            METHOD_VIEW_SET_ORIENTATION => Some(self.views.set_orientation(files, method, request)),
            METHOD_VIEW_GET_DISPLAY_MODE => Some(self.views.get_display_mode()),
            METHOD_VIEW_SET_DISPLAY_MODE => Some(self.views.set_display_mode(method, request)),
            METHOD_VIEW_LIST_DISPLAY_MODES => Some(self.views.list_display_modes()),
            METHOD_VIEW_GET_SHADOWS => Some(self.lighting.get_shadows()),
            METHOD_VIEW_SET_SHADOWS => Some(self.lighting.set_shadows(method, request)),

            METHOD_DISPLAY_GET_OPTIONS => Some(self.display.get_options()),
            METHOD_DISPLAY_SET_OPTIONS => Some(self.display.set_options(method, request)),
            METHOD_DOCUMENT_GET_DISPLAY_SETTINGS => {
                Some(self.display.get_settings(files, method, request))
            }
            METHOD_DOCUMENT_SET_DISPLAY_SETTINGS => {
                Some(self.display.set_settings(files, method, request))
            }

            METHOD_CLIENT_GRAPHICS_SET => Some(self.graphics.set(method, request)),
            METHOD_CLIENT_GRAPHICS_LIST => Some(self.graphics.list()),
            METHOD_CLIENT_GRAPHICS_DELETE => Some(self.graphics.delete(method, request)),
            METHOD_CLIENT_GRAPHICS_SET_VISIBLE => Some(self.graphics.set_visible(method, request)),
            METHOD_CLIENT_GRAPHICS_REGISTER_MAPPER => {
                Some(self.graphics.register_color_mapper(method, request))
            }
            METHOD_CLIENT_GRAPHICS_LIST_MAPPERS => Some(self.graphics.list_color_mappers()),
            METHOD_CLIENT_GRAPHICS_SET_LEGEND => Some(self.graphics.set_legend(method, request)),
            METHOD_CLIENT_GRAPHICS_DELETE_LEGEND => {
                Some(self.graphics.delete_legend(method, request))
            }
            METHOD_CLIENT_GRAPHICS_LIST_LEGENDS => Some(self.graphics.list_legends()),
            METHOD_CLIENT_GRAPHICS_UPDATE_SCALARS => {
                Some(self.graphics.update_scalars(method, request))
            }

            METHOD_FONTS_LIST => Some(graphics::list_fonts()),

            METHOD_MODEL_SELECTION => self.model_ext.active_selection_override(files),
            METHOD_MODEL_SELECT => Some(self.model_ext.select(files, method, request)),
            METHOD_MODEL_DESELECT => Some(self.model_ext.deselect(files, method, request)),
            METHOD_MODEL_CLEAR_SELECTION => Some(self.model_ext.clear_selection(files)),
            METHOD_MODEL_HIGHLIGHT_SET_CREATE => {
                Some(self.model_ext.create_highlight_set(method, request))
            }
            METHOD_MODEL_HIGHLIGHT_SET_DELETE => {
                Some(self.model_ext.delete_highlight_set(method, request))
            }
            METHOD_MODEL_HIGHLIGHT_SET_ADD_ITEMS => {
                Some(self.model_ext.add_highlight_items(method, request))
            }
            METHOD_MODEL_HIGHLIGHT_SET_SET_COLOR => {
                Some(self.model_ext.set_highlight_set_color(method, request))
            }
            METHOD_MODEL_HIGHLIGHT_SET_LIST => Some(self.model_ext.list_highlight_sets()),

            _ => None,
        }
    }
}
