// SPDX-License-Identifier: GPL-2.0-only
//! The views of a document as windows: each view has its own camera, and one of them is in front.

use crate::{
    CameraState, Workspace, WorkspaceError, new_window_options::camera_with,
    shell_state::DocumentViewsState, workspace_state::WorkspaceState,
};
use oblikovati_api::{
    types::{
        DisplayModeEnum, GRAPHICS_VIEW_TYPE, ORTHOGRAPHIC_PROJECTION, Point, ProjectionTypeEnum,
        Vector,
    },
    wire::{CameraView, ViewInfo},
};
use oblikovati_foundation::{DocumentId, NamedViews};
use oblikovati_storage::{DocumentFiles, ViewOptics};

/// The number of a window is above the bits of its document in the window identity.
const NUMBER_SHIFT: u32 = 40;

/// One window of an open document. The number stays with the window when another one closes.
///
/// # Example
/// ```
/// let document = oblikovati_foundation::DocumentId::new(4).unwrap();
/// let first = oblikovati_workspace::DocumentWindow { document, number: 1, active: true };
/// assert_eq!(first.id(), 4);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentWindow {
    pub document: DocumentId,
    pub number: u32,
    /// In front of the other windows of the same document.
    pub active: bool,
}

impl DocumentWindow {
    /// The first window has the identity of its document; each other window has its own.
    ///
    /// # Example
    /// ```
    /// let document = oblikovati_foundation::DocumentId::new(4).unwrap();
    /// let second = oblikovati_workspace::DocumentWindow { document, number: 2, active: true };
    /// assert_ne!(second.id(), document.raw());
    /// ```
    pub fn id(&self) -> u64 {
        self.document.raw() | (u64::from(self.number.saturating_sub(1)) << NUMBER_SHIFT)
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The windows of all documents that ever had more than one, in the order of the documents.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).document_windows().is_empty());
    /// ```
    pub fn document_windows(&self) -> Vec<DocumentWindow> {
        self.state.document_windows()
    }

    /// The names of the cameras that the active document keeps, in the order of the alphabet.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).camera_names().is_empty());
    /// ```
    pub fn camera_names(&self) -> Vec<String> {
        let cameras = self.document_cameras().into_iter();
        let cameras = cameras.flat_map(NamedViews::entries);
        cameras.map(|(name, _)| name.to_owned()).collect()
    }

    /// The cameras that the active document keeps; `None` without a document.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).document_cameras().is_none());
    /// ```
    pub fn document_cameras(&self) -> Option<&NamedViews> {
        let document = self.active_document()?;
        Some(&document.metadata().named_views)
    }

    /// Open one more window on the active document, with the camera of the window in front.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).open_document_window().is_err());
    /// ```
    pub fn open_document_window(&mut self) -> Result<DocumentWindow, WorkspaceError> {
        let document = self.active_document_id().ok_or_else(|| {
            WorkspaceError::NotFound("new window: expected an active document, got none".into())
        })?;
        self.state.add_view(document, String::new(), true);
        let front = self.state.front_window(document);
        front.ok_or_else(|| no_window(document.raw()))
    }

    /// Bring the window `id` and its document to the front, with the camera of that window.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).activate_document_window(7).is_err());
    /// ```
    pub fn activate_document_window(&mut self, id: u64) -> Result<(), WorkspaceError> {
        let (document, index) = self.state.find_window(id)?;
        self.set_active_document(document)?;
        self.state.activate_view(document, index);
        Ok(())
    }

    /// The camera and the display mode of the window `id`, and the change count of each document
    /// that it shows. The picture of the window stays correct while these are equal.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).window_view(7).is_err());
    /// ```
    pub fn window_view(&self, id: u64) -> Result<WindowView, WorkspaceError> {
        self.state.window_view(id)
    }

    /// Change the camera of the window `id`, also while another window is in front.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{CameraState, MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.set_window_camera(7, &CameraState::default()).is_err());
    /// ```
    pub fn set_window_camera(
        &mut self,
        id: u64,
        camera: &CameraState,
    ) -> Result<(), WorkspaceError> {
        self.state.set_window_camera(id, camera)
    }

    /// Close one of several windows; the document stays open.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).close_document_window(7).is_err());
    /// ```
    pub fn close_document_window(&mut self, id: u64) -> Result<(), WorkspaceError> {
        let (document, index) = self.state.find_window(id)?;
        self.state.close_view(document, index)
    }
}

/// The camera, the display mode, and the `(document, change count)` pairs of a window.
type WindowView = (CameraState, DisplayModeEnum, Vec<(u64, u64)>);

fn no_window(id: u64) -> WorkspaceError {
    WorkspaceError::NotFound(format!(
        "window {id}: expected a window of an open document"
    ))
}

