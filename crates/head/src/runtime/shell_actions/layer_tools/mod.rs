// SPDX-License-Identifier: GPL-2.0-only
//! The commands for the layers of a part and for their folders (#4405). A command works on the rows
//! that the user selected below Collections / Layers in the Model Browser.

mod categories;
mod colors;
mod contents;
pub(in crate::runtime) mod folders;
mod names;

use super::{WireRequest, scene_delete};
use crate::runtime::{
    DesktopRuntime,
    body_flags::BodyAttribute,
    object_looks::{options_panel, text_of},
};
use folders::{LayerFolders, LayerRow};
use oblikovati_api::types::VariantValue;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, DocumentId, Severity};
use oblikovati_gui::{DELETE_LAYERS_TITLE, GuiBrowserChoice, GuiLayerChoice, notice_command};
use oblikovati_workspace::DocumentFiles;

const NEW_FOLDER: &str = "Layers.NewFolder";
const RANGE: &str = "Layers.Range";
/// The labels of the fields, which are also their names.
const NAME: &str = "Name";
const FROM: &str = "From";
const TO: &str = "To";
/// The attribute of the document that has the folders.
const FOLDERS: BodyAttribute = ["oblikovati.layers", "folders"];
const NO_LAYER: &str = "Select a layer or a folder in the Model Browser";

/// A row that a command changes.
#[derive(Clone, Debug, Eq, PartialEq)]
enum LayerTarget {
    Layer(String),
    Folder(String),
}

/// What the Model Browser shows of the layers. It is not a part of the document.
#[derive(Debug, Default)]
pub(in crate::runtime) struct LayerBar {
    /// The selected rows in the sequence of the clicks, and the document that has them.
    chosen: (Option<DocumentId>, Vec<String>),
    pub(in crate::runtime) hides_unused: bool,
    pub(in crate::runtime) is_hidden: bool,
}

fn text_field(label: &str, value: String) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: label.into(),
        label: label.into(),
        value,
        required: true,
    }
}

fn layer_number(panel: &PropertyPanelSpec, field: &str) -> Result<u64, String> {
    let text = text_of(panel, field)?;
    let number = text.parse();
    number.map_err(|_| format!("{field} {text:?}: expected the number of a layer"))
}

