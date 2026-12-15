// SPDX-License-Identifier: GPL-2.0-only
//! Workspace-owned headless wire extensions migrated out of legacy `oblikovati-automation` (#4308).
//! Covers `styles.*`, `lighting.*`, `views.*`, `view.*`, `display.*`, `document.*DisplaySettings`,
//! `clientGraphics.*`, `fonts.*`, `model.{select,deselect,clearSelection,highlightSets.*}`,
//! `errors.*`, `progress.*`, `balloonTip.*`, `status.*`, `prompts.*`, `dockableWindows.*`,
//! `taskPanel.*`, `miniToolbar.*`, `dialogs.*`, `options.*`, `browser.*`, `environment.*`,
//! `triad.*`, `manipulators.*`, `windows.*`, `ui.*`, `commands.*`, `interaction.*`, `addins.*`,
//! `help.*`, `language.*`, `logs.*`, `ribbon.*`, `scripts.*`, `keymap.*`, `theme.*`,
//! `sheetMetal.*`, `flatPattern.*`, `pointClouds.*`, and `threads.*`.

mod shell_ui;
mod views_styles;
mod w3a;

use oblikovati_api::{
    Error,
    types::{DocumentType, RibbonKey},
    wire::{CommandInfo, ListCommandsResult, ListRibbonResult, RibbonTabInfo, ViewTabInfo},
};
use oblikovati_command_core::{Keymap, MarkingMenus, ThemeLibrary};
use oblikovati_parameters::ParameterSheet;
use std::collections::{BTreeMap, BTreeSet};

/// Read-only document lookup boundary implemented by both `WorkspaceState` and legacy `FileWorkspace`.
pub(crate) trait WorkspaceWireDocAccess {
    /// Active document identifier, if any document is open.
    fn active_document(&self) -> Option<u64>;
    /// Whether `id` refers to an open document.
    fn has_open_document(&self, id: u64) -> bool;
    /// Active part document identifier, or an error if the active document is not a part.
    fn active_part_document(&self) -> Result<u64, Error>;
    /// Active sheet-metal part document identifier and its parameter sheet.
    fn active_sheet_metal_part(&self) -> Result<(u64, &ParameterSheet), Error>;
}

struct ClosureDocAccess<'a> {
    active: Option<u64>,
    has_open: &'a dyn Fn(u64) -> bool,
    active_part: &'a dyn Fn() -> Result<u64, Error>,
    active_sheet_metal: &'a dyn Fn() -> Result<(u64, &'a ParameterSheet), Error>,
}

impl WorkspaceWireDocAccess for ClosureDocAccess<'_> {
    fn active_document(&self) -> Option<u64> {
        self.active
    }

    fn has_open_document(&self, id: u64) -> bool {
        (self.has_open)(id)
    }

    fn active_part_document(&self) -> Result<u64, Error> {
        (self.active_part)()
    }

    fn active_sheet_metal_part(&self) -> Result<(u64, &ParameterSheet), Error> {
        (self.active_sheet_metal)()
    }
}

/// Combined stateful wire extensions hosted by `WorkspaceHost` and delegated from legacy `FileHost`.
pub struct WorkspaceWireExtensions {
    views_styles: views_styles::ViewsStylesState,
    messaging: shell_ui::messaging::MessagingState,
    surfaces: shell_ui::surfaces::SurfacesState,
    browser_panes: shell_ui::browser_panes::BrowserPanesState,
    scene_gizmos: shell_ui::scene_gizmos::SceneGizmosState,
    ui_commands: shell_ui::ui_commands::UiCommandsState,
    host_services: shell_ui::host_services::HostServicesState,
    options: shell_ui::options_ext::HeadlessOptionsState,
    theme_library: ThemeLibrary,
    sheet_metal: BTreeMap<u64, w3a::sheet_metal::SheetMetalDocState>,
    point_clouds: BTreeMap<u64, Vec<w3a::point_clouds::PointCloudRecord>>,
    point_cloud_plane_counter: usize,
}

