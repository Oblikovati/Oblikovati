// SPDX-License-Identifier: GPL-2.0-only
//! Extended `documents.*`, `files.*`, `workSurfaces.*`, `browser.*`, and stateful `sketch.*` routes.
use super::*;
use std::collections::BTreeMap;

mod browser_panes;
mod documents_ext;
mod files_api;
mod work_surfaces;

/// Additional document methods wired on `FileHost`.
pub const DOCUMENTS_EXT_METHODS: [&str; 5] = [
    METHOD_DOCUMENTS_EXPORT,
    METHOD_DOCUMENTS_IMPORT,
    METHOD_DOCUMENTS_LIST_FILE_REFERENCES,
    METHOD_DOCUMENTS_LIST_SUB_TYPES,
    METHOD_DOCUMENTS_REGISTER_SUB_TYPE,
];

/// File-identity and file-reference methods wired on `FileHost`.
pub const FILES_METHODS: [&str; 3] = [
    METHOD_FILES_GET,
    METHOD_FILES_LIST_REFERENCES,
    METHOD_FILES_REPLACE_REFERENCE,
];

/// Construction work-surface methods wired on `FileHost`.
pub const WORK_SURFACE_METHODS: [&str; 4] = [
    METHOD_WORK_SURFACES_LIST,
    METHOD_WORK_SURFACES_GET,
    METHOD_WORK_SURFACES_RENAME,
    METHOD_WORK_SURFACES_SET_VISIBLE,
];

/// Add-in browser pane methods wired on `FileHost`.
pub const BROWSER_METHODS: [&str; 3] = [
    METHOD_BROWSER_LIST_PANES,
    METHOD_BROWSER_SET_PANE,
    METHOD_BROWSER_DELETE_PANE,
];

pub(super) struct FileHostExtState {
    pub(super) sketch_ext: crate::sketches::ext_state::SketchExtState,
    wire_ext: oblikovati_workspace::WorkspaceWireExtensions,
    pub(super) shell_ui: crate::shell_ui_api::ShellUiState,
    pub(super) w3a: crate::w3a::Wave3aState,
    sub_types: Vec<DocumentSubTypeInfo>,
    browser_panes: Vec<BrowserPaneSpec>,
    replaced_refs: BTreeMap<(String, String), String>,
    work_surface_visibility: BTreeMap<(u64, String), bool>,
}

impl Default for FileHostExtState {
    fn default() -> Self {
        Self {
            sketch_ext: Default::default(),
            wire_ext: Default::default(),
            shell_ui: Default::default(),
            w3a: Default::default(),
            sub_types: documents_ext::default_sub_types(),
            browser_panes: Vec::new(),
            replaced_refs: BTreeMap::new(),
            work_surface_visibility: BTreeMap::new(),
        }
    }
}

