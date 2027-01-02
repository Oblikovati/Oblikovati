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
        self.apply_frame_chrome_and_settings(&mut commands);
        self.apply_frame_dialogs_and_menus(&mut commands);
        self.apply_frame_document_and_sketch(&mut commands);
        self.apply_frame_assembly_and_tools(&mut commands);
        self.apply_contextual_authoring(&mut commands, sketch_active);
        commands
    }

    fn apply_contextual_authoring(&self, commands: &mut GuiCommandState, sketch_active: bool) {
        commands.freeform_display = self.frame.freeform_display;
        commands.shape_generator_mesh_view = self.frame.shape_generator_mesh_view;
        if sketch_active || commands.document_type != Some(DOCUMENT_PART) {
            return;
        }
        if self.frame.in_shape_generator {
            commands.authoring = oblikovati_gui::GuiAuthoringContext::ShapeGenerator;
        } else if self.frame.in_freeform {
            commands.authoring = oblikovati_gui::GuiAuthoringContext::Freeform;
        }
    }

    fn apply_frame_chrome_and_settings(&self, commands: &mut GuiCommandState) {
        commands.prompts = self.effective_frame_prompts();
        commands.window_chrome = self.frame.window_chrome;
        commands.document_pictures_available = self.frame.takes_pictures;
        self.apply_preferences(commands);
        self.apply_pick_filter(commands);
        self.apply_recent_files(commands);
        self.apply_template_catalog(commands);
        commands
            .inspected_file
            .clone_from(&self.frame.inspected_file);
        self.apply_selection_view(commands);
        self.apply_constraint_filters(commands);
        commands.curvature_settings = self.frame.curvature_settings;
        self.apply_sketch_windows(commands);
        commands.sketch_image_window = self.sketch_image_window();
        commands.sketch_import_window = self.sketch_import_window();
        commands.theme.clone_from(&self.frame.theme);
        commands.color_scheme = self.color_scheme().ok();
    }

    fn apply_sketch_windows(&self, commands: &mut GuiCommandState) {
        commands.spline_tension = self.shown_spline_tension();
        commands.close_loop_notice = self.shows_close_loop_notice();
        commands.sketch_doctor = self.shown_sketch_doctor();
        commands.curve_format = self.curve_format_window();
        commands.path_text = self.shown_path_text();
        commands.only_sketch_shown = self.shows_only_sketch();
    }

    fn apply_frame_dialogs_and_menus(&self, commands: &mut GuiCommandState) {
        commands.section_view = self.shown_section_view();
        commands.analysis_visible = self.surface_shader().is_some();
        commands.constraint_dialog = self.frame.constraint_dialog;
        commands.edits_sketch_block = self.edits_sketch_block();
        commands.text_editor = self.shown_text_editor();
        commands.chooses_model_file = self.chooses_file_of_model();
        commands.document_loading = self.loading_file();
        commands.sketch_move = self.frame.sketch_move;
        commands.viewport_menu = self.viewport_menu();
        self.offer_text_edit(&mut commands.viewport_menu);
        commands.view_axes = self.view_axes();
        commands.suppression_notice = self.frame.waiting_suppression.is_some();
        commands.sheet_notice.clone_from(&self.frame.sheet_notice);
        commands.image_view.clone_from(&self.frame.image_view);
        commands.style_editor = self.shown_style_editor();
        commands.table_editor = self.shown_table_editor();
        commands.table_source_folder = self.table_source_folder();
        self.apply_editor_windows(commands);
    }

    /// The file dialog gives the model of a view, or the document of linked parameters.
    fn chooses_file_of_model(&self) -> bool {
        self.frame.drawing_prompt.chooses_model || self.frame.chooses_link_source
    }

    /// The windows that edit one item of the document.
    fn apply_editor_windows(&self, commands: &mut GuiCommandState) {
        commands.layout_component = self.shown_layout_file();
        commands.sketch_text = self.shown_sketch_text_controls();
        commands.drawing_prompt = self.frame.drawing_prompt.shown.clone();
        commands.appearance.clone_from(&self.frame.appearance.shown);
        let material = self.frame.material_editor.as_ref();
        commands.material_editor = material.map(|open| open.shown.clone());
        commands.model_state_table = self.shown_state_table();
    }

    fn apply_frame_document_and_sketch(&self, commands: &mut GuiCommandState) {
        self.apply_document_projection(commands);
        self.apply_shown_sheets(commands);
        self.apply_deferred_drawing(commands);
        self.apply_model_selection(commands);
        commands.can_copy = self.can_copy_picks();
        self.apply_selection_place(commands);
        self.apply_sketch_state(commands);
        self.apply_sketch_grid(commands);
        self.apply_origin_items(commands);
        self.apply_sketch_annotations(commands);
        self.apply_sketch_pick(commands);
        self.apply_measure(commands);
        self.apply_gizmo_lines(commands);
        self.apply_handles(commands);
        self.apply_split_marks(commands);
        self.apply_evaluations(commands);
        self.apply_select_other(commands);
        self.apply_dimension_properties(commands);
    }

    fn apply_evaluations(&self, commands: &mut GuiCommandState) {
        self.apply_continuity_badges(commands);
        self.apply_locators(commands);
        self.draw_shown_names(commands);
        self.apply_subdiv_check(commands);
        self.draw_grid_marks(commands);
        self.draw_query_inputs(commands);
        self.apply_dynamic_section(commands);
        self.apply_cross_sections(commands);
    }

    fn apply_frame_assembly_and_tools(&self, commands: &mut GuiCommandState) {
        self.apply_free_move(commands);
        self.apply_placement(commands);
        self.apply_addin_menu(commands);
        self.apply_window_state(commands);
        self.apply_document_windows(commands);
        self.apply_finish_history(commands);
        self.apply_in_place_edit(commands);
        self.apply_component_creation(commands);
        self.apply_component_properties(commands);
        self.apply_relationship_window(commands);
        self.apply_motion_window(commands);
        self.apply_pattern_window(commands);
        self.apply_copy_window(commands);
        self.apply_simplify(commands);
        self.apply_pointed_component(commands);
        self.apply_analysis(commands);
        self.apply_bill_window(commands);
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