impl Default for WorkspaceWireExtensions {
    fn default() -> Self {
        Self {
            views_styles: Default::default(),
            messaging: Default::default(),
            surfaces: Default::default(),
            browser_panes: Default::default(),
            scene_gizmos: Default::default(),
            ui_commands: Default::default(),
            host_services: Default::default(),
            options: Default::default(),
            theme_library: ThemeLibrary::new(Vec::new(), "Dark")
                .expect("built-in Dark theme must exist"),
            sheet_metal: BTreeMap::new(),
            point_clouds: BTreeMap::new(),
            point_cloud_plane_counter: 0,
        }
    }
}

impl WorkspaceWireExtensions {
    /// Method groups owned by `views_styles`.
    pub const VIEWS_STYLES_GROUPS: &'static [&'static [&'static str]] = &[
        &views_styles::STYLES_METHODS,
        &views_styles::LIGHTING_METHODS,
        &views_styles::VIEWS_METHODS,
        &views_styles::VIEW_METHODS,
        &views_styles::DISPLAY_METHODS,
        &views_styles::DOCUMENT_DISPLAY_METHODS,
        &views_styles::CLIENT_GRAPHICS_METHODS,
        &views_styles::FONTS_METHODS,
        &views_styles::MODEL_EXT_METHODS,
    ];

    /// Method groups owned by `shell_ui` messaging, surfaces, browser panes, gizmos, commands, and host services.
    pub const SHELL_UI_CORE_GROUPS: &'static [&'static [&'static str]] = &[
        &shell_ui::messaging::ERROR_METHODS,
        &shell_ui::messaging::PROGRESS_METHODS,
        &shell_ui::messaging::BALLOON_TIP_METHODS,
        &shell_ui::messaging::STATUS_METHODS,
        &shell_ui::messaging::PROMPT_METHODS,
        &shell_ui::surfaces::DOCKABLE_WINDOW_METHODS,
        &shell_ui::surfaces::TASK_PANEL_METHODS,
        &shell_ui::surfaces::MINI_TOOLBAR_METHODS,
        &shell_ui::surfaces::DIALOG_METHODS,
        &shell_ui::browser_panes::BROWSER_METHODS,
        &shell_ui::scene_gizmos::ENVIRONMENT_METHODS,
        &shell_ui::scene_gizmos::TRIAD_METHODS,
        &shell_ui::scene_gizmos::MANIPULATOR_METHODS,
        &shell_ui::scene_gizmos::WINDOW_METHODS,
        &shell_ui::ui_commands::UI_EXT_METHODS,
        &shell_ui::ui_commands::COMMAND_EXT_METHODS,
        &shell_ui::ui_commands::INTERACTION_METHODS,
        &shell_ui::host_services::ADDIN_METHODS,
        &shell_ui::host_services::HELP_METHODS,
        &shell_ui::host_services::HOST_MISC_METHODS,
    ];

    /// Method groups owned by `w3a` sheet-metal, flat-pattern, point-cloud, and thread handlers.
    pub const W3A_CORE_GROUPS: &'static [&'static [&'static str]] = &[
        &w3a::sheet_metal::SHEET_METAL_METHODS,
        &w3a::flat_pattern::FLAT_PATTERN_METHODS,
        &w3a::point_clouds::POINT_CLOUD_METHODS,
        &w3a::threads_api::THREAD_API_METHODS,
    ];

    /// Add-in browser pane wire methods (`browser.*`).
    pub const BROWSER_METHODS: [&'static str; 3] = shell_ui::browser_panes::BROWSER_METHODS;

    /// Keymap wire methods (`keymap.*`).
    pub const KEYMAP_METHODS: &'static [&'static str] = &shell_ui::keymap::METHODS;

