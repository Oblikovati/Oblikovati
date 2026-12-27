// SPDX-License-Identifier: GPL-2.0-only
//! Create In-Place Component: the window, and the selection of the plane for the component (#4433).
//! The file and the placement are in [`super::component_placement`].

use super::{
    DesktopRuntime, assembly_panels_helpers::identity_matrix, part_panels::point_hits_any_widget,
};
use oblikovati_api::{types::BOMStructure, wire::*};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_gui::{
    GuiCommandState, GuiComponentCreation, GuiComponentCreationAction, GuiComponentSource,
    GuiComponentTemplate, GuiNewComponent,
};
use oblikovati_workspace::DocumentFiles;
use std::path::{Path, PathBuf};

const PLANE_PROMPT: &str = "Select sketch plane for base feature";

/// A component with a document, before the user selects its plane.
#[derive(Clone, Debug)]
pub(super) struct FileComponent {
    pub(super) name: String,
    pub(super) structure: BOMStructure,
    pub(super) template: GuiComponentTemplate,
    /// None when the user gave no folder: the component is saved later.
    pub(super) file: Option<PathBuf>,
    pub(super) constrain_to_plane: bool,
}

/// The window, then the component that waits for a plane.
pub(super) struct ComponentCreation {
    /// The assembly that gets the component; a different document in front does not get it.
    assembly: Option<DocumentId>,
    window: Option<GuiComponentCreation>,
    waiting: Option<FileComponent>,
    requests: u64,
    /// The plane option stays as it was for the last component of this session.
    constrain_to_plane: bool,
}