impl WorkspaceState {
    fn document_windows(&self) -> Vec<DocumentWindow> {
        let known = self.shell.stores.document_views.iter();
        let several = known.filter(|(_, state)| state.numbers != [1]);
        several
            .flat_map(|(&document, state)| windows_of(document, state))
            .collect()
    }

    fn front_window(&self, document: DocumentId) -> Option<DocumentWindow> {
        let state = self.shell.stores.document_views.get(&document)?;
        windows_of(document, state).find(|window| window.active)
    }

    /// The document of a window, and the position of its view while another view is in front of it.
    /// A document that never had a second window has its own identity as the window identity.
    pub(crate) fn window_place(
        &self,
        id: u64,
    ) -> Result<(DocumentId, Option<usize>), WorkspaceError> {
        if let Ok((document, index)) = self.find_window(id) {
            let front = self.shell.stores.document_views[&document].active_index;
            return Ok((document, (index != front).then_some(index)));
        }
        let document = DocumentId::new(id).map_err(|_| no_window(id))?;
        self.document(document).ok_or_else(|| no_window(id))?;
        Ok((document, None))
    }

    fn window_view(&self, id: u64) -> Result<WindowView, WorkspaceError> {
        let (document, back) = self.window_place(id)?;
        let revision = self.generations_below(document);
        let Some(index) = back else {
            let (camera, _) = self.camera_for_document(document);
            return Ok((camera, self.shown_display_mode(document), revision));
        };
        let state = &self.shell.stores.document_views[&document];
        let view = &state.views[index];
        let camera = CameraState {
            optics: state.optics[index],
            ..camera_of(&view.camera)
        };
        Ok((camera, view.display_mode, revision))
    }

    fn shown_display_mode(&self, document: DocumentId) -> DisplayModeEnum {
        match self.active_document_id() == Some(document) {
            true => self.display_mode(),
            false => self.document_display_mode(document),
        }
    }

    fn set_window_camera(&mut self, id: u64, camera: &CameraState) -> Result<(), WorkspaceError> {
        let (document, back) = self.window_place(id)?;
        let Some(index) = back else {
            let (_, projection) = self.camera_for_document(document);
            self.set_document_camera_view(document, &camera_view(camera, projection));
            self.set_document_optics(document, camera.optics);
            return Ok(());
        };
        let state = self.document_views(document);
        let shown = &mut state.views[index].camera;
        *shown = camera_view(camera, shown.projection);
        state.optics[index] = camera.optics;
        Ok(())
    }

    fn find_window(&self, id: u64) -> Result<(DocumentId, usize), WorkspaceError> {
        let known = self.shell.stores.document_views.iter();
        let mut windows = known.flat_map(|(&document, state)| {
            windows_of(document, state).enumerate().collect::<Vec<_>>()
        });
        let found = windows.find(|(_, window)| window.id() == id);
        found
            .map(|(index, window)| (window.document, index))
            .ok_or_else(|| no_window(id))
    }

    pub(crate) fn document_views(&mut self, document: DocumentId) -> &mut DocumentViewsState {
        let (camera, mode) = (
            self.document_camera_view(document),
            self.document_display_mode(document),
        );
        let views = &mut self.shell.stores.document_views;
        views
            .entry(document)
            .or_insert_with(|| DocumentViewsState::new_with_camera(camera, mode))
    }

    /// Add a view and bring it to the front of its document.
    pub(crate) fn add_view(
        &mut self,
        document: DocumentId,
        name: String,
        copy_camera: bool,
    ) -> ViewInfo {
        let settings = self.document_window_settings(document);
        let camera = self.new_view_camera(document, copy_camera, settings.new_window_projection);
        let display_mode = settings.new_window_display_mode;
        let optics = copy_camera.then(|| self.document_optics(document));
        let state = self.document_views(document);
        let index = state.views.len();
        state.push_view(
            new_view_info(index, name, camera, display_mode),
            optics.unwrap_or_default(),
        );
        self.activate_view(document, index);
        self.document_views(document).views[index].clone()
    }

    fn new_view_camera(
        &self,
        document: DocumentId,
        copy_camera: bool,
        projection: ProjectionTypeEnum,
    ) -> CameraView {
        if copy_camera {
            self.document_camera_view(document)
        } else {
            let (camera, proj) = camera_with(projection);
            camera_view(&camera, proj)
        }
    }

    /// The view that goes to the back keeps the camera that it has now.
    pub(crate) fn activate_view(&mut self, document: DocumentId, index: usize) {
        let camera = self.document_camera_view(document);
        let mode = self.document_display_mode(document);
        let optics = self.document_optics(document);
        let state = self.document_views(document);
        let front = state.active_index;
        if front != index {
            state.views[front].camera = camera;
            state.views[front].display_mode = mode;
            state.optics[front] = optics;
            state.bring_to_front(index);
            let mode = state.views[index].display_mode;
            self.show_kept_camera(document, index);
            self.set_document_display_mode(document, mode);
        }
    }