    /// Marking-menu wire methods (`ui.getMarkingMenu`, `ui.setMarkingMenu`).
    pub const MARKING_MENU_METHODS: &'static [&'static str] = &shell_ui::marking_menu::METHODS;

    /// Read-only theme wire methods (`theme.active`, `theme.list`).
    pub const THEME_QUERY_METHODS: [&'static str; 2] = shell_ui::themes::THEME_QUERY_METHODS;

    /// Option group wire methods (`options.listGroups`, `options.getGroup`, `options.setGroup`).
    pub const OPTIONS_METHODS: &'static [&'static str] = &[
        oblikovati_api::wire::METHOD_OPTIONS_LIST_GROUPS,
        oblikovati_api::wire::METHOD_OPTIONS_GET_GROUP,
        oblikovati_api::wire::METHOD_OPTIONS_SET_GROUP,
    ];

    /// Append every unconditional wire method handled by [`WorkspaceWireExtensions`] into `target`.
    pub fn extend_supported_methods(target: &mut BTreeSet<String>) {
        for groups in [
            Self::VIEWS_STYLES_GROUPS,
            Self::SHELL_UI_CORE_GROUPS,
            Self::W3A_CORE_GROUPS,
        ] {
            for group in groups {
                for &method in *group {
                    target.insert(method.to_owned());
                }
            }
        }
        for &method in Self::OPTIONS_METHODS {
            target.insert(method.to_owned());
        }
    }

    /// Apply a `keymap.*` wire call against `map`.
    pub fn apply_keymap(map: &mut Keymap, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        shell_ui::keymap::apply(map, method, request)
    }

    /// Apply a `ui.*MarkingMenu` wire call against `menus`.
    pub fn apply_marking_menu(
        menus: &mut MarkingMenus,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        shell_ui::marking_menu::apply(menus, method, request)
    }

    /// Apply a `theme.active` or `theme.list` wire call against `library`.
    pub fn apply_theme(library: &ThemeLibrary, method: &str) -> Result<Vec<u8>, Error> {
        shell_ui::themes::apply(library, method)
    }

    /// Select the API ribbon key for an active document type.
    pub fn ribbon_key_for_document(document: Option<DocumentType>) -> RibbonKey {
        shell_ui::ribbon::key_for_document(document)
    }

    /// Build the document ribbon for `key`.
    pub fn list_ribbon(key: RibbonKey) -> ListRibbonResult {
        shell_ui::ribbon::list(key)
    }

    /// Project the ribbon controls for `key` into a `commands.list` payload.
    pub fn list_ribbon_commands(key: RibbonKey) -> ListCommandsResult {
        shell_ui::commands_list::list(key)
    }

    /// Return the Part-document `Surface` ribbon tab for parity checks and add-ins (#4248).
    pub fn ribbon_advanced_surfaces_tab() -> RibbonTabInfo {
        shell_ui::ribbon::advanced_surfaces_tab()
    }

    /// Return the contextual 2D Sketch ribbon tab.
    pub fn ribbon_contextual_sketch_tab() -> RibbonTabInfo {
        shell_ui::ribbon::contextual_sketch_tab()
    }

    /// Record a completed wire call in the ring buffer served by `logs.tail`.
    pub fn record_log(&mut self, level: &str, method: &str, ok: bool, message: String) {
        self.host_services.record_log(level, method, ok, message);
    }

    /// Dispatch `views_styles` methods (`styles.*`, `lighting.*`, `views.*`, `view.*`, `display.*`,
    /// `document.*DisplaySettings`, `clientGraphics.*`, `fonts.*`, `model.*`).
    pub fn dispatch_views_styles(
        &mut self,
        active_document: Option<u64>,
        has_open_document: &dyn Fn(u64) -> bool,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        let no_part = || Err(Error("active document: expected a part document".into()));
        let no_sm = || Err(Error("active document: expected a sheet-metal part".into()));
        let docs = ClosureDocAccess {
            active: active_document,
            has_open: has_open_document,
            active_part: &no_part,
            active_sheet_metal: &no_sm,
        };
        self.views_styles.dispatch(&docs, method, request)
    }

    /// Dispatch self-contained `shell_ui` messaging, surfaces, browser panes, and host services.
    pub fn dispatch_shell_ui_core(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        self.messaging
            .dispatch(method, request)
            .or_else(|| self.surfaces.dispatch(method, request))
            .or_else(|| self.browser_panes.dispatch(method, request))
            .or_else(|| self.host_services.dispatch(method, request))
    }

    /// Dispatch `environment.*`, `triad.*`, `manipulators.*`, and `windows.*` methods.
    pub fn dispatch_scene_gizmos(
        &mut self,
        list_tabs: &dyn Fn() -> Result<Vec<ViewTabInfo>, Error>,
        activate_tab: &mut dyn FnMut(u64) -> Result<(), Error>,
        close_tab: &mut dyn FnMut(u64, bool) -> Result<(), Error>,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        self.scene_gizmos
            .dispatch(list_tabs, activate_tab, close_tab, method, request)
    }

    /// Dispatch `ui.*`, `commands.{create,setState,execute}`, and `interaction.*` methods.
    pub fn dispatch_ui_commands(
        &mut self,
        builtin_commands: &dyn Fn() -> Result<Vec<CommandInfo>, Error>,
        in_transaction: &dyn Fn() -> bool,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        self.ui_commands
            .dispatch(builtin_commands, in_transaction, method, request)
    }

    /// Dispatch headless `options.*` methods, skipping sketch/part groups when host preferences own them.
    pub fn dispatch_options(
        &mut self,
        has_injected_sketch_prefs: bool,
        has_injected_part_prefs: bool,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        self.options.dispatch(
            has_injected_sketch_prefs,
            has_injected_part_prefs,
            method,
            request,
        )
    }

    /// Dispatch `w3a` core methods (`sheetMetal.*`, `flatPattern.*`, `pointClouds.*`, `threads.*`).
    pub fn dispatch_w3a_core<'a>(
        &mut self,
        active_part: &'a dyn Fn() -> Result<u64, Error>,
        active_sheet_metal: &'a dyn Fn() -> Result<(u64, &'a ParameterSheet), Error>,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        fn no_open(_: u64) -> bool {
            false
        }
        let docs = ClosureDocAccess {
            active: None,
            has_open: &no_open,
            active_part,
            active_sheet_metal,
        };
        self.dispatch_w3a_docs(&docs, method, request)
    }

    fn dispatch_w3a_docs(
        &mut self,
        docs: &dyn WorkspaceWireDocAccess,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        if w3a::sheet_metal::SHEET_METAL_METHODS.contains(&method) {
            return Some(w3a::sheet_metal::dispatch(
                docs,
                &mut self.sheet_metal,
                method,
                request,
            ));
        }
        if w3a::flat_pattern::FLAT_PATTERN_METHODS.contains(&method) {
            return Some(w3a::flat_pattern::dispatch(
                docs,
                &mut self.sheet_metal,
                method,
                request,
            ));
        }
        if w3a::point_clouds::POINT_CLOUD_METHODS.contains(&method) {
            return Some(w3a::point_clouds::dispatch(
                docs,
                &mut self.point_clouds,
                &mut self.point_cloud_plane_counter,
                method,
                request,
            ));
        }
        if w3a::threads_api::THREAD_API_METHODS.contains(&method) {
            return Some(w3a::threads_api::dispatch(method, request));
        }
        None
    }

    /// Mirror canonical `view.*` camera mutations into `views.*` named-view capture state.
    pub(crate) fn sync_active_camera(
        &mut self,
        doc_id: u64,
        camera: oblikovati_api::wire::CameraView,
    ) {
        self.views_styles.sync_active_camera(doc_id, camera);
    }

    /// Whether `id` was registered via `commands.create`.
    pub(crate) fn has_custom_command(&self, id: &str) -> bool {
        self.ui_commands.has_custom_command(id)
    }

    /// Whether built-in command `id` was disabled via `commands.setState`.
    pub(crate) fn is_builtin_disabled(&self, id: &str) -> bool {
        self.ui_commands.is_builtin_disabled(id)
    }

    /// Dispatch `theme.active` or `theme.list` against the workspace's semantic theme library.
    pub(crate) fn dispatch_theme(&self, method: &str) -> Option<Result<Vec<u8>, Error>> {
        Self::THEME_QUERY_METHODS
            .contains(&method)
            .then(|| Self::apply_theme(&self.theme_library, method))
    }

    /// Dispatch any workspace-owned wire extension method against `docs`.
    pub(crate) fn dispatch_all(
        &mut self,
        docs: &dyn WorkspaceWireDocAccess,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        self.dispatch_w3a_docs(docs, method, request)
            .or_else(|| self.views_styles.dispatch(docs, method, request))
            .or_else(|| self.dispatch_shell_ui_core(method, request))
            .or_else(|| self.dispatch_options(false, false, method, request))
            .or_else(|| self.dispatch_theme(method))
    }
}
