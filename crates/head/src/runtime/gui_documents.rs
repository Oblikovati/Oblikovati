// SPDX-License-Identifier: GPL-2.0-only
//! Projection of the workspace's open documents into the GUI document list and tabs (#4304).

use super::DesktopRuntime;
use oblikovati_api::{
    types::{
        DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DOCUMENT_PRESENTATION, DocumentType,
    },
    wire::DocumentInfo,
};
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_gui::{GuiCommandState, GuiDocumentStorage};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

type GuiDocumentsSnapshot = (
    Option<(u64, DocumentType)>,
    Vec<DocumentInfo>,
    BTreeMap<u64, GuiDocumentStorage>,
);

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn build_frame_commands(&self) -> GuiCommandState {
        let (active_doc, open_docs, doc_storage) = self.active_gui_documents();
        let sketch_active = self.is_sketch_authoring_active(self.workspace.active_document_id());
        let mut commands =
            self.shell
                .build_workspace_commands(active_doc, open_docs, doc_storage, sketch_active);
        commands.prompts = self.effective_frame_prompts();
        commands.window_chrome = self.frame.window_chrome;
        commands.document_pictures_available = self.frame.takes_pictures;
        self.apply_preferences(&mut commands);
        self.apply_pick_filter(&mut commands);
        self.apply_recent_files(&mut commands);
        self.apply_template_catalog(&mut commands);
        commands
            .inspected_file
            .clone_from(&self.frame.inspected_file);
        self.apply_selection_view(&mut commands);
        commands.section_view = self.frame.section_view.clone();
        commands.constraint_dialog = self.frame.constraint_dialog;
        self.apply_constraint_filters(&mut commands);
        commands.curvature_settings = self.frame.curvature_settings;
        commands.text_editor = self.shown_text_editor();
        commands.drawing_prompt = self.frame.drawing_prompt.shown.clone();
        commands.chooses_model_file = self.frame.drawing_prompt.chooses_model;
        commands.document_loading = self.loading_file();
        commands.sketch_move = self.frame.sketch_move;
        commands.viewport_menu = self.viewport_menu();
        commands.view_axes = self.view_axes();
        commands.theme.clone_from(&self.frame.theme);
        commands.color_scheme = self.color_scheme().ok();
        self.apply_document_projection(&mut commands);
        self.apply_shown_sheets(&mut commands);
        self.apply_deferred_drawing(&mut commands);
        self.apply_model_selection(&mut commands);
        self.apply_selection_place(&mut commands);
        self.apply_sketch_state(&mut commands);
        self.apply_sketch_grid(&mut commands);
        self.apply_origin_items(&mut commands);
        self.apply_sketch_annotations(&mut commands);
        self.apply_sketch_pick(&mut commands);
        self.apply_measure(&mut commands);
        self.apply_gizmo_lines(&mut commands);
        self.apply_free_move(&mut commands);
        self.apply_placement(&mut commands);
        self.apply_select_other(&mut commands);
        commands.suppression_notice = self.frame.waiting_suppression.is_some();
        commands.sheet_notice.clone_from(&self.frame.sheet_notice);
        self.apply_addin_menu(&mut commands);
        self.apply_window_state(&mut commands);
        self.apply_document_windows(&mut commands);
        self.apply_in_place_edit(&mut commands);
        self.apply_component_creation(&mut commands);
        self.apply_component_properties(&mut commands);
        commands.style_editor = self.shown_style_editor();
        commands.table_editor = self.shown_table_editor();
        commands.table_source_folder = self.table_source_folder();
        self.apply_dimension_properties(&mut commands);
        self.apply_relationship_window(&mut commands);
        self.apply_motion_window(&mut commands);
        commands.appearance.clone_from(&self.frame.appearance.shown);
        self.apply_pattern_window(&mut commands);
        self.apply_copy_window(&mut commands);
        self.apply_simplify(&mut commands);
        self.apply_pointed_component(&mut commands);
        self.apply_analysis(&mut commands);
        self.apply_bill_window(&mut commands);
        commands
    }

    fn effective_frame_prompts(&self) -> oblikovati_foundation::PromptPreferences {
        use oblikovati_foundation::{ApplicationPrompt, PromptFrequency};
        let mut prompts = self.frame.prompt_preferences;
        if prompts.exit_environment == PromptFrequency::OncePerOperation
            && self
                .frame
                .shown_once_prompts
                .contains(&ApplicationPrompt::ExitEnvironment)
        {
            prompts.exit_environment = PromptFrequency::SuppressForSession;
        }
        prompts
    }

    pub(super) fn is_sketch_authoring_active(&self, active_id: Option<DocumentId>) -> bool {
        let Some(id) = active_id else {
            return false;
        };
        self.frame
            .edited_sketch
            .is_some_and(|edited| edited.document == id)
            || self.sketch3d_panels.active_panel().is_some()
    }

    pub(super) fn active_gui_documents(&self) -> GuiDocumentsSnapshot {
        let active_id = self.workspace.active_document_id();
        let active_doc = self
            .workspace
            .active_document()
            .map(|doc| (doc.id().raw(), to_gui_doc_type(doc.kind())));
        let open_docs = self
            .workspace
            .documents()
            .iter()
            .filter(|(id, _)| !self.workspace.is_background_document(**id))
            .map(|(&id, doc)| build_gui_doc_info(&self.workspace, id, doc, active_id))
            .collect();
        (
            active_doc,
            open_docs,
            collect_gui_doc_storage(&self.workspace),
        )
    }
}

fn collect_gui_doc_storage<F: DocumentFiles>(
    ws: &oblikovati_workspace::Workspace<F>,
) -> BTreeMap<u64, GuiDocumentStorage> {
    ws.documents()
        .iter()
        .map(|(&id, doc)| {
            (
                id.raw(),
                GuiDocumentStorage {
                    path: doc.path().map(|p| p.to_string_lossy().into_owned()),
                    unsaved_edits: doc.is_dirty(),
                },
            )
        })
        .collect()
}

fn build_gui_doc_info<F: DocumentFiles>(
    ws: &oblikovati_workspace::Workspace<F>,
    id: oblikovati_foundation::DocumentId,
    doc: &oblikovati_workspace::OpenDocument,
    active_id: Option<oblikovati_foundation::DocumentId>,
) -> DocumentInfo {
    let name = non_empty_doc_title(doc.display_name(), id.raw());
    DocumentInfo {
        id: id.raw(),
        name,
        type_: doc_kind_wire_label(doc.kind()).to_owned(),
        sub_type: doc.metadata().sub_type.clone(),
        dirty: doc.is_dirty(),
        visible: true,
        active: active_id == Some(id),
        express: ws.is_express_document(id),
    }
}

fn non_empty_doc_title(raw: &str, raw_id: u64) -> String {
    let clean = raw.replace('\0', "");
    if clean.trim().is_empty() {
        format!("Document{raw_id}")
    } else {
        clean
    }
}

fn to_gui_doc_type(kind: DocumentKind) -> DocumentType {
    match kind {
        DocumentKind::Part => DOCUMENT_PART,
        DocumentKind::Assembly => DOCUMENT_ASSEMBLY,
        DocumentKind::Drawing => DOCUMENT_DRAWING,
        DocumentKind::Presentation => DOCUMENT_PRESENTATION,
    }
}

fn doc_kind_wire_label(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Part => "part",
        DocumentKind::Assembly => "assembly",
        DocumentKind::Drawing => "drawing",
        DocumentKind::Presentation => "presentation",
    }
}
