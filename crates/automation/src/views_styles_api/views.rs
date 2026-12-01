// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `views.*` (view collection, tiling layout, and named views).

use crate::{decode, encode};
use oblikovati_api::{
    Error,
    types::{
        DisplayModeEnum, GRAPHICS_VIEW_TYPE, LAYOUT_FOUR, LAYOUT_SINGLE, LAYOUT_THREE,
        LAYOUT_TWO_H, LAYOUT_TWO_V, ORTHOGRAPHIC_PROJECTION, Point, SHADED_WITH_EDGES_RENDERING,
        Vector, ViewLayout,
    },
    wire::{
        ActivateViewArgs, AddViewArgs, CameraView, CaptureNamedViewArgs, CloseViewArgs,
        LayoutResult, ListViewsArgs, ListViewsResult, NamedViewInfo, NamedViewRefArgs,
        NamedViewsResult, OKResult, RenameViewArgs, SetLayoutArgs, ViewInfo,
    },
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

#[derive(Clone)]
pub(super) struct ViewRecord {
    pub(super) name: String,
    pub(super) camera: CameraView,
}

#[derive(Clone)]
pub(super) struct DocumentViews {
    pub(super) views: Vec<ViewRecord>,
    pub(super) active_index: usize,
    pub(super) layout: ViewLayout,
    pub(super) named: BTreeMap<String, CameraView>,
}

impl Default for DocumentViews {
    fn default() -> Self {
        Self {
            views: vec![ViewRecord {
                name: "View 1".into(),
                camera: default_camera(),
            }],
            active_index: 0,
            layout: LAYOUT_SINGLE,
            named: BTreeMap::new(),
        }
    }
}

pub(super) fn default_camera() -> CameraView {
    CameraView {
        eye: Point {
            x: 10.0,
            y: 10.0,
            z: 10.0,
        },
        target: Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov: std::f64::consts::FRAC_PI_4,
        projection: ORTHOGRAPHIC_PROJECTION,
    }
}

pub(crate) struct ViewsState {
    pub(super) docs: BTreeMap<u64, DocumentViews>,
    pub(super) display_mode: DisplayModeEnum,
}

impl Default for ViewsState {
    fn default() -> Self {
        Self {
            docs: BTreeMap::new(),
            display_mode: SHADED_WITH_EDGES_RENDERING,
        }
    }
}

pub(super) fn resolve_doc_id<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    requested: u64,
    method: &str,
) -> Result<u64, Error> {
    let doc_id = if requested == 0 {
        files.workspace().active_document().ok_or_else(|| {
            Error(format!(
                "{method}: no active document (pass a non-zero document id or open a document)"
            ))
        })?
    } else {
        requested
    };
    files
        .workspace()
        .session(doc_id)
        .map_err(|_| Error(format!("{method}: no open document with id {doc_id}")))?;
    Ok(doc_id)
}

fn is_valid_layout(layout: ViewLayout) -> bool {
    layout == LAYOUT_SINGLE
        || layout == LAYOUT_TWO_H
        || layout == LAYOUT_TWO_V
        || layout == LAYOUT_THREE
        || layout == LAYOUT_FOUR
}

impl ViewsState {
    pub(super) fn doc_views_mut(&mut self, doc_id: u64) -> &mut DocumentViews {
        self.docs.entry(doc_id).or_default()
    }

    pub(super) fn doc_views(&self, doc_id: u64) -> DocumentViews {
        self.docs.get(&doc_id).cloned().unwrap_or_default()
    }

    fn render_view_info(&self, index: usize, record: &ViewRecord, active: bool) -> ViewInfo {
        ViewInfo {
            index: i64::try_from(index).unwrap_or(i64::MAX),
            name: record.name.clone(),
            active,
            view_type: GRAPHICS_VIEW_TYPE,
            camera: record.camera.clone(),
            display_mode: self.display_mode,
        }
    }

    fn render_list(&self, dv: &DocumentViews) -> ListViewsResult {
        let views = dv
            .views
            .iter()
            .enumerate()
            .map(|(i, v)| self.render_view_info(i, v, i == dv.active_index))
            .collect();
        ListViewsResult {
            views: Some(views),
            active_index: i64::try_from(dv.active_index).unwrap_or(0),
            layout: dv.layout,
        }
    }

