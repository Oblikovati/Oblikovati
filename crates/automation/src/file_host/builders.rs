// SPDX-License-Identifier: GPL-2.0-only
//! Optional services for the file host.
use super::*;

#[derive(Default)]
pub(super) struct FileHostAux<'a> {
    pub(super) marking_menus: Option<&'a mut oblikovati_model::marking_menu::MarkingMenus>,
    pub(super) marking_store:
        Option<&'a mut dyn oblikovati_model::marking_menu::MarkingMenuPreferenceAccess>,
    pub(super) keymap: Option<&'a mut oblikovati_model::keymap::Keymap>,
    pub(super) keymap_store: Option<&'a mut dyn oblikovati_model::keymap::KeymapPreferenceAccess>,
    pub(super) color_schemes: Option<&'a mut oblikovati_model::color_scheme::ColorSchemeRegistry>,
    pub(super) themes: Option<&'a oblikovati_model::theme::ThemeLibrary>,
    pub(super) window_capture: Option<&'a mut dyn crate::WindowCaptureAccess>,
    pub(super) sketch_edit: Option<crate::SketchInspectionEdit>,
    pub(super) sketch_construction: Option<SketchConstructionAccess<'a>>,
    pub(super) sketch_corner_construction: Option<(
        &'a dyn oblikovati_model::sketch::SketchCornerConstruction,
        oblikovati_model::sketch::SketchConstructionPolicy,
    )>,
    pub(super) part_view_display: Option<&'a mut dyn crate::PartViewDisplayAccess>,
    pub(super) assembly_display_limits: Option<(f64, f64)>,
    pub(super) assembly_producer: Option<Result<String, String>>,
    pub(super) extrusion: Option<&'a dyn crate::ExtrudeRegionAccess>,
    pub(super) fillet: Option<&'a dyn crate::FilletAccess>,
    pub(super) sketch_preferences: Option<&'a mut dyn SketchPreferenceAccess>,
    pub(super) part_preferences: Option<&'a mut dyn PartPreferenceAccess>,
    pub(super) startup_project_origin: bool,
    pub(super) transient_brep: crate::brep_host::TransientBrepStore<'a>,
    pub(super) unified_ux: crate::unified_ux::UnifiedUxStore<'a>,
    pub(super) facet_cache: crate::body_queries::BodyFacetCache,
}

impl FileHostAux<'_> {
    pub(super) fn new() -> Self {
        Self {
            startup_project_origin: true,
            ..Self::default()
        }
    }
}