type LayerWork<T> = fn(&mut T) -> Result<(), String>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The commands of this module; each one needs an open part.
    fn layer_work(command: &str) -> Option<LayerWork<Self>> {
        Some(match command {
            NEW_FOLDER => Self::open_new_folder,
            colors::COMMAND => Self::open_layer_colors,
            RANGE => Self::open_layer_range,
            categories::COMMAND => Self::open_categories,
            "Layers.Select" => Self::select_layers_of_picks,
            "Layers.PickObjects" => Self::pick_layer_objects,
            "Layers.Duplicate" => Self::duplicate_layers,
            "Layers.MergeDuplicates" => Self::merge_duplicate_layers,
            "Layers.DeleteUnused" => Self::delete_unused_layers,
            "Layers.DeleteWithContents" => Self::ask_delete_layers,
            "Layers.ToggleUnused" => Self::toggle_unused_layers,
            "Layers.LayerBar" => Self::toggle_layer_bar,
            _ if Some(command) == notice_command(DELETE_LAYERS_TITLE) => Self::delete_chosen_layers,
            _ => return None,
        })
    }

    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_layer_command(&mut self, command: &str) -> Result<bool, String> {
        let Some(work) = Self::layer_work(command) else {
            return Ok(false);
        };
        if !self.is_active_part() {
            return Err(format!("{command}: expected an open part"));
        }
        work(self)?;
        self.refresh_layer_rows();
        Ok(true)
    }

    fn open_layer_panel(&mut self, panel: PropertyPanelSpec) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.shell.open_property_panel(panel);
    }

    pub(in crate::runtime) fn layer_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let panels = [NEW_FOLDER, RANGE, colors::COMMAND, categories::COMMAND];
        spec.is_some_and(|spec| panels.contains(&&*spec.command_id))
    }

    /// `false` when another panel is open. A refused value keeps the panel open.
    pub(in crate::runtime) fn commit_layer_panel(&mut self) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.layer_panel_is_open()) else {
            return false;
        };
        if let Err(cause) = self.accept_layer_panel(&panel) {
            let diagnostic = Diagnostic::new(Severity::Error, &panel.command_id, &cause);
            self.shell.property_panel_mut().push_diagnostic(diagnostic);
            self.status_message = cause;
            return true;
        }
        self.shell.close_property_panel();
        self.refresh_layer_rows();
        true
    }

    fn accept_layer_panel(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        match panel.command_id.as_str() {
            NEW_FOLDER => self.create_layer_folder(panel),
            RANGE => self.select_layer_range(panel),
            categories::COMMAND => self.change_category(panel, None),
            _ => self.commit_layer_colors(panel),
        }
    }

    pub(in crate::runtime) fn layer_folders(&mut self) -> Result<LayerFolders, String> {
        // The document itself is the target without a name.
        match self.body_attributes(FOLDERS)?.remove("") {
            Some(VariantValue::String(text)) => LayerFolders::parse(&text),
            _ => Ok(LayerFolders::default()),
        }
    }

    /// Without a change the document stays as it is.
    fn write_layer_folders(
        &mut self,
        old: &LayerFolders,
        new: &LayerFolders,
    ) -> Result<(), String> {
        if old == new {
            return Ok(());
        }
        let text = new.text()?.map(VariantValue::String);
        self.write_body_attribute(FOLDERS, "", text)
    }

    fn change_layer_folders(
        &mut self,
        step: &str,
        change: impl FnOnce(&mut LayerFolders),
    ) -> Result<(), String> {
        let old = self.layer_folders()?;
        let mut new = old.clone();
        change(&mut new);
        self.in_one_step(step, |rt| rt.write_layer_folders(&old, &new))
    }

    /// The identities of the selected rows that the active document has.
    pub(in crate::runtime) fn chosen_layer_rows(&mut self) -> Result<Vec<String>, String> {
        let (document, chosen) = self.frame.layer_bar.chosen.clone();
        if chosen.is_empty() || document != self.workspace.active_document_id() {
            return Ok(Vec::new());
        }
        let (folders, layers) = (self.layer_folders()?, self.listed_layers()?);
        let is_live =
            |id: &String| folders.get(id).is_some() || layers.iter().any(|it| it.id == *id);
        Ok(chosen.into_iter().filter(is_live).collect())
    }

    fn select_layer_rows(&mut self, rows: Vec<String>) {
        self.frame.layer_bar.chosen = (self.workspace.active_document_id(), rows);
    }

    pub(in crate::runtime) fn clear_layer_rows(&mut self) {
        self.select_layer_rows(Vec::new());
        self.refresh_layer_rows();
    }

    fn open_new_folder(&mut self) -> Result<(), String> {
        let folders = self.layer_folders()?;
        let mut names = (1..).map(|number: u64| format!("Folder{number}"));
        let name = names
            .find(|name| !folders.has_name(name))
            .unwrap_or_default();
        self.open_layer_panel(options_panel(
            [NEW_FOLDER, "New Layer Folder"],
            vec![text_field(NAME, name)],
        ));
        Ok(())
    }

    /// The selected rows go into the new folder, in the sequence of their selection.
    fn create_layer_folder(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let name = text_of(panel, NAME)?;
        if name.is_empty() || self.layer_folders()?.has_name(name) {
            return Err(format!("Layer folder name {name:?}: expected a new name"));
        }
        let chosen = self.chosen_layer_rows()?;
        let mut created = String::new();
        self.change_layer_folders("New Layer Folder", |folders| {
            created = folders.create(name, &chosen);
        })?;
        self.select_layer_rows(vec![created]);
        self.status_message = format!("{name}: {} layers", chosen.len());
        Ok(())
    }

    fn open_layer_range(&mut self) -> Result<(), String> {
        let fields = [FROM, TO].map(|label| text_field(label, String::new()));
        self.open_layer_panel(options_panel([RANGE, "Layer Range"], fields.into()));
        Ok(())
    }

    fn select_layer_range(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let ends = [layer_number(panel, FROM)?, layer_number(panel, TO)?];
        let found = names::in_range(&self.listed_layers()?, ends);
        self.report_selected_layers(found);
        Ok(())
    }

    fn report_selected_layers(&mut self, rows: Vec<String>) {
        self.status_message = format!("{} layers selected", rows.len());
        self.select_layer_rows(rows);
    }

    fn select_layers_of_picks(&mut self) -> Result<(), String> {
        let bodies = self.picked_bodies()?;
        let mut layers = self.listed_layers()?;
        layers.retain(|layer| {
            bodies
                .iter()
                .any(|body| scene_delete::has_body(layer, body))
        });
        self.report_selected_layers(layers.into_iter().map(|layer| layer.id).collect());
        Ok(())
    }

    fn toggle_unused_layers(&mut self) -> Result<(), String> {
        let hides = !self.frame.layer_bar.hides_unused;
        self.frame.layer_bar.hides_unused = hides;
        let state = if hides { "hidden" } else { "visible" };
        self.status_message = format!("Unused layers are {state}");
        Ok(())
    }

    fn toggle_layer_bar(&mut self) -> Result<(), String> {
        let hides = !self.frame.layer_bar.is_hidden;
        self.frame.layer_bar.is_hidden = hides;
        let state = if hides { "hidden" } else { "visible" };
        self.status_message = format!("Collections / Layers is {state}");
        Ok(())
    }

    /// A choice on a row of the layers; `None` for each other choice.
    pub(super) fn layer_choice(&mut self, choice: &GuiBrowserChoice) -> Option<Result<(), String>> {
        let done = match choice {
            GuiBrowserChoice::Layers(choice) => self.run_layer_choice(choice),
            GuiBrowserChoice::DeleteLayer(id) => self.in_one_step("Delete Layer", |rt| {
                rt.delete_layers(std::slice::from_ref(id), false)
            }),
            _ => return None,
        };
        self.refresh_layer_rows();
        Some(done)
    }

    fn run_layer_choice(&mut self, choice: &GuiLayerChoice) -> Result<(), String> {
        let chosen = self.chosen_layer_rows()?;
        match choice {
            GuiLayerChoice::Select { id, toggle } => {
                self.select_layer_rows(chosen_after(chosen, id, *toggle));
                Ok(())
            }
            GuiLayerChoice::TakeSelected(folder) => {
                self.change_layer_folders("Move Layers", |it| it.put_in(folder, &chosen))
            }
            GuiLayerChoice::TakeOut(id) => {
                self.change_layer_folders("Move Layers", |it| it.take_out(id))
            }
            GuiLayerChoice::DeleteFolder(id) => {
                self.change_layer_folders("Delete Layer Folder", |it| it.dissolve(id))
            }
        }
    }
}

fn chosen_after(mut chosen: Vec<String>, id: &str, toggle: bool) -> Vec<String> {
    if !toggle {
        return vec![id.into()];
    }
    let count = chosen.len();
    chosen.retain(|it| it != id);
    if chosen.len() == count {
        chosen.push(id.into());
    }
    chosen
}

#[cfg(test)]
mod tests;
