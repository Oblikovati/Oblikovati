// SPDX-License-Identifier: GPL-2.0-only
//! Keep named files distinct when they share a document kind and units.
use super::template_previews::SheetChoice;
use super::template_sort::{ordered_kinds, sort_templates, template_size};
use super::{
    GuiCommandState, GuiDocumentTemplate, GuiTemplateKind, TemplateChooser, TemplateFolder,
};
use crate::{GuiProjectTemplate, GuiShellAction, GuiTemplateUnits};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TemplateChoice {
    BuiltIn(GuiDocumentTemplate),
    Project(GuiProjectTemplate),
}

impl From<GuiDocumentTemplate> for TemplateChoice {
    fn from(template: GuiDocumentTemplate) -> Self {
        Self::BuiltIn(template)
    }
}

impl TemplateChoice {
    pub(super) fn title(&self) -> String {
        match self {
            Self::BuiltIn(template) => template.title(),
            Self::Project(template) => template.title.clone(),
        }
    }

    pub(super) fn accessible_label(&self) -> String {
        match self {
            Self::BuiltIn(template) => template.title(),
            Self::Project(entry) => entry
                .path
                .file_name()
                .and_then(|n| n.to_str())
                .map(str::to_owned)
                .unwrap_or_else(|| entry.title.clone()),
        }
    }

    pub(super) fn kind(&self) -> GuiTemplateKind {
        match self {
            Self::BuiltIn(template) => template.kind,
            Self::Project(template) => template.kind,
        }
    }

    pub(super) fn type_label(&self) -> &'static str {
        GuiDocumentTemplate {
            kind: self.kind(),
            ..Default::default()
        }
        .type_label()
    }

    pub(super) fn unit_label(&self) -> String {
        match self {
            Self::BuiltIn(template) => template.unit_label().into(),
            Self::Project(template) => match template.length_unit {
                "mm" => "Length: millimeters (mm)".into(),
                "in" => "Length: inches (in)".into(),
                unit => format!("Length: {unit}"),
            },
        }
    }

    pub(super) fn bytes(&self, state: &GuiCommandState) -> Option<u64> {
        match self {
            Self::BuiltIn(template) => template_size(state, template.kind),
            Self::Project(template) => Some(template.size),
        }
    }

    pub(super) fn create_action(&self, sheet: SheetChoice) -> GuiShellAction {
        match self {
            Self::Project(template) if sheet == SheetChoice::Layout => {
                GuiShellAction::ChooseLayoutComponent(template.clone())
            }
            Self::BuiltIn(template) => GuiShellAction::CreateDocument(*template),
            Self::Project(template) => GuiShellAction::CreateProjectTemplate(template.clone()),
        }
    }
}

impl TemplateChooser {
    pub(super) fn sync_active_project(&mut self, state: &GuiCommandState) {
        let current = state
            .projects
            .iter()
            .find(|project| project.active)
            .map(|project| project.location.as_str());
        let location_changed = self.active_project_location.as_deref() != current;
        let changed =
            location_changed || self.project_template_revision != state.project_template_revision;
        if self.project_context_seen && changed {
            self.reset_project_selection(state, location_changed);
        }
        self.project_context_seen = true;
        self.project_template_revision = state.project_template_revision;
        if location_changed {
            self.active_project_location = current.map(str::to_owned);
        }
    }

    fn reset_project_selection(&mut self, state: &GuiCommandState, location_changed: bool) {
        self.selected = None;
        // The desktop can render Home before the startup project is loaded.
        if location_changed && self.active_project_location.is_some() {
            self.remembered_project_template = None;
        }
        self.sheet_choice = Default::default();
        self.create_requested = false;
        self.folder = TemplateFolder::default();
        self.folders_behind.clear();
        self.folders_ahead.clear();
        self.clear_gallery_navigation();
        self.reveal_project_folder(state);
    }

    pub(crate) fn remember_project_template(&mut self, path: Option<std::path::PathBuf>) {
        self.remembered_project_template = path;
    }

    pub(crate) fn project_template_path(&self) -> Option<&std::path::Path> {
        match &self.selected {
            Some(TemplateChoice::Project(template)) => Some(&template.path),
            Some(TemplateChoice::BuiltIn(_)) => None,
            None => self.remembered_project_template.as_deref(),
        }
    }

    pub(super) fn restore_project_selection(&mut self, state: &GuiCommandState) {
        if self.selected.is_none()
            && let Some(path) = self.remembered_project_template.as_deref()
            && let Some(template) = state
                .project_templates
                .iter()
                .find(|entry| entry.path == path)
        {
            self.folder = template.folder;
            self.selected = Some(TemplateChoice::Project(template.clone()));
            self.remembered_project_template = None;
        }
    }

    pub(super) fn reveal_project_folder(&mut self, state: &GuiCommandState) {
        let has_entries = |folder| {
            state
                .project_templates
                .iter()
                .any(|entry| entry.folder == folder)
        };
        if self.selected.is_none()
            && !has_entries(self.folder)
            && let Some(folder) = [
                TemplateFolder::Root,
                TemplateFolder::Units(GuiTemplateUnits::Metric),
                TemplateFolder::Units(GuiTemplateUnits::Inch),
            ]
            .into_iter()
            .find(|folder| has_entries(*folder))
        {
            self.folder = folder;
        }
    }

    pub(super) fn catalog(
        &self,
        state: &GuiCommandState,
        kinds: &[GuiTemplateKind],
    ) -> Vec<TemplateChoice> {
        if state.project_templates.is_empty() {
            return match self.folder {
                TemplateFolder::Units(units) => built_in_catalog(state, kinds, self.sort, units),
                TemplateFolder::Root => Vec::new(),
            };
        }
        let mut entries = self.project_catalog_entries(state, kinds);
        sort_templates(&mut entries, self.sort, |e| (e.title(), e.bytes(state)));
        entries
    }

    fn project_catalog_entries(
        &self,
        state: &GuiCommandState,
        kinds: &[GuiTemplateKind],
    ) -> Vec<TemplateChoice> {
        state
            .project_templates
            .iter()
            .filter(|e| e.folder == self.folder && kinds.contains(&e.kind))
            .cloned()
            .map(TemplateChoice::Project)
            .collect()
    }
}

fn built_in_catalog(
    state: &GuiCommandState,
    kinds: &[GuiTemplateKind],
    sort: super::TemplateSort,
    units: GuiTemplateUnits,
) -> Vec<TemplateChoice> {
    ordered_kinds(kinds, sort, state, units)
        .into_iter()
        .map(|kind| GuiDocumentTemplate { kind, units }.into())
        .collect()
}
