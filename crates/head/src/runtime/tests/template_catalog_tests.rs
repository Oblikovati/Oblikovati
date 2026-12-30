// SPDX-License-Identifier: GPL-2.0-only
//! The New window gets the templates of the project, and Create uses the file (#4439).

use super::*;
use oblikovati_gui::{GuiShellAction, GuiTemplateFolder, GuiTemplateKind, GuiTemplateMaterial};
use oblikovati_workspace::NativeDocumentFiles;

/// A project with the template `templates/Plate.opd`, which has the parameter `width`.
fn project_with_a_template() -> (tempfile::TempDir, DesktopRuntime<NativeDocumentFiles>) {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("templates")).unwrap();
    let project = folder.path().join("shop.opj");
    let text = "schemaVersion: 1\nname: Shop\ntemplates: templates\n";
    std::fs::write(&project, text).unwrap();
    let mut rt = DesktopRuntime::new(NativeDocumentFiles, "0.171.0").unwrap();
    call_wire(
        &mut rt,
        "documents.create",
        json!({"type": "part", "name": "Plate"}),
    );
    let width = json!({"name": "width", "expression": "12 mm"});
    call_wire(&mut rt, "parameters.add", width);
    let file = folder.path().join("templates/Plate.opd");
    let id = rt.active_document_number();
    let save = json!({"document": id, "newFullDocumentName": file});
    call_wire(&mut rt, "documents.saveAs", save);
    call_wire(&mut rt, "documents.close", json!({"id": id, "force": true}));
    let empty = folder.path().join("empty.opj");
    std::fs::write(&empty, "schemaVersion: 1\nname: Empty\n").unwrap();
    rt.open_initial_paths(&[project, empty]).unwrap();
    (folder, rt)
}

#[test]
fn the_new_window_gets_the_templates_of_the_first_project() {
    let _guard = lock_gui_runtime();
    let (folder, mut rt) = project_with_a_template();
    rt.refresh_template_catalog();
    let commands = rt.build_frame_commands();
    let [project, other] = &commands.projects[..] else {
        panic!("expected two projects, got {:?}", commands.projects);
    };
    assert_eq!((project.name.as_str(), project.active), ("Shop", true));
    assert!(project.location.ends_with("shop.opj"), "{project:?}");
    assert_eq!((other.name.as_str(), other.active), ("Empty", false));
    assert!(other.location.ends_with("empty.opj"), "{other:?}");
    let [template] = &commands.project_templates[..] else {
        panic!(
            "expected one template, got {:?}",
            commands.project_templates
        );
    };
    assert_eq!(
        (template.title.as_str(), template.kind),
        ("Plate", GuiTemplateKind::Part)
    );
    assert_eq!(template.folder, GuiTemplateFolder::Root);
    assert_eq!(template.material, Some(GuiTemplateMaterial::Unassigned));
    assert_eq!(commands.project_template_issue, None);
    let first = commands.project_template_revision;
    rt.refresh_template_catalog();
    assert_eq!(rt.build_frame_commands().project_template_revision, first);
    drop(folder);
}

#[test]
fn the_new_window_shows_a_template_that_is_saved_during_the_session() {
    let _guard = lock_gui_runtime();
    let (folder, mut rt) = project_with_a_template();
    rt.refresh_template_catalog();
    let first = rt.build_frame_commands().project_template_revision;
    rt.handle_shell_action(&GuiShellAction::ReadProjectTemplates);
    // The same files keep the choice of the user in the window.
    assert_eq!(rt.build_frame_commands().project_template_revision, first);
    let templates = folder.path().join("templates");
    std::fs::copy(templates.join("Plate.opd"), templates.join("Rib.opd")).unwrap();
    rt.handle_shell_action(&GuiShellAction::ReadProjectTemplates);
    let commands = rt.build_frame_commands();
    let shown = commands.project_templates.iter().map(|entry| &entry.title);
    assert_eq!(shown.collect::<Vec<_>>(), ["Plate", "Rib"]);
    assert_ne!(commands.project_template_revision, first);
}

