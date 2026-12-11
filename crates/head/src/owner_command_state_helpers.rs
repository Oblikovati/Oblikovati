// SPDX-License-Identifier: GPL-2.0-only
//! Helper builders for `DesktopOwner::gui_command_state` to keep `owner_command_state.rs` modular.

impl_desktop_owner! {
    pub(super) fn gui_inference_scope(
        &self,
    ) -> Result<
        (
            Option<oblikovati_api::wire::SketchInferenceScopeView>,
            Option<String>,
        ),
        String,
    > {
        let Some(edit) = self.active_sketch_edit() else {
            return Ok((None, None));
        };
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|error| error.to_string())?;
        let sketch_index =
            crate::sketch_geometric::wire_sketch_index(&session.snapshot().sketches, edit.sketch)?;
        let (scope, entities, error) = match session.sketch_inference_scope(edit.sketch) {
            Ok(scope) => (
                scope.mode().clone(),
                scope.selected().iter().map(|id| id.0).collect(),
                None,
            ),
            Err(error) => (
                oblikovati_api::types::INFERENCE_SCOPE_CURRENT_COMMAND,
                Vec::new(),
                Some(error.to_string()),
            ),
        };
        let view = oblikovati_api::wire::SketchInferenceScopeView {
            sketch_index,
            scope,
            entities: Some(entities),
        };
        Ok((Some(view), error))
    }

    pub(super) fn gui_drawing_documents(
        &self,
    ) -> Result<
        std::collections::BTreeMap<
            u64,
            oblikovati_gui::declarative::view_models::drawing::GuiDrawingDocument,
        >,
        String,
    > {
        use crate::runtime::gui_dto_bridge::ToGui;
        let workspace = self.files.workspace();
        let mut drawings = std::collections::BTreeMap::new();
        for &id in workspace.documents() {
            let session = workspace.session(id).map_err(|cause| cause.to_string())?;
            if let Some(drawing) = &session.snapshot().drawing {
                drawings.insert(id, drawing.to_gui());
            }
        }
        Ok(drawings)
    }

    pub(super) fn gui_empty_command_snapshot(
        &self,
        theme: Option<oblikovati_gui::GuiThemeState>,
        color_scheme: Option<oblikovati_gui::GuiColorSchemeState>,
        template_sizes: Vec<(oblikovati_gui::GuiTemplateKind, u64)>,
        template_size_issue: Option<String>,
        template_materials: Vec<oblikovati_gui::GuiTemplateMaterialEntry>,
    ) -> oblikovati_gui::GuiCommandState {
        oblikovati_gui::GuiCommandState {
            window_maximized: false,
            orientation_selection_locked: self.orientation_lock,
            marking_menus: Some(self.marking_menus.clone()),
            sketch_classic_menu: self.marking_menu_display.classic,
            marking_menu_display: self.marking_menu_display,
            keymap: Some(self.keymap.clone()),
            keymap_bindings: self.keymap.catalog(),
            ui_scale: self.gui_ui_scale(),
            sketch_options: Some(self.sketch_options.clone()),
            part_options: self.part_store.as_ref().map(|store| store.part_options()),
            recent_documents: self.gui_recent_rows(),
            inspected_file: self.inspected_file.clone(),
            theme,
            color_scheme,
            projects: self.gui_projects(),
            project_file_result: self.project_file_result.clone(),
            project_templates: self.project_template_catalog.templates.clone(),
            project_template_revision: self.project_template_revision,
            project_template_issue: self.project_template_catalog.issue.clone(),
            layout_warning: self.layout_creation.warning(),
            template_sizes,
            template_size_issue,
            template_materials,
            document_loading: self.gui_document_loading(),
            rules: self.rules.snapshot(None),
            command_bar: self.gui_command_bar_state(),
            ..Default::default()
        }
    }

    pub(super) fn gui_model_state_table(
        &mut self,
        document: u64,
    ) -> Result<
        (
            bool,
            Option<std::sync::Arc<oblikovati_api::wire::ModelStateTableView>>,
        ),
        String,
    > {
        let (generation, is_part) = {
            let s = self
                .files
                .workspace()
                .session(document)
                .map_err(|e| e.to_string())?;
            (s.generation(), s.snapshot().model_states.is_some())
        };
        let table = is_part
            .then(|| {
                let files = &self.files;
                self.model_state_table_cache.get(document, generation, || {
                    oblikovati_api::client::Client::new(oblikovati_automation::FileQueryHost::new(
                        files,
                    ))
                    .model_states()
                    .get_table(&oblikovati_api::json::EmptyObject::default())
                    .map_err(|e| e.to_string())
                })
            })
            .transpose()?;
        Ok((is_part, table))
    }
}
