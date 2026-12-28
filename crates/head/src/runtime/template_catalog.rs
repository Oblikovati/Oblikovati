// SPDX-License-Identifier: GPL-2.0-only
//! The templates and the active project that the New window and Home show (#4439).

use super::{DesktopRuntime, shell_actions::documents::new_document_names};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::{
    GuiCommandState, GuiDocumentTemplate, GuiProject, GuiProjectSettings, GuiProjectTemplate,
    GuiTemplateFolder, GuiTemplateKind, GuiTemplateMaterial, GuiTemplateMaterialEntry,
    GuiTemplateSheet, GuiTemplateUnits,
};
use oblikovati_workspace::{
    DesignProject, DocumentFiles, TemplateFile, TemplateFolder, TemplateMaterial,
};
use std::{path::Path, sync::Arc};

const BUILT_IN: [GuiTemplateKind; 5] = [
    GuiTemplateKind::Part,
    GuiTemplateKind::SheetMetal,
    GuiTemplateKind::Assembly,
    GuiTemplateKind::Drawing,
    GuiTemplateKind::Presentation,
];

/// The catalog stays until the project changes or the New window opens, because a read of all files
/// is too slow for each frame.
#[derive(Default)]
pub(super) struct TemplateCatalog {
    project: Option<DesignProject>,
    templates: Arc<[GuiProjectTemplate]>,
    issue: Option<String>,
    revision: u64,
    sizes: Vec<(GuiTemplateKind, u64)>,
    size_issue: Option<String>,
    material: Option<GuiTemplateMaterial>,
    pub(super) last_saved_template: Option<std::path::PathBuf>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn refresh_template_catalog(&mut self) {
        let project = self.workspace.project();
        if self.frame.templates.project.as_ref() != Some(project) {
            self.read_template_catalog();
        }
    }

    pub(super) fn read_template_catalog(&mut self) {
        let project = self.workspace.project().clone();
        let (files, issues) = self.workspace.project_templates();
        let (sizes, size_issue) = self
            .built_in_sizes()
            .map_or_else(|e| (Vec::new(), Some(e)), |s| (s, None));
        let templates: Arc<[_]> = files.into_iter().map(shown_template).collect();
        let known = &self.frame.templates;
        let changed = known.project.as_ref() != Some(&project) || known.templates != templates;
        self.frame.templates = TemplateCatalog {
            project: Some(project),
            templates,
            issue: (!issues.is_empty()).then(|| issues.join("\n")),
            revision: known.revision + u64::from(changed),
            sizes,
            size_issue,
            material: Some(shown_material(self.workspace.new_part_material())),
            last_saved_template: known.last_saved_template.clone(),
        };
    }

    pub(super) fn persist_selected_template(&mut self) {
        let Some(options) = self.frame.prompt_prefs_path.as_deref() else {
            return;
        };
        let Some(selected) = self.shell.project_template_path().map(Path::to_path_buf) else {
            return;
        };
        if self.frame.templates.last_saved_template.as_deref() == Some(selected.as_path()) {
            return;
        }
        if super::prompt_preferences::save_section(options, "last_project_template", &selected)
            .is_ok()
        {
            self.frame.templates.last_saved_template = Some(selected);
        }
    }

    fn built_in_sizes(&mut self) -> Result<Vec<(GuiTemplateKind, u64)>, String> {
        let mut size = |kind| {
            let bytes = self.workspace.new_document_size(document_kind(kind));
            Ok((kind, bytes.map_err(|cause| cause.to_string())?))
        };
        BUILT_IN.into_iter().map(&mut size).collect()
    }

    pub(super) fn apply_template_catalog(&self, commands: &mut GuiCommandState) {
        let catalog = &self.frame.templates;
        commands.projects = if !self.frame.known_projects.is_empty() {
            self.frame.known_projects.clone()
        } else {
            shown_project(self.workspace.project())
                .into_iter()
                .collect()
        };
        commands.project_templates = catalog.templates.clone();
        commands.project_template_revision = catalog.revision;
        commands.project_template_issue.clone_from(&catalog.issue);
        commands.template_sizes.clone_from(&catalog.sizes);
        commands.template_size_issue.clone_from(&catalog.size_issue);
        commands.template_materials = built_in_materials(catalog.material.as_ref());
    }