#[test]
fn create_makes_a_document_from_the_template_file() {
    let _guard = lock_gui_runtime();
    let (_folder, mut rt) = project_with_a_template();
    rt.refresh_template_catalog();
    let template = rt.build_frame_commands().project_templates[0].clone();
    rt.handle_shell_action(&GuiShellAction::CreateProjectTemplate(template.clone()));
    assert_eq!(rt.status_message(), "Created Part1 from Plate");
    let parameters = call_wire(&mut rt, "parameters.list", json!({}));
    assert!(parameters.to_string().contains("width"), "{parameters}");
    std::fs::remove_file(&template.path).unwrap();
    rt.handle_shell_action(&GuiShellAction::CreateProjectTemplate(template));
    assert!(
        rt.status_message().contains("Plate"),
        "{}",
        rt.status_message()
    );
    assert_eq!(rt.workspace().documents().len(), 1);
}

#[test]
fn the_built_in_templates_have_a_size_and_a_material_without_a_project() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    rt.refresh_template_catalog();
    let commands = rt.build_frame_commands();
    assert!(commands.projects.is_empty() && commands.project_templates.is_empty());
    assert_eq!(commands.template_sizes.len(), 5);
    assert!(commands.template_sizes.iter().all(|(_, size)| *size > 0));
    assert_eq!(commands.template_size_issue, None);
    assert_eq!(commands.template_materials.len(), 4);
}

#[test]
fn apply_makes_the_other_project_active_and_browse_adds_one() {
    let _guard = lock_gui_runtime();
    let (folder, mut rt) = project_with_a_template();
    let empty = folder.path().join("empty.opj");
    rt.handle_shell_action(&GuiShellAction::OpenProject(empty));
    let active = |rt: &DesktopRuntime<NativeDocumentFiles>| {
        let projects = rt.build_frame_commands().projects.into_iter();
        let marks = projects.map(|project| (project.name, project.active));
        marks.collect::<Vec<_>>()
    };
    assert_eq!(
        active(&rt),
        [("Shop".into(), false), ("Empty".into(), true)]
    );
    assert!(rt.build_frame_commands().project_templates.is_empty());
    let third = folder.path().join("third.opj");
    std::fs::write(&third, "schemaVersion: 1\nname: Third\n").unwrap();
    rt.handle_shell_action(&GuiShellAction::OpenProject(third));
    assert_eq!(active(&rt)[2], ("Third".into(), true));
    let missing = folder.path().join("missing.opj");
    let refused = rt.run_action(&GuiShellAction::OpenProject(missing));
    assert!(refused.unwrap_err().contains("missing.opj"));
    assert_eq!(rt.workspace.project().name(), "Third");
}

#[test]
fn the_tree_of_a_project_shows_its_folders_and_the_save_options() {
    let _guard = lock_gui_runtime();
    let (_folder, mut rt) = project_with_a_template();
    let mut saved = rt.workspace.saved_options().unwrap();
    saved["save"]["oldVersionsToKeep"] = json!(4);
    rt.workspace.restore_options(saved).unwrap();
    rt.read_template_catalog();
    let project = rt.build_frame_commands().projects.remove(0);
    let rows = |label: &str| {
        let group = project.groups.iter().find(|group| group.label == label);
        group
            .unwrap_or_else(|| panic!("no group {label:?}"))
            .rows
            .clone()
    };
    assert!(project.settings.templates.ends_with("templates"));
    assert_eq!(project.settings.design_data, "");
    assert_eq!(rows("Folder Options"), ["Presets = Default"]);
    assert_eq!(rows("Options")[0], "Old Versions To Keep On Save = 4");
    assert!(
        rows("Appearance Libraries").is_empty(),
        "the project has no design data"
    );
}
