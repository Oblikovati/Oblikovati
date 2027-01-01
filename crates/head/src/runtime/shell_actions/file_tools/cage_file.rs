// SPDX-License-Identifier: GPL-2.0-only
//! Export Active as Subdiv: the control cages of the picked freeform bodies with their creases, or
//! their limit surfaces (#4405).

use super::{DesktopRuntime, FILE_NAME, choice, choice_of, text_field};
use crate::runtime::object_looks;
use oblikovati_api::{
    types::FORMAT_OBJ,
    wire::{BodyInfo, ExportRequest, FreeformGetCageResult},
};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;
use std::fmt::Write;

pub(super) const COMMAND: &str = "File.ExportSubdiv";
const TITLE: &str = "Export Active as Subdiv";
const FORMAT: &str = "Format";
const REPRESENTATION: &str = "Representation";
const OBJ: &str = "OBJ";
const USD: &str = "USD";
const CAGE: &str = "Cage";
const LIMIT: &str = "Limit";
/// A crease of the application goes from 0 to 1. In the files, 10 is a fully sharp edge.
const FULL_SHARPNESS: f64 = 10.0;

/// The name of a body and its cage in cm.
type NamedCage = (String, FreeformGetCageResult);

pub(super) fn panel() -> PropertyPanelSpec {
    let list = |entries: [&str; 2]| entries.map(String::from).to_vec();
    let controls = vec![
        text_field(FILE_NAME, String::new(), true),
        choice(FORMAT, list([OBJ, USD]), OBJ),
        choice(REPRESENTATION, list([CAGE, LIMIT]), CAGE),
    ];
    object_looks::options_panel([COMMAND, TITLE], controls)
}

/// The corner numbers of each face.
fn faces_of(cage: &FreeformGetCageResult) -> Vec<&[i64]> {
    let faces = cage.faces.iter().flatten();
    faces.filter_map(|face| face.vertices.as_deref()).collect()
}

/// The two corners and the sharpness in the file of each creased edge.
fn creases_of(cage: &FreeformGetCageResult) -> Vec<([i64; 2], f64)> {
    let edges = cage.creased_edges.iter().flatten();
    let sharp = edges.filter(|edge| edge.sharpness > 0.0);
    sharp
        .map(|edge| ([edge.a, edge.b], FULL_SHARPNESS * edge.sharpness))
        .collect()
}

/// One object for each cage. The y axis points up, and the first corner of the file is 1.
fn obj_text(cages: &[NamedCage]) -> String {
    let mut text = String::from("# Oblikovati control cage, centimeters\n");
    let mut first = 1;
    for (name, cage) in cages {
        let _ = writeln!(text, "o {}", name.replace(char::is_whitespace, "_"));
        let corners = cage.vertices.as_deref().unwrap_or_default();
        for [x, y, z] in corners {
            let _ = writeln!(text, "v {x} {z} {}", -y);
        }
        for face in faces_of(cage) {
            let corners: Vec<String> = face.iter().map(|it| (it + first).to_string()).collect();
            let _ = writeln!(text, "f {}", corners.join(" "));
        }
        for ([a, b], sharpness) in creases_of(cage) {
            let _ = writeln!(text, "# crease {} {} {sharpness}", a + first, b + first);
        }
        first += corners.len() as i64;
    }
    text
}

/// A name in a USD file has letters, digits and underscores only.
fn usd_name(name: &str, index: usize) -> String {
    let kept = name.chars().filter(|c| c.is_ascii_alphanumeric());
    format!("Cage{}_{}", index + 1, kept.collect::<String>())
}

fn listed<T: std::fmt::Display>(values: impl IntoIterator<Item = T>) -> String {
    let texts: Vec<String> = values.into_iter().map(|it| it.to_string()).collect();
    format!("[{}]", texts.join(", "))
}

fn usd_mesh(name: &str, cage: &FreeformGetCageResult) -> String {
    let (shape, creases) = (usd_shape(cage), usd_creases(&creases_of(cage)));
    let rows = shape.into_iter().chain(creases);
    let rows: String = rows
        .map(|(key, value)| format!("    {key} = {value}\n"))
        .collect();
    format!("\ndef Mesh \"{name}\"\n{{\n{rows}}}\n")
}