fn active_sheet_metal_part<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<(u64, &oblikovati_parameters::ParameterSheet), Error> {
    let doc_id = crate::part_owner::active_part(files)?;
    let info = files
        .document_info(doc_id)
        .map_err(|cause| Error(cause.to_string()))?;
    if info.sub_type != oblikovati_api::types::SUB_TYPE_SHEET_METAL_PART.0 {
        return Err(Error(format!(
            "sheetMetal: the active part is not a sheet-metal part (create it with subType {:?})",
            oblikovati_api::types::SUB_TYPE_SHEET_METAL_PART.0
        )));
    }
    let session = files
        .workspace()
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?;
    Ok((doc_id, &session.snapshot().parameters))
}

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileContext<'_, O, W, F> {
    pub(super) fn activate_part_design_view(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let reply = crate::part_view_display::activate(
            self.files,
            &mut self.part_topology,
            &mut self.part_view_display,
            decode(METHOD_PART_DESIGN_VIEWS_ACTIVATE, request)?,
        )?;
        if let Ok(doc_id) = crate::part_owner::active_part(self.files)
            && let Ok(session) = self.files.workspace().session(doc_id)
            && let Some(active) = session
                .snapshot()
                .part_design_views
                .as_ref()
                .and_then(|v| v.active())
        {
            self.unified_ux
                .as_mut()
                .sync_active_view_collections(doc_id, active.hidden_collection_ids());
        }
        Ok(reply)
    }

    pub(super) fn ext_dispatch(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_SKETCH_GET_FORMAT_MODES => Some(self.ext.sketch_ext.get_format_modes()),
            METHOD_SKETCH_SET_FORMAT_MODES => Some(
                decode(method, request).and_then(|req| self.ext.sketch_ext.set_format_modes(req)),
            ),
            METHOD_SKETCH_GET_CUSTOM_LINE_TYPE => Some(
                decode(method, request)
                    .and_then(|req| self.ext.sketch_ext.get_custom_line_type(self.files, req)),
            ),
            METHOD_SKETCH_SET_CUSTOM_LINE_TYPE => Some(
                decode(method, request)
                    .and_then(|req| self.ext.sketch_ext.set_custom_line_type(self.files, req)),
            ),
            METHOD_SKETCH_ADD_FILL_REGION => Some(
                decode(method, request)
                    .and_then(|req| self.ext.sketch_ext.add_fill_region(self.files, req)),
            ),
            METHOD_SKETCH_PLAN_MOVE => Some(
                decode(method, request)
                    .and_then(|req| self.ext.sketch_ext.plan_move(self.files, req)),
            ),
            METHOD_SKETCH_COMMIT_MOVE => Some(
                decode(method, request)
                    .and_then(|req| self.ext.sketch_ext.commit_move(self.files, req)),
            ),
            METHOD_DOCUMENTS_LIST_SUB_TYPES => {
                Some(documents_ext::list_sub_types(&self.ext.sub_types))
            }
            METHOD_DOCUMENTS_REGISTER_SUB_TYPE => Some(
                decode(method, request)
                    .and_then(|req| documents_ext::register_sub_type(&mut self.ext.sub_types, req)),
            ),
            METHOD_DOCUMENTS_LIST_FILE_REFERENCES => {
                Some(decode(method, request).and_then(|req| {
                    documents_ext::list_file_references(self.files, &self.ext.replaced_refs, req)
                }))
            }
            METHOD_DOCUMENTS_IMPORT => Some(
                decode(method, request)
                    .and_then(|req| documents_ext::import_document(self.files, req)),
            ),
            METHOD_DOCUMENTS_EXPORT => Some(decode(method, request).and_then(|req| {
                documents_ext::export_document(self.files, &mut self.part_topology, req)
            })),
            METHOD_FILES_GET => {
                Some(decode(method, request).and_then(|req| files_api::get(self.files, req)))
            }
            METHOD_FILES_LIST_REFERENCES => Some(decode(method, request).and_then(|req| {
                files_api::list_references(self.files, &self.ext.replaced_refs, req)
            })),
            METHOD_FILES_REPLACE_REFERENCE => Some(decode(method, request).and_then(|req| {
                files_api::replace_reference(self.files, &mut self.ext.replaced_refs, req)
            })),
            METHOD_WORK_SURFACES_LIST => Some(work_surfaces::list(
                self.files,
                &mut self.part_topology,
                &self.ext.work_surface_visibility,
            )),
            METHOD_WORK_SURFACES_GET => Some(decode(method, request).and_then(|req| {
                work_surfaces::get(
                    self.files,
                    &mut self.part_topology,
                    &self.ext.work_surface_visibility,
                    req,
                )
            })),
            METHOD_WORK_SURFACES_RENAME => Some(decode(method, request).and_then(|req| {
                work_surfaces::rename(
                    self.files,
                    &mut self.part_topology,
                    &self.ext.work_surface_visibility,
                    req,
                )
            })),
            METHOD_WORK_SURFACES_SET_VISIBLE => Some(decode(method, request).and_then(|req| {
                work_surfaces::set_visible(
                    self.files,
                    &mut self.part_topology,
                    &mut self.ext.work_surface_visibility,
                    req,
                )
            })),
            METHOD_BROWSER_LIST_PANES => Some(browser_panes::list_panes(&self.ext.browser_panes)),
            METHOD_BROWSER_SET_PANE => Some(
                decode(method, request)
                    .and_then(|req| browser_panes::set_pane(&mut self.ext.browser_panes, req)),
            ),
            METHOD_BROWSER_DELETE_PANE => Some(
                decode(method, request)
                    .and_then(|req| browser_panes::delete_pane(&mut self.ext.browser_panes, req)),
            ),
            _ if crate::assembly_reps_api::handles(method) => {
                Some(crate::assembly_reps_api::apply(self.files, method, request))
            }
            _ => self
                .unified_ux
                .as_mut()
                .dispatch(
                    self.files,
                    &mut self.part_update,
                    &mut self.part_topology,
                    method,
                    request,
                )
                .or_else(|| {
                    let active_part = || crate::part_owner::active_part(self.files);
                    let active_sm = || active_sheet_metal_part(self.files);
                    self.ext
                        .wire_ext
                        .dispatch_w3a_core(&active_part, &active_sm, method, request)
                })
                .or_else(|| {
                    self.ext.w3a.dispatch(
                        self.files,
                        &mut self.part_update,
                        &mut self.part_topology,
                        method,
                        request,
                    )
                })
                .or_else(|| {
                    let has_open = |id: u64| self.files.workspace().session(id).is_ok();
                    self.ext.wire_ext.dispatch_views_styles(
                        self.files.workspace().active_document(),
                        &has_open,
                        method,
                        request,
                    )
                })
                .or_else(|| {
                    self.ext.shell_ui.dispatch(
                        &mut self.ext.wire_ext,
                        self.files,
                        self.source,
                        self.version,
                        &mut self.transient_brep,
                        self.keymap.as_deref(),
                        self.sketch_preferences.is_some(),
                        self.part_preferences.is_some(),
                        method,
                        request,
                    )
                }),
        }
    }
}
