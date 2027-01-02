// SPDX-License-Identifier: GPL-2.0-only
//! Measure on the model: the selected faces and edges give a report in a panel (#4429).

use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        BodyFaceGeometryArgs, BodyFaceGeometryResult, METHOD_ANALYSIS_MEASURE,
        METHOD_BODY_FACE_GEOMETRY, METHOD_MODEL_REFERENCE_KEYS, MeasureArgs, MeasureResult,
        ReferenceKeysResult,
    },
};
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::{DocumentFiles, Workspace};

const MM_PER_CM: f64 = 10.0;
const PROMPT: &str = "Measure: select a face, an edge, or a curve";

/// The running command, with the items that its report is about.
#[derive(Default)]
pub(in crate::runtime) struct ModelMeasure {
    document: Option<DocumentId>,
    items: Vec<String>,
    rows: Vec<String>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the report on the selected items; without them, the panel asks for the first one.
    pub(super) fn start_model_measure(&mut self) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Measure: expected an open document, got none")?;
        if self.workspace.repl().active_tool().is_some() {
            self.escape_active_interaction();
        }
        self.frame.model_measure = Some(ModelMeasure {
            document: Some(document),
            ..ModelMeasure::default()
        });
        self.report_measured_items();
        Ok(())
    }

    pub(in crate::runtime) fn model_measure_runs(&self) -> bool {
        let running = self.frame.model_measure.as_ref();
        running.is_some_and(|it| it.document == self.workspace.active_document_id())
    }

    /// A second click measures the distance to the first item; a third click starts again.
    pub(in crate::runtime) fn measure_takes_second_item(&self) -> bool {
        self.model_measure_runs() && self.selected_model_items().len() == 1
    }

    /// Read the sizes again after a change of the selection or of the model.
    pub(in crate::runtime) fn report_measured_items(&mut self) {
        if !self.model_measure_runs() {
            return;
        }
        let items = self.selected_model_items().to_vec();
        let measured = self.measure_items(&items);
        let (rows, message) = measured.unwrap_or_else(|refusal| (Vec::new(), refusal));
        self.status_message = message;
        if let Some(measure) = &mut self.frame.model_measure {
            (measure.items, measure.rows) = (items, rows);
        }
    }

    /// The report of the panel, when the command runs on the document in front.
    pub(super) fn measured_rows(&self) -> Option<Vec<String>> {
        let measure = self.frame.model_measure.as_ref();
        let measure = measure.filter(|_| self.model_measure_runs())?;
        // Another command can clear the selection, and the sizes of the old items are then wrong.
        let is_current = measure.items == self.selected_model_items();
        Some(if is_current {
            measure.rows.clone()
        } else {
            Vec::new()
        })
    }

    /// The lines of the panel and the line of the status bar.
    fn measure_items(&mut self, items: &[String]) -> Result<(Vec<String>, String), String> {
        if items
            .iter()
            .any(|item| Workspace::<F>::is_finished_curve(item))
        {
            return self.measure_sketch_curves(items);
        }
        self.measure_body_items(items)
    }

    fn measure_body_items(&mut self, items: &[String]) -> Result<(Vec<String>, String), String> {
        let mut rows = Vec::new();
        for (index, item) in items.iter().enumerate().take(2) {
            self.append_item_measurement(&mut rows, index, item)?;
        }
        let message = match items {
            [] => PROMPT.into(),
            [_] => rows[1].replacen(' ', ": ", 1),
            [first, second] => {
                let size = self.measure_value("minDistance", first, Some(second))?;
                rows.push(format!("Minimum distance {size}"));
                format!("Minimum distance: {size}")
            }
            _ => return Err(measure_refusal(items)),
        };
        Ok((rows, message))
    }

    /// A curve of a finished sketch gives the same rows as in the open sketch.
    fn measure_sketch_curves(&mut self, items: &[String]) -> Result<(Vec<String>, String), String> {
        let rows = self.workspace.measure_finished_curves(items);
        let rows = rows.map_err(|cause| format!("Measure: {cause}"))?;
        let distance = rows.iter().find(|row| row.starts_with("Minimum Distance"));
        let message = distance.or(rows.get(1)).cloned().unwrap_or_default();
        Ok((rows, message))
    }

    fn append_item_measurement(
        &mut self,
        rows: &mut Vec<String>,
        index: usize,
        item: &str,
    ) -> Result<(), String> {
        let (kind, name) = size_of(item)?;
        let title = if kind == "area" { "Face" } else { "Edge" };
        rows.push(format!("Selection {}: {title}", index + 1));
        let size = self.measure_value(kind, item, None)?;
        rows.push(format!("{name} {size}"));
        if kind == "area" {
            self.append_cylinder_sizes(rows, item)?;
        }
        Ok(())
    }

    /// A cylinder also has a diameter and a radius; each other face adds nothing.
    fn append_cylinder_sizes(&mut self, rows: &mut Vec<String>, face: &str) -> Result<(), String> {
        let (body_index, face_key) = self.body_of(face)?;
        let args = BodyFaceGeometryArgs {
            body_index,
            face_key,
            ..BodyFaceGeometryArgs::default()
        };
        let found: BodyFaceGeometryResult = self.read_reply(METHOD_BODY_FACE_GEOMETRY, &args)?;
        if found.surface.kind == "cylinder" {
            let radius = found.surface.radius * MM_PER_CM;
            rows.push(format!("Diameter {} mm", three_decimals(2.0 * radius)));
            rows.push(format!("Radius {} mm", three_decimals(radius)));
        }
        Ok(())
    }

    fn measure_value(
        &mut self,
        kind: &str,
        first: &str,
        second: Option<&String>,
    ) -> Result<String, String> {
        let (body_index, key_a) = self.body_of(first)?;
        let key_b = self.optional_second_key(body_index, second)?;
        let args = MeasureArgs {
            body_index,
            type_: kind.into(),
            key_a,
            key_b,
            ..MeasureArgs::default()
        };
        let found: MeasureResult = self.read_reply(METHOD_ANALYSIS_MEASURE, &args)?;
        Ok(format!("{} {}", three_decimals(found.value), found.unit))
    }

    fn optional_second_key(
        &mut self,
        body: i64,
        second: Option<&String>,
    ) -> Result<String, String> {
        match second {
            Some(other) => self.same_body_key(body, other),
            None => Ok(String::new()),
        }
    }

    fn same_body_key(&mut self, body: i64, second: &str) -> Result<String, String> {
        let (other, key) = self.body_of(second)?;
        if other != body {
            return Err(format!(
                "Measure: expected two items of one body, got bodies {body} and {other}"
            ));
        }
        Ok(key)
    }

    /// The index of the body that has the selected face or edge, and the key of this item.
    fn body_of(&mut self, item: &str) -> Result<(i64, String), String> {
        let refuse = || measure_refusal(std::slice::from_ref(&item.to_owned()));
        let (kind, key) = item.split_once(':').ok_or_else(refuse)?;
        let keys: ReferenceKeysResult =
            self.read_reply(METHOD_MODEL_REFERENCE_KEYS, &EmptyObject::default())?;
        let bodies = keys.bodies.unwrap_or_default();
        let place = bodies.iter().position(|body| {
            let entities = match kind {
                "face" => body.faces.as_ref(),
                "edge" => body.edges.as_ref(),
                _ => None,
            };
            entities.is_some_and(|all| all.iter().any(|entity| entity.key == key))
        });
        let index = place.and_then(|place| i64::try_from(place).ok());
        Ok((index.ok_or_else(refuse)?, key.to_owned()))
    }
}

/// The measurement of one item, and its name in the report.
fn size_of(item: &str) -> Result<(&'static str, &'static str), String> {
    match item.split_once(':') {
        Some(("face", _)) => Ok(("area", "Area")),
        Some(("edge", _)) => Ok(("length", "Length")),
        _ => Err(measure_refusal(std::slice::from_ref(&item.to_owned()))),
    }
}

fn measure_refusal(items: &[String]) -> String {
    format!("Measure: expected one or two selected faces or edges, got {items:?}")
}

/// The zeros stay: they tell the user how exact the size is (#4432).
fn three_decimals(value: f64) -> String {
    format!("{value:.3}")
}
