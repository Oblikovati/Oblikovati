// SPDX-License-Identifier: GPL-2.0-only
//! The values in the Properties window of a component, and the commands of its menu (#4433).

use super::{DesktopRuntime, document_projection::browser_rows::structure_text};
use oblikovati_api::{
    types::{Matrix, VariantValue},
    wire::*,
};
use oblikovati_foundation::{DESIGN_TRACKING, DocumentId, SUMMARY_INFORMATION};
use oblikovati_gui::{
    GuiBodyPhysical, GuiCommandState, GuiComponentMass, GuiComponentProperties, GuiOccurrencePath,
    GuiPropertyTab,
};
use oblikovati_workspace::{DocumentFiles, TemplateMaterial};
use serde::{Serialize, de::DeserializeOwned};

const NO_VALUE: &str = "N/A";
const AS_MATERIAL: &str = "As Material";
/// The design properties that tell the state of the work and not the identity of the component.
const STATUS_WORDS: [&str; 5] = ["Status", "Checked", "Approved", "Date", "State"];

/// The component whose window is open.
#[derive(Clone, Debug)]
pub(super) struct OpenComponent {
    assembly: DocumentId,
    occurrence: u64,
    path: GuiOccurrencePath,
    values: GuiComponentProperties,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_component_properties(
        &mut self,
        path: &GuiOccurrencePath,
        occurrence: u64,
    ) -> Result<(), String> {
        let assembly = self.workspace.active_document_id();
        let assembly = assembly.ok_or("Properties: expected an open assembly, got none")?;
        let values = self.component_values(path, occurrence)?;
        self.frame.component_properties = Some(OpenComponent {
            assembly,
            occurrence,
            path: path.clone(),
            values,
        });
        Ok(())
    }

    /// Read the values again after a change of the assembly. The window closes with its component.
    pub(super) fn refresh_component_properties(&mut self) {
        let front = self.workspace.active_document_id();
        let Some(mut open) = self.frame.component_properties.take() else {
            return;
        };
        if Some(open.assembly) != front {
            self.frame.component_properties = Some(open);
            return;
        }
        match self.component_values(&open.path, open.occurrence) {
            Ok(values) => {
                open.values = values;
                self.frame.component_properties = Some(open);
            }
            Err(cause) => self.status_message = format!("Properties: {cause}"),
        }
    }

    pub(super) fn apply_component_properties(&self, commands: &mut GuiCommandState) {
        let front = self.workspace.active_document_id();
        let open = self.frame.component_properties.as_ref();
        let open = open.filter(|open| Some(open.assembly) == front);
        commands.component_properties = open.map(|open| open.values.clone());
    }

    /// The document of the component comes to the front by itself, not in its assembly.
    pub(super) fn open_document_of_component(&mut self, occurrence: u64) -> Result<(), String> {
        let document = self.workspace.document_of_component(occurrence);
        let document = document.map_err(|cause| cause.to_string())?;
        let document = document.ok_or("Open: expected a component with a document")?;
        self.activate_document_window(document.raw())
    }

    fn component_values(
        &mut self,
        path: &GuiOccurrencePath,
        occurrence: u64,
    ) -> Result<GuiComponentProperties, String> {
        let (ordinal, row) = self.placed_row(occurrence)?;
        let structure = self
            .workspace
            .component_structures()
            .get(ordinal)
            .map_or_else(String::new, structure_text);
        let document = self
            .workspace
            .document_of_component(occurrence)
            .map_err(|cause| cause.to_string())?;
        self.build_component_properties((path, occurrence, document), (structure, row))
    }

    fn build_component_properties(
        &mut self,
        (path, occurrence, document): (&GuiOccurrencePath, u64, Option<DocumentId>),
        (structure, row): (String, OccurrenceInfo),
    ) -> Result<GuiComponentProperties, String> {
        Ok(GuiComponentProperties {
            path: path.clone(),
            structure,
            is_virtual: row.virtual_,
            suppressed: row.suppressed,
            visible: row.visible,
            enabled: row.enabled,
            grounded: row.grounded,
            appearance: self.component_appearance(occurrence),
            offsets: offset_texts(&row.transform),
            rows: self.property_rows(document, &row.part_number)?,
            mass: self.component_mass(document),
            name: row.name,
        })
    }

    /// The component and its position in the list of the open assembly.
    fn placed_row(&mut self, occurrence: u64) -> Result<(usize, OccurrenceInfo), String> {
        let placed: OccurrencesResult =
            self.read_reply(METHOD_ASSEMBLY_OCCURRENCES, &serde_json::json!({}))?;
        let placed = placed.occurrences.unwrap_or_default();
        let mut rows = placed.into_iter().enumerate();
        rows.find(|(_, row)| row.id == occurrence).ok_or_else(|| {
            format!("component {occurrence}: expected a component of the open assembly")
        })
    }

    fn component_appearance(&self, occurrence: u64) -> String {
        let own = self.workspace.component_appearance(occurrence);
        own.unwrap_or_else(|| AS_MATERIAL.to_owned())
    }

