// SPDX-License-Identifier: GPL-2.0-only
//! Read/write state accessors on [`Workspace`].

use crate::{
    events::DomainEventBus, preferences::WorkspacePreferences, project::DesignProject,
    propagation::WorkspaceDependencies, session::OpenDocument, types::CameraState,
    workspace::Workspace,
};
use oblikovati_api::types::{DisplayModeEnum, ProjectionTypeEnum};
use oblikovati_command_core::{CommandCatalog, CommandRepl, KeyboardRouter};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeMap;

impl<F: DocumentFiles> Workspace<F> {
    /// Borrow the underlying document storage backend.
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.files();
    /// ```
    pub fn files(&self) -> &F {
        &self.files
    }

    /// Borrow the underlying document storage backend mutably.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.files_mut();
    /// ```
    pub fn files_mut(&mut self) -> &mut F {
        &mut self.files
    }

    /// Borrow the active [`DesignProject`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.project();
    /// ```
    pub fn project(&self) -> &DesignProject {
        &self.state.project
    }

    /// Borrow the active [`DesignProject`] mutably.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.project_mut();
    /// ```
    pub fn project_mut(&mut self) -> &mut DesignProject {
        &mut self.state.project
    }

    /// Borrow the workspace [`WorkspacePreferences`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.preferences();
    /// ```
    pub fn preferences(&self) -> &WorkspacePreferences {
        &self.state.preferences
    }

    /// Borrow the workspace [`WorkspacePreferences`] mutably.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.preferences_mut();
    /// ```
    pub fn preferences_mut(&mut self) -> &mut WorkspacePreferences {
        &mut self.state.preferences
    }

    /// The commands and shortcuts that the workspace refused at its start. The application works
    /// without them, thus it must show this list to the user.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.startup_problems().is_empty());
    /// ```
    pub fn startup_problems(&self) -> &[String] {
        &self.state.startup_problems
    }

    /// The first status text of an application: "Ready", or what the start refused.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(Workspace::new(MemoryDocumentFiles::default()).startup_status(), "Ready");
    /// ```
    pub fn startup_status(&self) -> String {
        match self.startup_problems() {
            [] => "Ready".into(),
            problems => problems.join("; "),
        }
    }

    /// Borrow the unified [`CommandCatalog`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.catalog();
    /// ```
    pub fn catalog(&self) -> &CommandCatalog {
        self.state.catalog()
    }

    /// Borrow the workspace [`CommandRepl`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.repl();
    /// ```
    pub fn repl(&self) -> &CommandRepl {
        &self.state.repl
    }

    /// Borrow the workspace [`CommandRepl`] mutably.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.repl_mut();
    /// ```
    pub fn repl_mut(&mut self) -> &mut CommandRepl {
        self.state.repl_mut()
    }

    /// Borrow the workspace [`KeyboardRouter`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.router();
    /// ```
    pub fn router(&self) -> &KeyboardRouter {
        &self.state.router
    }

    /// Borrow the workspace [`DomainEventBus`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.events();
    /// ```
    pub fn events(&self) -> &DomainEventBus {
        &self.state.events
    }

    /// Borrow the workspace [`DomainEventBus`] mutably.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.events_mut();
    /// ```
    pub fn events_mut(&mut self) -> &mut DomainEventBus {
        &mut self.state.events
    }

    /// Borrow the cross-document [`WorkspaceDependencies`] graph and snapshot cache.
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.dependencies();
    /// ```
    pub fn dependencies(&self) -> &WorkspaceDependencies {
        &self.state.dependencies
    }

    /// Borrow the cross-document [`WorkspaceDependencies`] graph mutably.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.dependencies_mut();
    /// ```
    pub fn dependencies_mut(&mut self) -> &mut WorkspaceDependencies {
        &mut self.state.dependencies
    }

    /// Borrow the live clipping planes and their revision, which changes with each
    /// `view.setClippingPlanes`.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.live_clipping().0.planes.is_none());
    /// ```
    pub fn live_clipping(&self) -> (&oblikovati_api::wire::ClippingPlanesView, u64) {
        let clipping = &self.state.aux.live_clipping;
        (&clipping.view, clipping.revision)
    }

    /// Borrow the active viewport [`CameraState`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.camera();
    /// ```
    pub fn camera(&self) -> &CameraState {
        self.state.camera()
    }

    /// Borrow the active viewport [`CameraState`] mutably.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.camera_mut();
    /// ```
    pub fn camera_mut(&mut self) -> &mut CameraState {
        self.state.camera_mut()
    }

    /// Return the active viewport [`ProjectionTypeEnum`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert_eq!(ws.camera_projection(), oblikovati_api::types::ORTHOGRAPHIC_PROJECTION);
    /// ```
    pub fn camera_projection(&self) -> ProjectionTypeEnum {
        self.state.camera_projection()
    }

    /// Update the active viewport [`ProjectionTypeEnum`] and synchronize `camera().orthographic`.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// ws.set_camera_projection(oblikovati_api::types::PERSPECTIVE_PROJECTION);
    /// ```
    pub fn set_camera_projection(&mut self, projection: ProjectionTypeEnum) {
        self.state.set_camera_projection(projection);
    }

    /// Return the current studio [`DisplayModeEnum`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.display_mode();
    /// ```
    pub fn display_mode(&self) -> DisplayModeEnum {
        self.state.display_mode()
    }

    /// Set the current studio [`DisplayModeEnum`].
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// ws.set_display_mode(oblikovati_api::types::SHADED_WITH_EDGES_RENDERING);
    /// ```
    pub fn set_display_mode(&mut self, mode: DisplayModeEnum) {
        self.state.set_display_mode(mode);
    }

    /// The lights of the scene, as `lighting.listLights` gives them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(Workspace::new(MemoryDocumentFiles::default()).lights().len(), 1);
    /// ```
    pub fn lights(&self) -> &[oblikovati_api::wire::LightInfo] {
        &self.state.aux.studio_lighting.lights
    }

    /// The active lighting style.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(workspace.lighting_style().name, "Default");
    /// ```
    pub fn lighting_style(&self) -> &oblikovati_api::wire::LightingStyleView {
        &self.state.aux.studio_lighting.style
    }

    /// The shadows of the view.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).shadows().object_shadows);
    /// ```
    pub fn shadows(&self) -> &oblikovati_api::wire::ShadowSettings {
        self.state.shadows()
    }

    /// Return the active [`DocumentId`], if any document is open.
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.active_document_id().is_none());
    /// ```
    pub fn active_document_id(&self) -> Option<DocumentId> {
        self.state.active_document_id()
    }

    /// Borrow the map of all open documents keyed by [`DocumentId`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.documents().is_empty());
    /// ```
    pub fn documents(&self) -> &BTreeMap<DocumentId, OpenDocument> {
        self.state.documents()
    }

    /// Look up one open document by [`DocumentId`].
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.document(oblikovati_foundation::DocumentId::new(1).unwrap()).is_none());
    /// ```
    pub fn document(&self, id: DocumentId) -> Option<&OpenDocument> {
        self.state.document(id)
    }

    /// Look up one open document mutably by [`DocumentId`].
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.document_mut(oblikovati_foundation::DocumentId::new(1).unwrap()).is_none());
    /// ```
    pub fn document_mut(&mut self, id: DocumentId) -> Option<&mut OpenDocument> {
        self.state.document_mut(id)
    }

    /// Borrow the currently active [`OpenDocument`], if any.
    ///
    /// # Example
    /// ```no_run
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.active_document().is_none());
    /// ```
    pub fn active_document(&self) -> Option<&OpenDocument> {
        self.state.active_document()
    }
}