    pub(crate) fn list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: ListViewsArgs = decode(method, request)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let dv = self.doc_views(doc_id);
        encode(&self.render_list(&dv))
    }

    pub(crate) fn add<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: AddViewArgs = decode(method, request)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let mode = self.display_mode;
        let dv = self.doc_views_mut(doc_id);
        let camera = if args.copy_active_camera {
            dv.views
                .get(dv.active_index)
                .map(|v| v.camera.clone())
                .unwrap_or_else(default_camera)
        } else {
            default_camera()
        };
        let next_num = dv.views.len() + 1;
        let name = if args.name.trim().is_empty() {
            format!("View {next_num}")
        } else {
            args.name.trim().to_string()
        };
        dv.views.push(ViewRecord {
            name,
            camera: camera.clone(),
        });
        let idx = dv.views.len() - 1;
        dv.active_index = idx;
        let info = ViewInfo {
            index: i64::try_from(idx).unwrap_or(i64::MAX),
            name: dv.views[idx].name.clone(),
            active: true,
            view_type: GRAPHICS_VIEW_TYPE,
            camera,
            display_mode: mode,
        };
        encode(&info)
    }

    pub(crate) fn activate<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: ActivateViewArgs = decode(method, request)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let idx = usize::try_from(args.index)
            .map_err(|_| Error(format!("{method}: view index {} out of range", args.index)))?;
        let dv = self.doc_views_mut(doc_id);
        if idx >= dv.views.len() {
            return Err(Error(format!(
                "{method}: view index {} out of range (have {})",
                args.index,
                dv.views.len()
            )));
        }
        dv.active_index = idx;
        let snapshot = dv.clone();
        encode(&self.render_list(&snapshot))
    }

    pub(crate) fn close<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: CloseViewArgs = decode(method, request)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let idx = usize::try_from(args.index)
            .map_err(|_| Error(format!("{method}: view index {} out of range", args.index)))?;
        let dv = self.doc_views_mut(doc_id);
        if dv.views.len() <= 1 {
            return Err(Error(format!("{method}: cannot close the last view")));
        }
        if idx >= dv.views.len() {
            return Err(Error(format!(
                "{method}: view index {} out of range (have {})",
                args.index,
                dv.views.len()
            )));
        }
        dv.views.remove(idx);
        if dv.active_index >= dv.views.len() {
            dv.active_index = dv.views.len() - 1;
        }
        let snapshot = dv.clone();
        encode(&self.render_list(&snapshot))
    }

    pub(crate) fn rename<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: RenameViewArgs = decode(method, request)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let name = args.name.trim();
        if name.is_empty() {
            return Err(Error(format!("{method}: view name must not be empty")));
        }
        let idx = usize::try_from(args.index)
            .map_err(|_| Error(format!("{method}: view index {} out of range", args.index)))?;
        let mode = self.display_mode;
        let dv = self.doc_views_mut(doc_id);
        let active_index = dv.active_index;
        let record = dv
            .views
            .get_mut(idx)
            .ok_or_else(|| Error(format!("{method}: view index {} out of range", args.index)))?;
        record.name = name.to_string();
        let info = ViewInfo {
            index: args.index,
            name: record.name.clone(),
            active: idx == active_index,
            view_type: GRAPHICS_VIEW_TYPE,
            camera: record.camera.clone(),
            display_mode: mode,
        };
        encode(&info)
    }

    pub(crate) fn get_layout<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: ListViewsArgs = decode(method, request)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let dv = self.doc_views(doc_id);
        encode(&LayoutResult {
            document: args.document,
            layout: dv.layout,
        })
    }

    pub(crate) fn set_layout<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SetLayoutArgs = decode(method, request)?;
        if !is_valid_layout(args.layout) {
            return Err(Error(format!(
                "{method}: unknown ViewLayout {}",
                args.layout.0
            )));
        }
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let dv = self.doc_views_mut(doc_id);
        dv.layout = args.layout;
        encode(&LayoutResult {
            document: args.document,
            layout: dv.layout,
        })
    }

    pub(crate) fn capture_named<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: CaptureNamedViewArgs = decode(method, request)?;
        let name = args.name.trim();
        if name.is_empty() {
            return Err(Error(format!(
                "{method}: named view name must not be empty"
            )));
        }
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let dv = self.doc_views_mut(doc_id);
        let camera = dv
            .views
            .get(dv.active_index)
            .map(|v| v.camera.clone())
            .unwrap_or_else(default_camera);
        dv.named.insert(name.to_string(), camera.clone());
        encode(&NamedViewInfo {
            name: name.to_string(),
            camera,
        })
    }

    pub(crate) fn list_named<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: ListViewsArgs = decode(method, request)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let dv = self.doc_views(doc_id);
        let views = dv
            .named
            .iter()
            .map(|(name, camera)| NamedViewInfo {
                name: name.clone(),
                camera: camera.clone(),
            })
            .collect();
        encode(&NamedViewsResult { views: Some(views) })
    }

    pub(crate) fn restore_named<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: NamedViewRefArgs = decode(method, request)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let dv = self.doc_views_mut(doc_id);
        let camera = dv
            .named
            .get(&args.name)
            .cloned()
            .ok_or_else(|| Error(format!("{method}: no named view {:?}", args.name)))?;
        if let Some(active) = dv.views.get_mut(dv.active_index) {
            active.camera = camera.clone();
        }
        encode(&camera)
    }

    pub(crate) fn delete_named<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: NamedViewRefArgs = decode(method, request)?;
        let doc_id = resolve_doc_id(files, args.document, method)?;
        let dv = self.doc_views_mut(doc_id);
        if dv.named.remove(&args.name).is_none() {
            return Err(Error(format!("{method}: no named view {:?}", args.name)));
        }
        encode(&OKResult { ok: true })
    }
}