type UsdRow = (&'static str, String);

fn usd_shape(cage: &FreeformGetCageResult) -> [UsdRow; 4] {
    let faces = faces_of(cage);
    let corners = cage.vertices.iter().flatten();
    let points = listed(corners.map(|[x, y, z]| format!("({x}, {y}, {z})")));
    [
        ("uniform token subdivisionScheme", "\"catmullClark\"".into()),
        (
            "int[] faceVertexCounts",
            listed(faces.iter().map(|face| face.len())),
        ),
        (
            "int[] faceVertexIndices",
            listed(faces.iter().copied().flatten()),
        ),
        ("point3f[] points", points),
    ]
}

fn usd_creases(creases: &[([i64; 2], f64)]) -> [UsdRow; 3] {
    let corners = creases.iter().flat_map(|(edge, _)| edge);
    let sharpnesses = creases.iter().map(|(_, sharpness)| sharpness);
    [
        ("int[] creaseIndices", listed(corners)),
        ("int[] creaseLengths", listed(creases.iter().map(|_| 2))),
        ("float[] creaseSharpnesses", listed(sharpnesses)),
    ]
}

fn usd_text(cages: &[NamedCage]) -> String {
    let head = "#usda 1.0\n(\n    metersPerUnit = 0.01\n    upAxis = \"Z\"\n)\n";
    let meshes = cages.iter().enumerate();
    let meshes = meshes.map(|(index, (name, cage))| usd_mesh(&usd_name(name, index), cage));
    format!("{head}{}", meshes.collect::<String>())
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The picked freeform bodies. The other objects have no cage.
    fn picked_forms(&mut self) -> Result<Vec<BodyInfo>, String> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let forms = part.map(|part| part.document().shown_forms());
        let forms = forms.unwrap_or_default();
        let mut bodies = self.picked_bodies()?;
        bodies.retain(|body| forms.contains(&body.feature_id));
        if bodies.is_empty() {
            return Err(format!("{TITLE}: select a subdivision body first"));
        }
        Ok(bodies)
    }

    pub(super) fn open_cage_panel(&mut self) -> Result<(), String> {
        self.picked_forms()?;
        self.open_file_panel(panel());
        Ok(())
    }

    pub(super) fn export_cages(&mut self, panel: &PropertyPanelSpec) -> Result<String, String> {
        let bodies = self.picked_forms()?;
        let is_usd = choice_of(panel, FORMAT) == Some(USD);
        let ending = if is_usd { "usda" } else { "obj" };
        let path = super::with_ending(object_looks::text_of(panel, FILE_NAME)?, ending);
        if choice_of(panel, REPRESENTATION) == Some(LIMIT) {
            return self.export_limit_surface(path, is_usd, bodies);
        }
        let cages = self.named_cages(bodies)?;
        let text = if is_usd {
            usd_text(&cages)
        } else {
            obj_text(&cages)
        };
        let written = self.workspace.write_export_file(&path, text.as_bytes());
        written.map_err(|cause| cause.to_string())?;
        Ok(format!("Exported {path} with {} cages", cages.len()))
    }

    fn named_cages(&mut self, bodies: Vec<BodyInfo>) -> Result<Vec<NamedCage>, String> {
        let cages = bodies.into_iter();
        let cages = cages.map(|body| Ok((body.name, self.query_freeform_cage(body.feature_id)?)));
        cages.collect()
    }

    fn export_limit_surface(
        &mut self,
        path: String,
        is_usd: bool,
        bodies: Vec<BodyInfo>,
    ) -> Result<String, String> {
        if is_usd {
            return Err(format!(
                "{REPRESENTATION} {LIMIT}: expected the format {OBJ}"
            ));
        }
        let request = ExportRequest {
            path,
            format: FORMAT_OBJ.0.into(),
            ..Default::default()
        };
        self.write_export(request, bodies.into_iter().map(|body| body.key).collect())
    }
}

#[cfg(test)]
#[path = "cage_file_tests.rs"]
mod tests;