impl<'a, O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileHost<'a, O, W, F> {
    /// Borrow owned files and identity generation; example: `FileHost::new(&mut files, &mut guids, "alpha")`.
    pub fn new(
        files: &'a mut FileWorkspace<O, W, F>,
        source: &'a mut dyn GuidSource,
        version: &'a str,
    ) -> Self {
        Self {
            context: RefCell::new(FileContext {
                files,
                source,
                version,
                observers: None,
                external: None,
                part_topology: None,
                part_update: None,
                drawing_views: None,
                ext: Default::default(),
                aux: FileHostAux::new(),
            }),
        }
    }
    /// Set the current display producer identity.
    /// Example: `host.with_assembly_producer(Ok(digest))`.
    pub fn with_assembly_producer(mut self, producer: Result<String, String>) -> Self {
        self.context.get_mut().aux.assembly_producer = Some(producer);
        self
    }
    /// Set the active display quality for saved assembly views.
    /// Example: `host.with_assembly_display_limits((0.05, 0.5))`.
    pub fn with_assembly_display_limits(mut self, limits: (f64, f64)) -> Self {
        self.context.get_mut().aux.assembly_display_limits = Some(limits);
        self
    }
    /// Inject part replay ownership; example: `host.with_part_update(&mut replay)`.
    pub fn with_part_update(
        mut self,
        replay: &'a mut dyn crate::PartUpdateAccess<O, W, F>,
    ) -> Self {
        self.context.get_mut().part_update = Some(replay);
        self
    }
    /// Share the desktop's marking menus; example: `host.with_marking_menus(&mut menus)`.
    pub fn with_marking_menus(
        mut self,
        menus: &'a mut oblikovati_model::marking_menu::MarkingMenus,
    ) -> Self {
        self.context.get_mut().aux.marking_menus = Some(menus);
        self
    }
    /// Share marking-menu storage; example: `host.with_marking_store(&mut store)`.
    pub fn with_marking_store(
        mut self,
        store: &'a mut dyn oblikovati_model::marking_menu::MarkingMenuPreferenceAccess,
    ) -> Self {
        self.context.get_mut().aux.marking_store = Some(store);
        self
    }
    /// Share the application keymap; example: `host.with_keymap(&mut keymap)`.
    pub fn with_keymap(mut self, keymap: &'a mut oblikovati_model::keymap::Keymap) -> Self {
        self.context.get_mut().aux.keymap = Some(keymap);
        self
    }
    /// Share keymap storage; example: `host.with_keymap_store(&mut store)`.
    pub fn with_keymap_store(
        mut self,
        store: &'a mut dyn oblikovati_model::keymap::KeymapPreferenceAccess,
    ) -> Self {
        self.context.get_mut().aux.keymap_store = Some(store);
        self
    }
    /// Supply exact drawing projection; example: `host.with_drawing_views(&backend)`.
    pub fn with_drawing_views(
        mut self,
        backend: &'a dyn crate::DrawingViewProjectionAccess,
    ) -> Self {
        self.context.get_mut().drawing_views = Some(backend);
        self
    }
    /// Supply profile discovery and candidate validation; example: `host.with_extrusion(&backend)`.
    pub fn with_extrusion(mut self, backend: &'a dyn crate::ExtrudeRegionAccess) -> Self {
        self.context.get_mut().aux.extrusion = Some(backend);
        self
    }
    /// Supply exact Fillet body resolution and validation; example: `host.with_fillet(&backend)`.
    pub fn with_fillet(mut self, backend: &'a dyn crate::FilletAccess) -> Self {
        self.context.get_mut().aux.fillet = Some(backend);
        self
    }
    /// Borrow the application viewport palettes; example: `host.with_color_schemes(&mut registry)`.
    pub fn with_color_schemes(
        mut self,
        registry: &'a mut oblikovati_model::color_scheme::ColorSchemeRegistry,
    ) -> Self {
        self.context.get_mut().aux.color_schemes = Some(registry);
        self
    }
    /// Share the application theme library; example: `host.with_themes(&library)`.
    pub fn with_themes(mut self, library: &'a oblikovati_model::theme::ThemeLibrary) -> Self {
        self.context.get_mut().aux.themes = Some(library);
        self
    }
    /// Inject the native capture queue; example: `host.with_window_capture(&mut captures)`.
    pub fn with_window_capture(mut self, capture: &'a mut dyn crate::WindowCaptureAccess) -> Self {
        self.context.get_mut().aux.window_capture = Some(capture);
        self
    }
    /// Supply current desktop edit state without changing the document recipe.
    /// Example: `host.with_sketch_edit(Some(edit.clone()))`.
    pub fn with_sketch_edit(mut self, edit: Option<crate::SketchInspectionEdit>) -> Self {
        self.context.get_mut().aux.sketch_edit = edit;
        self
    }
    /// Share the native exact-reference owner; example: `host.with_part_topology(&mut scenes)`.
    pub fn with_part_topology(
        mut self,
        references: &'a mut dyn crate::PartTopologyAccess<O, W, F>,
    ) -> Self {
        self.context.get_mut().part_topology = Some(references);
        self
    }
    /// Inject the desktop camera for part-view transitions; example: `host.with_part_view_display(&mut display)`.
    pub fn with_part_view_display(
        mut self,
        display: &'a mut dyn crate::PartViewDisplayAccess,
    ) -> Self {
        self.context.get_mut().aux.part_view_display = Some(display);
        self
    }
    /// Share a session-scoped transient B-Rep registry across calls; example: `host.with_transient_brep(&mut registry)`.
    pub fn with_transient_brep(
        mut self,
        registry: &'a mut oblikovati_martensite::TransientBrepRegistry,
    ) -> Self {
        self.context.get_mut().aux.transient_brep =
            crate::brep_host::TransientBrepStore::Borrowed(registry);
        self
    }

    /// Share session-scoped Unified Surfacing state (symmetry, collections, inspect) across calls (#4249).
    ///
    /// # Example
    /// ```no_run
    /// fn f<'a, O: oblikovati_session::TransactionObserver, W: oblikovati_session::workspace::WorkspaceObserver, F: oblikovati_persistence::file_access::DocumentFiles>(host: oblikovati_automation::FileHost<'a, O, W, F>, state: &'a mut oblikovati_automation::UnifiedUxState) { let _ = host.with_unified_ux(state); }
    /// ```
    pub fn with_unified_ux(mut self, state: &'a mut crate::unified_ux::UnifiedUxState) -> Self {
        self.context.get_mut().aux.unified_ux = crate::unified_ux::UnifiedUxStore::Borrowed(state);
        self
    }
}