    /// A virtual component has no document; its part number is in the assembly.
    fn property_rows(
        &mut self,
        document: Option<DocumentId>,
        part_number: &str,
    ) -> Result<Vec<(GuiPropertyTab, String, String)>, String> {
        let Some(document) = document else {
            return Ok(vec![virtual_part_number_row(part_number)]);
        };
        let args = ListPropertiesArgs {
            document: document.raw(),
        };
        let reply: ListPropertiesResult =
            self.read_reply(METHOD_DOCUMENTS_LIST_PROPERTIES, &args)?;
        Ok(reply
            .properties
            .unwrap_or_default()
            .into_iter()
            .map(|it| (property_tab(&it), it.name, value_text(&it.value.value)))
            .collect())
    }

    fn component_mass(&mut self, document: Option<DocumentId>) -> Result<GuiComponentMass, String> {
        let Some(document) = document else {
            return Ok(mass_text(&MassPropertiesResult::default(), NO_VALUE.into()));
        };
        let mass = self.workspace.document_mass(document);
        let mass = mass.map_err(|cause| cause.to_string())?;
        let material = match self.workspace.document_material(document) {
            Some(TemplateMaterial::Assigned { name, .. }) => name,
            Some(TemplateMaterial::Unresolved { id }) => format!("{id} (not in a library)"),
            Some(TemplateMaterial::Unassigned) => "Not assigned".into(),
            None => NO_VALUE.into(),
        };
        Ok(mass_text(&mass, material))
    }

    /// A question that changes nothing, thus the browser does not read the assembly again.
    pub(super) fn read_reply<T: DeserializeOwned>(
        &mut self,
        method: &str,
        args: &impl Serialize,
    ) -> Result<T, String> {
        let request = serde_json::to_vec(args).map_err(|cause| cause.to_string())?;
        let mut no_capture = || Err(format!("{method}: a state query takes no picture"));
        let reply = self.call_display_host_checked(method, &request, &mut no_capture);
        let reply = reply.map_err(|cause| cause.0)?;
        serde_json::from_slice(&reply).map_err(|cause| format!("{method} reply: {cause}"))
    }
}

fn property_tab(property: &PropertyInfo) -> GuiPropertyTab {
    let is_status = || STATUS_WORDS.iter().any(|word| property.name.contains(word));
    match property.set.as_str() {
        DESIGN_TRACKING if is_status() => GuiPropertyTab::Status,
        DESIGN_TRACKING => GuiPropertyTab::Project,
        SUMMARY_INFORMATION => GuiPropertyTab::Summary,
        _ => GuiPropertyTab::Custom,
    }
}

fn value_text(value: &VariantValue) -> String {
    match value {
        VariantValue::String(text) => text.clone(),
        VariantValue::Integer(number) => number.to_string(),
        VariantValue::Double(number) => number.to_string(),
        VariantValue::Boolean(true) => "Yes".into(),
        VariantValue::Boolean(false) => "No".into(),
        VariantValue::Bytes(bytes) => {
            format!("{} bytes", bytes.0.as_ref().map_or(0, Vec::len))
        }
        VariantValue::Uninitialized => String::new(),
    }
}

/// A component without mass has no center and no moments.
pub(super) fn mass_text(mass: &MassPropertiesResult, material: String) -> GuiComponentMass {
    let has_mass = mass.mass_g > 0.0;
    let shown = |value: f64, unit: &str| match has_mass {
        true => format!("{value:.3} {unit}"),
        false => NO_VALUE.to_owned(),
    };
    let center = [mass.centroid_x_mm, mass.centroid_y_mm, mass.centroid_z_mm];
    GuiComponentMass {
        material,
        values: GuiBodyPhysical {
            mass: format!("{:.3} g", mass.mass_g),
            area: format!("{:.3} mm^2", mass.surface_area_mm2),
            volume: format!("{:.3} mm^3", mass.volume_mm3),
            center: center.map(|value| shown(value, "mm")),
        },
        moments: mass
            .principal_moments_gmm2
            .map(|value| shown(value, "g mm^2")),
    }
}

fn virtual_part_number_row(part_number: &str) -> (GuiPropertyTab, String, String) {
    (
        GuiPropertyTab::Project,
        "Part Number".into(),
        part_number.to_owned(),
    )
}

/// The position in millimeters, and the turns about X, then Y, then Z in degrees.
pub(super) fn offset_texts(placement: &Matrix) -> [String; 6] {
    let at = |row: usize, column: usize| placement.cells[4 * row + column];
    let turns = [
        at(2, 1).atan2(at(2, 2)),
        (-at(2, 0)).atan2(at(0, 0).hypot(at(1, 0))),
        at(1, 0).atan2(at(0, 0)),
    ];
    // The sum with zero removes the sign of a negative zero.
    std::array::from_fn(|index| match index {
        0..=2 => format!("{:.3} mm", at(index, 3) * 10.0 + 0.0),
        _ => format!("{:.3} deg", turns[index - 3].to_degrees() + 0.0),
    })
}
