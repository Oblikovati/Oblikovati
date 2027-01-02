// SPDX-License-Identifier: GPL-2.0-only
//! Export the picked bodies: to an exchange format, for rapid prototyping, and as contours
//! (#4405).

use super::{DesktopRuntime, FILE_NAME, choice, choice_of, note, switch, text_field, with_ending};
use crate::runtime::{object_looks, shell_actions::requests::WireRequest};
use oblikovati_api::{
    types::{
        FORMAT_GLTF, FORMAT_IGES, FORMAT_OBJ, FORMAT_PLY, FORMAT_STEP, FORMAT_STL, FORMAT3_MF,
        RESOLUTION_HIGH, RESOLUTION_LOW, RESOLUTION_MEDIUM,
    },
    wire::{ExportRequest, METHOD_DOCUMENTS_EXPORT},
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;
use std::{borrow::Cow, collections::BTreeMap};

pub(super) const ACTIVE: &str = "File.ExportActive";
pub(super) const PROTOTYPE: &str = "File.ExportPrototype";
pub(super) const CONTOURS: &str = "File.ExportContours";
const ACTIVE_TITLE: &str = "Export Active As";
const PROTOTYPE_TITLE: &str = "Export Rapid Prototype";
const CONTOURS_TITLE: &str = "Export Sliced Contours";
const FORMAT: &str = "Format";
const KEEP_TOPOLOGY: &str = "Keep Topology";
const TESSELLATION: &str = "Tessellation Tolerance";
const EXPORT_ANYWAY: &str = "Export anyway";
const THICKNESS: &str = "Thickness";
/// The limits of the thickness in mm.
const THICKNESSES: [f64; 2] = [0.01, 10.0];
const STEP: &str = "STEP";
const IGES: &str = "IGES";
const NO_PICK: &str = "select the objects to export first";

/// The name in the list, the name in the API, and the ending of the file.
fn formats() -> [(&'static str, Cow<'static, str>, &'static str); 7] {
    [
        (STEP, FORMAT_STEP.0, "step"),
        (IGES, FORMAT_IGES.0, "igs"),
        ("STL", FORMAT_STL.0, "stl"),
        ("OBJ", FORMAT_OBJ.0, "obj"),
        ("PLY", FORMAT_PLY.0, "ply"),
        ("3MF", FORMAT3_MF.0, "3mf"),
        ("glTF", FORMAT_GLTF.0, "gltf"),
    ]
}

/// The largest distance between a facet and its surface for each resolution of the API. The
/// second one is the usual one.
fn tolerances() -> [(&'static str, Cow<'static, str>); 3] {
    [
        ("0.2 mm", RESOLUTION_LOW.0),
        ("0.05 mm", RESOLUTION_MEDIUM.0),
        ("0.0125 mm", RESOLUTION_HIGH.0),
    ]
}

/// These formats keep the exact surfaces; the other ones have triangles.
fn is_exact(format: &str) -> bool {
    [STEP, IGES].contains(&format)
}

fn format_option(format: &str) -> PanelControlSpec {
    if is_exact(format) {
        return switch(KEEP_TOPOLOGY, true);
    }
    let known = tolerances();
    let texts = known.iter().map(|(text, _)| (*text).into()).collect();
    choice(TESSELLATION, texts, known[1].0)
}

fn active_panel(file: &str, format: &str) -> PropertyPanelSpec {
    let formats = formats().map(|(name, _, _)| name.into()).to_vec();
    let controls = vec![
        text_field(FILE_NAME, file.into(), true),
        choice(FORMAT, formats, format),
        format_option(format),
    ];
    let mut panel = object_looks::options_panel([ACTIVE, ACTIVE_TITLE], controls);
    if format == STEP {
        // A STEP file always has the shells with their shared edges.
        panel.disabled_fields.insert(KEEP_TOPOLOGY.into());
    }
    panel
}

fn prototype_panel(file: &str, warning: Option<String>) -> PropertyPanelSpec {
    let mut controls = vec![text_field(FILE_NAME, file.into(), true)];
    if let Some(text) = warning {
        controls.push(note("open-shell", text));
        controls.push(switch(EXPORT_ANYWAY, false));
    }
    object_looks::options_panel([PROTOTYPE, PROTOTYPE_TITLE], controls)
}

fn contour_panel() -> PropertyPanelSpec {
    let controls = vec![
        text_field(FILE_NAME, String::new(), true),
        text_field(THICKNESS, "0.1 mm".into(), true),
    ];
    object_looks::options_panel([CONTOURS, CONTOURS_TITLE], controls)
}

/// Read a length such as "0.5 mm" or "0.5".
fn thickness_of(panel: &PropertyPanelSpec) -> Result<f64, String> {
    let text = object_looks::text_of(panel, THICKNESS)?;
    let number = text.trim_end_matches("mm").trim().parse().ok();
    let [least, most] = THICKNESSES;
    let number = number.filter(|it| (least..=most).contains(it));
    number.ok_or_else(|| {
        format!("{THICKNESS} {text:?}: expected a length from {least} mm to {most} mm")
    })
}

fn active_request(panel: &PropertyPanelSpec) -> Result<ExportRequest, String> {
    let wanted = choice_of(panel, FORMAT).unwrap_or_default();
    let format = formats().into_iter().find(|(name, _, _)| *name == wanted);
    let (name, format, ending) =
        format.ok_or_else(|| format!("{FORMAT} {wanted:?}: expected a format of the list"))?;
    let tolerance = choice_of(panel, TESSELLATION);
    let resolution = tolerances()
        .into_iter()
        .find(|(text, _)| Some(*text) == tolerance);
    let separate = name == IGES && !object_looks::is_checked(panel, KEEP_TOPOLOGY);
    let surfaces = || BTreeMap::from([("representation".into(), "surfaces".into())]);
    Ok(ExportRequest {
        path: with_ending(object_looks::text_of(panel, FILE_NAME)?, ending),
        format: format.into_owned(),
        resolution: resolution.map_or_else(String::new, |(_, it)| it.into_owned()),
        options: separate.then(surfaces),
        ..Default::default()
    })
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_export_command(&mut self, command: &str) -> Result<bool, String> {
        let (panel, title) = match command {
            ACTIVE => (active_panel("", STEP), ACTIVE_TITLE),
            PROTOTYPE => (prototype_panel("", None), PROTOTYPE_TITLE),
            CONTOURS => (contour_panel(), CONTOURS_TITLE),
            _ => return Ok(false),
        };
        self.keys_to_export(title)?;
        self.open_file_panel(panel);
        Ok(true)
    }

    /// The bodies of the picked objects. A picked face or edge stands for its body.
    fn keys_to_export(&mut self, title: &str) -> Result<Vec<String>, String> {
        let bodies = self.picked_bodies()?;
        if bodies.is_empty() {
            return Err(format!("{title}: {NO_PICK}"));
        }
        Ok(bodies.into_iter().map(|body| body.key).collect())
    }

    /// Show the options of the new format; `false` for the other fields.
    pub(super) fn change_export_format(
        &mut self,
        panel: &PropertyPanelSpec,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        let (FORMAT, PanelValue::Choice(format)) = (field, value) else {
            return false;
        };
        let file = object_looks::text_of(panel, FILE_NAME).unwrap_or_default();
        let panel = active_panel(file, format);
        self.shell.update_property_panel(panel);
        true
    }

    /// Write the file of the panel, and report it.
    pub(super) fn export_from_panel(
        &mut self,
        panel: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let keys = self.keys_to_export(&panel.title)?;
        match panel.command_id.as_str() {
            ACTIVE => self.write_export(active_request(panel)?, keys),
            PROTOTYPE => self.export_prototype(panel, keys),
            _ => self.export_contours(panel, &keys),
        }
    }

    pub(super) fn write_export(
        &mut self,
        mut request: ExportRequest,
        keys: Vec<String>,
    ) -> Result<String, String> {
        request.body_keys = Some(keys);
        self.request_reply(&WireRequest::new(METHOD_DOCUMENTS_EXPORT, &request)?)?;
        Ok(format!("Exported {}", request.path))
    }

    /// A machine for prototypes needs a closed mesh. An open one shows its edges, and the user
    /// decides.
    fn export_prototype(
        &mut self,
        panel: &PropertyPanelSpec,
        keys: Vec<String>,
    ) -> Result<String, String> {
        let file = object_looks::text_of(panel, FILE_NAME)?;
        if !object_looks::is_checked(panel, EXPORT_ANYWAY) {
            self.refuse_open_shell(file, &keys)?;
        }
        let request = ExportRequest {
            path: with_ending(file, "stl"),
            format: FORMAT_STL.0.into(),
            resolution: RESOLUTION_HIGH.0.into(),
            ..Default::default()
        };
        self.write_export(request, keys)
    }

    fn refuse_open_shell(&mut self, file: &str, keys: &[String]) -> Result<(), String> {
        let document = self.document_for_file(PROTOTYPE_TITLE)?;
        let part = self.workspace.evaluate_part(document);
        let part = part.map_err(|cause| cause.to_string())?;
        let open_sides = part.open_mesh_side_count(keys);
        if open_sides.map_err(|cause| cause.to_string())? == 0 {
            return Ok(());
        }
        let edges = part.open_edge_keys(keys);
        let edges = edges.map_err(|cause| cause.to_string())?;
        let warning = format!("The shell is open at {} edges", edges.len());
        if !edges.is_empty() {
            self.show_selected_items(edges.iter().map(|key| format!("edge:{key}")).collect());
        }
        let panel = prototype_panel(file, Some(warning.clone()));
        self.shell.update_property_panel(panel);
        Err(warning)
    }

    fn export_contours(
        &mut self,
        panel: &PropertyPanelSpec,
        keys: &[String],
    ) -> Result<String, String> {
        let thickness = thickness_of(panel)?;
        let path = with_ending(object_looks::text_of(panel, FILE_NAME)?, "slc");
        let document = self.document_for_file(CONTOURS_TITLE)?;
        let part = self.workspace.evaluate_part(document);
        let part = part.map_err(|cause| cause.to_string())?;
        let file = part.contour_file(keys, thickness);
        let (bytes, count) = file.map_err(|cause| format!("{CONTOURS_TITLE}: {cause}"))?;
        let written = self.workspace.write_export_file(&path, &bytes);
        written.map_err(|cause| cause.to_string())?;
        Ok(format!("Exported {path} with {count} slices"))
    }
}
