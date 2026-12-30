// SPDX-License-Identifier: GPL-2.0-only
//! The templates and the active project that the New window and Home show (#4439).

use super::{DesktopRuntime, shell_actions::documents::new_document_names};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::{
    GuiCommandState, GuiDocumentTemplate, GuiProject, GuiProjectGroup, GuiProjectSettings,
    GuiProjectTemplate, GuiTemplateFolder, GuiTemplateKind, GuiTemplateMaterial,
    GuiTemplateMaterialEntry, GuiTemplateSheet, GuiTemplateUnits,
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
    /// The number of old versions that a save keeps.
    old_versions: u64,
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
        let sizes = self.built_in_sizes();
        let (sizes, size_issue) = sizes.map_or_else(|e| (Vec::new(), Some(e)), |s| (s, None));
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
            old_versions: self.old_versions_to_keep(),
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

    /// The options come as one JSON value, thus only a read of the catalog reads them.
    fn old_versions_to_keep(&self) -> u64 {
        let options = self.workspace.saved_options().ok();
        let kept = options.and_then(|all| all["save"]["oldVersionsToKeep"].as_u64());
        kept.unwrap_or_default()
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
        let options = self.project_options();
        for project in &mut commands.projects {
            project.groups.push(options.clone());
        }
        commands.project_templates = catalog.templates.clone();
        commands.project_template_revision = catalog.revision;
        commands.project_template_issue.clone_from(&catalog.issue);
        commands.template_sizes.clone_from(&catalog.sizes);
        commands.template_size_issue.clone_from(&catalog.size_issue);
        commands.template_materials = built_in_materials(catalog.material.as_ref());
    }

    /// The options for a save. They are options of the application, thus each project has them.
    fn project_options(&self) -> GuiProjectGroup {
        let kept = self.frame.templates.old_versions;
        GuiProjectGroup {
            label: "Options".into(),
            rows: vec![
                format!("Old Versions To Keep On Save = {kept}"),
                // A reference is a path, thus two folders can have files with the same name.
                "Use Unique File Names = No".into(),
            ],
        }
    }

    /// Load a project file and make it the active project of this and of the next session.
    pub(super) fn open_project(&mut self, file: &Path) -> Result<(), String> {
        let loaded = self.workspace.load_project_file(file);
        loaded.map_err(|cause| format!("{}: {cause}", file.display()))?;
        let Some(opened) = shown_project(self.workspace.project()) else {
            return Err(format!("{}: expected a project file", file.display()));
        };
        let known = &mut self.frame.known_projects;
        known.iter_mut().for_each(|project| project.active = false);
        self.status_message = format!("Active project: {}", opened.name);
        match known.iter_mut().find(|it| it.location == opened.location) {
            Some(listed) => *listed = opened,
            None => known.push(opened),
        }
        self.read_template_catalog();
        self.save_active_project(file)
    }

    fn save_active_project(&self, file: &Path) -> Result<(), String> {
        let Some(options) = self.frame.prompt_prefs_path.as_deref() else {
            return Ok(());
        };
        let file = self.workspace.project().file().unwrap_or(file);
        super::prompt_preferences::save_section(options, "active_project_file", &file)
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
        groups: project_groups(project),
    })
}

/// The folders of the project, and the libraries that its design data have.
fn project_groups(project: &DesignProject) -> Vec<GuiProjectGroup> {
    let library = |name: &str| {
        let row = project.design_data().map(|_| name.to_owned());
        row.into_iter().collect()
    };
    let group = |label: &str, rows| GuiProjectGroup {
        label: label.into(),
        rows,
    };
    vec![
        group("Folder Options", project_folders(project)),
        group(
            "Appearance Libraries",
            library("Project Appearance Library"),
        ),
        group("Material Libraries", library("Project Material Library")),
    ]
}

fn project_folders(project: &DesignProject) -> Vec<String> {
    let folder = |name: &str, path: Option<&Path>| match path {
        Some(path) => format!("{name} = {}", path.display()),
        None => format!("{name} = Default"),
    };
    let templates = project.template_paths().first().map(|it| it.as_path());
    vec![
        folder("Templates", templates),
        folder("Design Data", project.design_data()),
        folder("Presets", None),
    ]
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
