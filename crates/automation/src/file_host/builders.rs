// SPDX-License-Identifier: GPL-2.0-only
//! Optional services for the file host.
use super::*;
impl<'a, O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileHost<'a, O, W, F> {
    /// Borrow owned files and identity generation; example: `FileHost::new(&mut files, &mut guids, "alpha")`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = new(/* ... */);
    /// ```
    pub fn new(
        files: &'a mut FileWorkspace<O, W, F>,
        source: &'a mut dyn GuidSource,
        version: &'a str,
    ) -> Self {
        Self {
            context: RefCell::new(FileContext {
                marking_menus: None,
                marking_store: None,
                keymap: None,
                keymap_store: None,
                color_schemes: None,
                themes: None,
                window_capture: None,
                sketch_edit: None,
                files,
                source,
                version,
                observers: None,
                external: None,
                sketch_preferences: None,
                part_preferences: None,
                startup_project_origin: true,
                part_topology: None,
                part_view_display: None,
                assembly_display_limits: None,
                assembly_producer: None,
                part_update: None,
                extrusion: None,
                fillet: None,
                drawing_views: None,
                sketch_construction: None,
                sketch_corner_construction: None,
                transient_brep: Default::default(),
                unified_ux: Default::default(),
                facet_cache: Default::default(),
                ext: Default::default(),
            }),
        }
    }
    /// Set the current display producer identity.
    /// Example: `host.with_assembly_producer(Ok(digest))`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_assembly_producer(/* ... */);
    /// ```
    pub fn with_assembly_producer(mut self, producer: Result<String, String>) -> Self {
        self.context.get_mut().assembly_producer = Some(producer);
        self
    }
    /// Set the active display quality for saved assembly views.
    /// Example: `host.with_assembly_display_limits((0.05, 0.5))`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_assembly_display_limits(/* ... */);
    /// ```
    pub fn with_assembly_display_limits(mut self, limits: (f64, f64)) -> Self {
        self.context.get_mut().assembly_display_limits = Some(limits);
        self
    }
    /// Inject part replay ownership; example: `host.with_part_update(&mut replay)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_part_update(/* ... */);
    /// ```
    pub fn with_part_update(
        mut self,
        replay: &'a mut dyn crate::PartUpdateAccess<O, W, F>,
    ) -> Self {
        self.context.get_mut().part_update = Some(replay);
        self
    }
    /// Share the desktop's marking menus; example: `host.with_marking_menus(&mut menus)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_marking_menus(/* ... */);
    /// ```
    pub fn with_marking_menus(
        mut self,
        menus: &'a mut oblikovati_model::marking_menu::MarkingMenus,
    ) -> Self {
        self.context.get_mut().marking_menus = Some(menus);
        self
    }
    /// Share marking-menu storage; example: `host.with_marking_store(&mut store)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_marking_store(/* ... */);
    /// ```
    pub fn with_marking_store(
        mut self,
        store: &'a mut dyn oblikovati_model::marking_menu::MarkingMenuPreferenceAccess,
    ) -> Self {
        self.context.get_mut().marking_store = Some(store);
        self
    }
    /// Share the application keymap; example: `host.with_keymap(&mut keymap)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_keymap(/* ... */);
    /// ```
    pub fn with_keymap(mut self, keymap: &'a mut oblikovati_model::keymap::Keymap) -> Self {
        self.context.get_mut().keymap = Some(keymap);
        self
    }
    /// Share keymap storage; example: `host.with_keymap_store(&mut store)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_keymap_store(/* ... */);
    /// ```
    pub fn with_keymap_store(
        mut self,
        store: &'a mut dyn oblikovati_model::keymap::KeymapPreferenceAccess,
    ) -> Self {
        self.context.get_mut().keymap_store = Some(store);
        self
    }
    /// Supply exact drawing projection; example: `host.with_drawing_views(&backend)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_drawing_views(/* ... */);
    /// ```
    pub fn with_drawing_views(
        mut self,
        backend: &'a dyn crate::DrawingViewProjectionAccess,
    ) -> Self {
        self.context.get_mut().drawing_views = Some(backend);
        self
    }
    /// Supply profile discovery and candidate validation; example: `host.with_extrusion(&backend)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_extrusion(/* ... */);
    /// ```
    pub fn with_extrusion(mut self, backend: &'a dyn crate::ExtrudeRegionAccess) -> Self {
        self.context.get_mut().extrusion = Some(backend);
        self
    }
    /// Supply exact Fillet body resolution and validation; example: `host.with_fillet(&backend)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_fillet(/* ... */);
    /// ```
    pub fn with_fillet(mut self, backend: &'a dyn crate::FilletAccess) -> Self {
        self.context.get_mut().fillet = Some(backend);
        self
    }
    /// Borrow the application viewport palettes; example: `host.with_color_schemes(&mut registry)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_color_schemes(/* ... */);
    /// ```
    pub fn with_color_schemes(
        mut self,
        registry: &'a mut oblikovati_model::color_scheme::ColorSchemeRegistry,
    ) -> Self {
        self.context.get_mut().color_schemes = Some(registry);
        self
    }
    /// Share the application theme library; example: `host.with_themes(&library)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_themes(/* ... */);
    /// ```
    pub fn with_themes(mut self, library: &'a oblikovati_model::theme::ThemeLibrary) -> Self {
        self.context.get_mut().themes = Some(library);
        self
    }
    /// Inject the native capture queue; example: `host.with_window_capture(&mut captures)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_window_capture(/* ... */);
    /// ```
    pub fn with_window_capture(mut self, capture: &'a mut dyn crate::WindowCaptureAccess) -> Self {
        self.context.get_mut().window_capture = Some(capture);
        self
    }
    /// Supply current desktop edit state without changing the document recipe.
    /// Example: `host.with_sketch_edit(Some(edit.clone()))`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_sketch_edit(/* ... */);
    /// ```
    pub fn with_sketch_edit(mut self, edit: Option<crate::SketchInspectionEdit>) -> Self {
        self.context.get_mut().sketch_edit = edit;
        self
    }
    /// Share the native exact-reference owner; example: `host.with_part_topology(&mut scenes)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_part_topology(/* ... */);
    /// ```
    pub fn with_part_topology(
        mut self,
        references: &'a mut dyn crate::PartTopologyAccess<O, W, F>,
    ) -> Self {
        self.context.get_mut().part_topology = Some(references);
        self
    }
    /// Inject the desktop camera for part-view transitions; example: `host.with_part_view_display(&mut display)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_part_view_display(/* ... */);
    /// ```
    pub fn with_part_view_display(
        mut self,
        display: &'a mut dyn crate::PartViewDisplayAccess,
    ) -> Self {
        self.context.get_mut().part_view_display = Some(display);
        self
    }
    /// Share a session-scoped transient B-Rep registry across calls; example: `host.with_transient_brep(&mut registry)`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_transient_brep(/* ... */);
    /// ```
    pub fn with_transient_brep(
        mut self,
        registry: &'a mut oblikovati_martensite::TransientBrepRegistry,
    ) -> Self {
        self.context.get_mut().transient_brep =
            crate::brep_host::TransientBrepStore::Borrowed(registry);
        self
    }

    /// Share session-scoped Unified Surfacing state (symmetry, collections, inspect) across calls (#4249).
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_unified_ux(/* ... */);
    /// ```
    pub fn with_unified_ux(mut self, state: &'a mut crate::unified_ux::UnifiedUxState) -> Self {
        self.context.get_mut().unified_ux = crate::unified_ux::UnifiedUxStore::Borrowed(state);
        self
    }
}