impl Default for ComponentCreation {
    fn default() -> Self {
        Self {
            assembly: None,
            window: None,
            waiting: None,
            requests: 0,
            constrain_to_plane: true,
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_component_creation_command(&mut self, command: &str) -> Result<bool, String> {
        if command != "Assembly.CreateInPlace" {
            return Ok(false);
        }
        if !self.is_active_kind(DocumentKind::Assembly) {
            return Err("Create In-Place Component: expected an open assembly in front".into());
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.read_template_catalog();
        self.open_component_window()?;
        Ok(true)
    }

    fn open_component_window(&mut self) -> Result<(), String> {
        let taken_names = self.taken_component_names()?;
        let location = self.folder_beside_front();
        let assembly = self.workspace.active_document_id();
        let creation = &mut self.frame.component_creation;
        creation.assembly = assembly;
        creation.waiting = None;
        creation.requests += 1;
        creation.window = Some(GuiComponentCreation {
            request: creation.requests,
            taken_names,
            location,
            constrain_to_plane: creation.constrain_to_plane,
            refusal: None,
        });
        self.status_message = "Create In-Place Component".into();
        Ok(())
    }

    fn taken_component_names(&mut self) -> Result<Vec<String>, String> {
        let placed: OccurrencesResult =
            self.assembly_reply(METHOD_ASSEMBLY_OCCURRENCES, &serde_json::json!({}))?;
        let placed = placed.occurrences.unwrap_or_default();
        let open = self.workspace.documents().values();
        let open = open.map(|document| document.display_name().to_owned());
        Ok(placed.into_iter().map(|row| row.name).chain(open).collect())
    }

    /// The folder of the document in front, or the workspace folder of the project.
    pub(super) fn folder_beside_front(&self) -> String {
        let document = self.workspace.active_document();
        let beside = document.and_then(|it| it.path()).and_then(Path::parent);
        let folder = beside.or_else(|| self.workspace.project().root());
        folder.map_or_else(String::new, |it| it.to_string_lossy().into_owned())
    }

    /// The window is visible while its assembly is in front.
    pub(super) fn apply_component_creation(&self, commands: &mut GuiCommandState) {
        if self.creates_in_front() {
            let window = &self.frame.component_creation.window;
            commands.component_creation.clone_from(window);
        }
    }

    pub(super) fn component_creation_action(&mut self, action: &GuiComponentCreationAction) {
        let done = match action {
            GuiComponentCreationAction::Cancel => {
                self.status_message = "Ready".into();
                Ok(())
            }
            GuiComponentCreationAction::Create(component) => self.accept_component(component),
        };
        let creation = &mut self.frame.component_creation;
        match (done, &mut creation.window) {
            (Err(cause), Some(window)) => window.refusal = Some(cause),
            (Err(cause), None) => self.status_message = cause,
            (Ok(()), window) => *window = None,
        }
    }

    fn accept_component(&mut self, component: &GuiNewComponent) -> Result<(), String> {
        let name = component.name.trim();
        if name.is_empty() {
            return Err("New Component Name: expected a name, got \"\"".into());
        }
        match &component.source {
            GuiComponentSource::Virtual => {
                self.create_virtual_component(name, &component.structure)
            }
            GuiComponentSource::File { .. } => self.prepare_file_component(name, component),
        }
    }

    fn prepare_file_component(
        &mut self,
        name: &str,
        component: &GuiNewComponent,
    ) -> Result<(), String> {
        let Some((template, location, constrain_to_plane)) = file_source(&component.source) else {
            return Ok(());
        };
        let file = self.new_component_file(name, template, location)?;
        self.require_no_document(name)?;
        self.ask_for_plane(FileComponent {
            name: name.to_owned(),
            structure: component.structure.clone(),
            template: template.clone(),
            file,
            constrain_to_plane,
        });
        Ok(())
    }

    fn ask_for_plane(&mut self, component: FileComponent) {
        let creation = &mut self.frame.component_creation;
        // A subassembly has no plane option, thus it does not change the option.
        if !component.template.is_assembly() {
            creation.constrain_to_plane = component.constrain_to_plane;
        }
        creation.waiting = Some(component);
        self.clear_model_items();
        self.status_message = PLANE_PROMPT.into();
    }

    fn create_virtual_component(
        &mut self,
        name: &str,
        structure: &BOMStructure,
    ) -> Result<(), String> {
        let args = AddVirtualArgs {
            name: format!("{name}:1"),
            part_number: name.to_owned(),
            structure: structure.0.to_string(),
            transform: identity_matrix(),
        };
        self.run_wire_change(METHOD_ASSEMBLY_ADD_VIRTUAL, &args)?;
        self.status_message = format!("Ready. Created virtual component {name}");
        Ok(())
    }

    /// True while the next click on a plane or a face gives the place of the component.
    pub(super) fn waits_for_base_plane(&self) -> bool {
        self.frame.component_creation.waiting.is_some() && self.creates_in_front()
    }

    fn creates_in_front(&self) -> bool {
        let assembly = self.frame.component_creation.assembly;
        assembly.is_some() && assembly == self.workspace.active_document_id()
    }

    /// Escape before the plane: nothing is created.
    pub(super) fn cancel_base_plane(&mut self) -> bool {
        let waited = self.waits_for_base_plane();
        if waited {
            self.frame.component_creation.waiting = None;
            self.status_message = "Ready".into();
        }
        waited
    }

    /// A click in the view while the component waits for its plane.
    pub(super) fn try_pick_base_plane(&mut self, position: [i32; 2]) -> bool {
        let over_ui = self.frame.popup_open
            || point_hits_any_widget(&self.frame.accessible_widgets, position);
        if over_ui || !self.waits_for_base_plane() {
            return false;
        }
        let placed = match self.item_at(SelectorKind::Face, position) {
            Ok(Some(item)) => self.place_waiting_component(&item),
            Ok(None) => Err(format!("No face at this point. {PLANE_PROMPT}")),
            Err(cause) => Err(cause),
        };
        if let Err(cause) = placed {
            self.status_message = cause;
        }
        true
    }

    /// An item that is not a plane keeps the component in the wait for one.
    pub(super) fn place_waiting_component(&mut self, item: &str) -> Result<(), String> {
        let plane = self.workspace.item_plane(item);
        let plane = plane.map_err(|cause| format!("{cause}. {PLANE_PROMPT}"))?;
        let waiting = self.frame.component_creation.waiting.take();
        let component = waiting.ok_or("base plane: expected a component that waits for it")?;
        self.create_component_on(&component, item, plane)
    }
}

fn file_source(source: &GuiComponentSource) -> Option<(&GuiComponentTemplate, &str, bool)> {
    match source {
        GuiComponentSource::File {
            template,
            location,
            constrain_to_plane,
        } => Some((template, location, *constrain_to_plane)),
        GuiComponentSource::Virtual => None,
    }
}
