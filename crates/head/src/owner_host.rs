// SPDX-License-Identifier: GPL-2.0-only
use super::*;
pub(super) fn borrowed_host<'a, O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &'a mut FileWorkspace<O, W, F>,
    guids: &'a mut dyn GuidSource,
    version: &'a str,
    factory: &'a mut dyn DocumentObserverFactory<Observer = O>,
    scenes: &'a mut crate::part_scene::DesktopPartScenes,
    construction: &'a oblikovati_martensite::planar_curve::MartensiteSketchConstruction,
    captures: &'a mut Option<crate::DesktopWindowCaptures>,
) -> FileHost<'a, O, W, F> {
    let host = FileHost::new(files, guids, version)
        .with_observer_factory(factory)
        .with_part_topology(scenes)
        .with_assembly_display_limits((
            crate::part_scene::DISPLAY_MESH.chord_error,
            crate::part_scene::DISPLAY_MESH.angular_error,
        ))
        .with_sketch_construction(construction, Default::default())
        .with_sketch_corner_construction(construction, Default::default());
    match captures {
        Some(captures) => host.with_window_capture(captures),
        None => host,
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    /// Borrow the canonical caller for UI commands on this owner; example: `Client::new(owner.document_host())`.
    pub fn document_host(&mut self) -> FileHost<'_, O, W, F> {
        self.synchronize_sketch_edit();
        let editing = self.sketch_inspection_edit();
        let host = owner_host::borrowed_host(
            &mut self.files,
            &mut self.guids,
            &self.version,
            &mut self.factory,
            &mut self.part_scenes,
            &self.sketch_construction,
            &mut self.window_captures,
        )
        .with_drawing_views(&self.drawing_projection_access)
        .with_sketch_edit(editing)
        .with_marking_menus(&mut self.marking_menus)
        .with_keymap(&mut self.keymap)
        .with_color_schemes(&mut self.color_schemes)
        .with_transient_brep(&mut self.transient_brep)
        .with_unified_ux(&mut self.unified_ux)
        .with_startup_projection(self.sketch_options.auto_project_origin);
        let host = match self.part_store.as_mut() {
            Some(store) => host.with_part_preferences(store.as_mut()),
            None => host,
        };
        let host = match self.marking_store.as_mut() {
            Some(store) => host.with_marking_store(store.as_mut()),
            None => host,
        };
        let host = match self.keymap_store.as_mut() {
            Some(store) => host.with_keymap_store(store.as_mut()),
            None => host,
        };
        let host = match &self.extrusion_access {
            Some(backend) => host.with_extrusion(backend),
            None => host,
        };
        let host = match &self.fillet_access {
            Some(backend) => host.with_fillet(backend),
            None => host,
        };
        match &self.themes {
            Some(library) => host.with_themes(library),
            None => host,
        }
    }

    /// Enable view capture with an injected output configuration.
    ///
    /// # Example
    /// ```no_run
    /// fn configure<O: oblikovati_session::TransactionObserver, W: oblikovati_session::workspace::WorkspaceObserver, F: oblikovati_persistence::file_access::DocumentFiles, G: oblikovati_model::identity::GuidSource, R: oblikovati_automation::DocumentObserverFactory<Observer = O> + oblikovati_head::HeadInvalidation, S: oblikovati_automation::dispatch::DispatchWakeup>(owner: oblikovati_head::DesktopOwner<O, W, F, G, R, S>, cap: oblikovati_head::DesktopWindowCaptures) {
    ///     let _ = owner.with_window_captures(cap);
    /// }
    /// ```
    pub fn with_window_captures(mut self, captures: crate::DesktopWindowCaptures) -> Self {
        self.window_captures = Some(captures);
        self
    }

    /// Configure certified extrusion and scene replay.
    ///
    /// # Example
    /// ```no_run
    /// fn configure<O: oblikovati_session::TransactionObserver, W: oblikovati_session::workspace::WorkspaceObserver, F: oblikovati_persistence::file_access::DocumentFiles, G: oblikovati_model::identity::GuidSource, R: oblikovati_automation::DocumentObserverFactory<Observer = O> + oblikovati_head::HeadInvalidation, S: oblikovati_automation::dispatch::DispatchWakeup>(owner: oblikovati_head::DesktopOwner<O, W, F, G, R, S>, res: oblikovati_martensite::PrismResolution) {
    ///     let _ = owner.with_extrusion_resolution(res);
    /// }
    /// ```
    pub fn with_extrusion_resolution(
        self,
        resolution: oblikovati_martensite::PrismResolution,
    ) -> Result<Self, String> {
        self.with_extrusion_policy(oblikovati_martensite::PrismResolutionPolicy::Fixed(
            resolution,
        ))
    }

    /// Clone only the queued worker transport.
    ///
    /// # Example
    /// ```no_run
    /// fn borrow<O: oblikovati_session::TransactionObserver, W: oblikovati_session::workspace::WorkspaceObserver, F: oblikovati_persistence::file_access::DocumentFiles, G: oblikovati_model::identity::GuidSource, R: oblikovati_automation::DocumentObserverFactory<Observer = O> + oblikovati_head::HeadInvalidation, S: oblikovati_automation::dispatch::DispatchWakeup>(owner: &oblikovati_head::DesktopOwner<O, W, F, G, R, S>) {
    ///     let _ = owner.caller();
    /// }
    /// ```
    pub fn caller(&self) -> QueuedCaller<S> {
        self.caller.clone()
    }

    /// Inspect immutable document ownership.
    ///
    /// # Example
    /// ```no_run
    /// fn borrow<O: oblikovati_session::TransactionObserver, W: oblikovati_session::workspace::WorkspaceObserver, F: oblikovati_persistence::file_access::DocumentFiles, G: oblikovati_model::identity::GuidSource, R: oblikovati_automation::DocumentObserverFactory<Observer = O> + oblikovati_head::HeadInvalidation, S: oblikovati_automation::dispatch::DispatchWakeup>(owner: &oblikovati_head::DesktopOwner<O, W, F, G, R, S>) {
    ///     let _ = owner.documents();
    /// }
    /// ```
    pub fn documents(&self) -> &FileWorkspace<O, W, F> {
        &self.files
    }

    /// Inspect documents that refused the latest native close.
    ///
    /// # Example
    /// ```no_run
    /// fn inspect<O: oblikovati_session::TransactionObserver, W: oblikovati_session::workspace::WorkspaceObserver, F: oblikovati_persistence::file_access::DocumentFiles, G: oblikovati_model::identity::GuidSource, R: oblikovati_automation::DocumentObserverFactory<Observer = O> + oblikovati_head::HeadInvalidation, S: oblikovati_automation::dispatch::DispatchWakeup>(owner: &oblikovati_head::DesktopOwner<O, W, F, G, R, S>) {
    ///     let _ = owner.refused_close();
    /// }
    /// ```
    pub fn refused_close(&self) -> &[u64] {
        &self.refused_close
    }

    /// Return document ownership after queue retirement, including a failed window run.
    ///
    /// # Example
    /// ```no_run
    /// fn take<O: oblikovati_session::TransactionObserver, W: oblikovati_session::workspace::WorkspaceObserver, F: oblikovati_persistence::file_access::DocumentFiles, G: oblikovati_model::identity::GuidSource, R: oblikovati_automation::DocumentObserverFactory<Observer = O> + oblikovati_head::HeadInvalidation, S: oblikovati_automation::dispatch::DispatchWakeup>(owner: oblikovati_head::DesktopOwner<O, W, F, G, R, S>) {
    ///     let _ = owner.into_documents();
    /// }
    /// ```
    pub fn into_documents(mut self) -> FileWorkspace<O, W, F> {
        self.dispatch.close();
        self.files
    }
}