    /// Give the document the camera that its view `index` kept in the back.
    fn show_kept_camera(&mut self, document: DocumentId, index: usize) {
        let state = self.document_views(document);
        let (camera, optics) = (state.views[index].camera.clone(), state.optics[index]);
        self.set_document_camera_view(document, &camera);
        self.set_document_optics(document, optics);
    }

    fn document_optics(&self, document: DocumentId) -> ViewOptics {
        self.camera_for_document(document).0.optics
    }

    fn set_document_optics(&mut self, document: DocumentId, optics: ViewOptics) {
        if self.active_document_id() == Some(document) {
            self.camera_mut().optics = optics;
        } else if let Some(kept) = self.session_scalars.document_cameras.get_mut(&document) {
            kept.0.optics = optics;
        }
    }

    /// The view beside a closed front view comes forward with its camera.
    pub(crate) fn close_view(
        &mut self,
        document: DocumentId,
        index: usize,
    ) -> Result<(), WorkspaceError> {
        let state = self.document_views(document);
        let (count, front) = (state.views.len(), state.active_index);
        if count <= 1 {
            return Err(last_view_close_err(state, index, count));
        }
        let next = drop_view_at(state, index, front);
        if front == index {
            self.show_kept_camera(document, next);
        }
        Ok(())
    }

    /// Only the active document has its camera in the viewport; the others keep a copy.
    pub(crate) fn document_camera_view(&self, document: DocumentId) -> CameraView {
        if self.active_document_id() == Some(document) {
            return camera_view(self.camera(), self.camera_projection());
        }
        let (camera, projection) = self.camera_for_document(document);
        camera_view(&camera, projection)
    }

    pub(crate) fn set_document_camera_view(&mut self, document: DocumentId, view: &CameraView) {
        if self.active_document_id() == Some(document) {
            apply_camera_view(self, view);
            return;
        }
        let (mut camera, _) = self.camera_for_document(document);
        point_camera(&mut camera, view);
        let kept = (camera, view.projection);
        self.session_scalars.document_cameras.insert(document, kept);
    }
}

fn windows_of(
    document: DocumentId,
    state: &DocumentViewsState,
) -> impl Iterator<Item = DocumentWindow> + '_ {
    let numbered = state.numbers.iter().enumerate();
    numbered.map(move |(index, &number)| DocumentWindow {
        document,
        number,
        active: index == state.active_index,
    })
}

fn new_view_info(
    index: usize,
    name: String,
    camera: CameraView,
    display_mode: DisplayModeEnum,
) -> ViewInfo {
    ViewInfo {
        index: index as i64,
        name: view_name(index, name),
        active: false,
        view_type: GRAPHICS_VIEW_TYPE,
        camera,
        display_mode,
    }
}

fn drop_view_at(state: &mut DocumentViewsState, index: usize, front: usize) -> usize {
    state.views.remove(index);
    state.numbers.remove(index);
    state.optics.remove(index);
    let next = if front >= index {
        front.saturating_sub(1)
    } else {
        front
    };
    state.bring_to_front(next);
    next
}

fn last_view_close_err(state: &DocumentViewsState, index: usize, count: usize) -> WorkspaceError {
    let name = state.views.first().map_or("View 1", |view| &view.name);
    WorkspaceError::Invalid(format!(
        "views.close: view index {index} ({name:?}) with view count {count}: expected view count > 1"
    ))
}

fn view_name(index: usize, name: String) -> String {
    if name.trim().is_empty() {
        format!("View {}", index + 1)
    } else {
        name
    }
}

pub(crate) fn camera_view(camera: &CameraState, projection: ProjectionTypeEnum) -> CameraView {
    let point = |[x, y, z]: [f64; 3]| Point { x, y, z };
    let [x, y, z] = camera.up;
    CameraView {
        eye: point(camera.eye),
        target: point(camera.target),
        up: Vector { x, y, z },
        fov: camera.fov_degrees.to_radians(),
        projection,
    }
}

fn camera_of(view: &CameraView) -> CameraState {
    let mut camera = CameraState {
        orthographic: view.projection == ORTHOGRAPHIC_PROJECTION,
        ..CameraState::default()
    };
    point_camera(&mut camera, view);
    camera
}

fn point_camera(camera: &mut CameraState, view: &CameraView) {
    camera.eye = [view.eye.x, view.eye.y, view.eye.z];
    camera.target = [view.target.x, view.target.y, view.target.z];
    camera.up = [view.up.x, view.up.y, view.up.z];
    camera.fov_degrees = view.fov.to_degrees();
}

pub(crate) fn apply_camera_view(ws: &mut WorkspaceState, view: &CameraView) {
    point_camera(ws.camera_mut(), view);
    ws.set_camera_projection(view.projection);
}