    pub(super) fn create_from_project_template(
        &mut self,
        template: &GuiProjectTemplate,
    ) -> Result<(), String> {
        let name = self.unused_name(new_document_names(template.kind).1);
        self.workspace
            .create_from_template(&template.path, &name, &self.version, &mut self.guids)
            .map_err(|cause| format!("template {:?}: {cause}", template.title))?;
        self.sync_display_from_workspace()?;
        self.status_message = format!("Created {name} from {}", template.title);
        Ok(())
    }
}

fn built_in_materials(material: Option<&GuiTemplateMaterial>) -> Vec<GuiTemplateMaterialEntry> {
    let kinds = [GuiTemplateKind::Part, GuiTemplateKind::SheetMetal];
    let units = [GuiTemplateUnits::Metric, GuiTemplateUnits::Inch];
    let templates = kinds
        .into_iter()
        .flat_map(|kind| units.map(|units| GuiDocumentTemplate { kind, units }));
    let entry = |template| {
        Some(GuiTemplateMaterialEntry {
            template,
            material: material?.clone(),
        })
    };
    templates.filter_map(entry).collect()
}

fn path_text(path: Option<&Path>) -> String {
    path.map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A session without a project file has no project card.
pub(super) fn shown_project(project: &DesignProject) -> Option<GuiProject> {
    let location = project.file().or(project.root())?;
    let libraries = project.library_paths();
    Some(GuiProject {
        name: project.name().to_owned(),
        location: path_text(Some(location)),
        active: true,
        library_roots: libraries.to_vec(),
        settings: GuiProjectSettings {
            workspace: path_text(project.root()),
            libraries: libraries.iter().map(|p| path_text(Some(p))).collect(),
            templates: path_text(project.template_paths().first().map(|p| p.as_path())),
            design_data: path_text(project.design_data()),
        },
        groups: Vec::new(),
    })
}

fn template_kind(kind: DocumentKind, sheet_metal: bool) -> GuiTemplateKind {
    match kind {
        DocumentKind::Part if sheet_metal => GuiTemplateKind::SheetMetal,
        DocumentKind::Part => GuiTemplateKind::Part,
        DocumentKind::Assembly => GuiTemplateKind::Assembly,
        DocumentKind::Drawing => GuiTemplateKind::Drawing,
        DocumentKind::Presentation => GuiTemplateKind::Presentation,
    }
}

fn template_folder(folder: TemplateFolder) -> GuiTemplateFolder {
    match folder {
        TemplateFolder::Root => GuiTemplateFolder::Root,
        TemplateFolder::Metric => GuiTemplateFolder::Units(GuiTemplateUnits::Metric),
        TemplateFolder::English => GuiTemplateFolder::Units(GuiTemplateUnits::Inch),
    }
}

fn shown_template(file: TemplateFile) -> GuiProjectTemplate {
    GuiProjectTemplate {
        kind: template_kind(file.kind, file.sheet_metal),
        folder: template_folder(file.folder),
        sheet_preview: shown_sheet(&file).map(Arc::new),
        path: file.path,
        title: file.title,
        length_unit: file.length_unit,
        size: file.size,
        material: file.material.map(shown_material),
    }
}

fn shown_sheet(file: &TemplateFile) -> Option<GuiTemplateSheet> {
    let drawing = file.drawing.as_ref()?;
    let sheet = drawing.sheets.get(drawing.active_sheet)?;
    let title_block = (!sheet.title_block.is_empty()).then_some(sheet.title_block_at);
    let views = sheet.views.iter();
    let views: Vec<_> = views
        .map(|view| [view.center_x_mm, view.center_y_mm])
        .collect();
    let size = sheet.dimensions_mm().ok()?;
    let tables = sheet.general_table_origins();
    let tables: Vec<_> = tables.collect();
    Some(GuiTemplateSheet::new(
        size,
        sheet.border,
        title_block,
        &views,
        &tables,
    ))
}

fn shown_material(material: TemplateMaterial) -> GuiTemplateMaterial {
    match material {
        TemplateMaterial::Unassigned => GuiTemplateMaterial::Unassigned,
        TemplateMaterial::Assigned { id, name } => GuiTemplateMaterial::Assigned { id, name },
        TemplateMaterial::Unresolved { id } => GuiTemplateMaterial::Unresolved { id },
    }
}

fn document_kind(kind: GuiTemplateKind) -> DocumentKind {
    match kind {
        GuiTemplateKind::Part | GuiTemplateKind::SheetMetal => DocumentKind::Part,
        GuiTemplateKind::Assembly => DocumentKind::Assembly,
        GuiTemplateKind::Drawing => DocumentKind::Drawing,
        GuiTemplateKind::Presentation => DocumentKind::Presentation,
    }
}
