// SPDX-License-Identifier: GPL-2.0-only
//! The sketch commands that report on a sketch, and the sketch that each command works on (#4395).

use crate::{
    selection::{SelectionItem, SelectionKind},
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, dispatch, edited_sketch, sketch_error, tool_of},
    workspace_sketch_selection::entity_prefix,
    workspace_state::WorkspaceState,
};
use oblikovati_api::wire::{
    METHOD_SKETCH_GET_COORDINATE_FRAME, METHOD_SKETCH_PREVIEW_COORDINATE_FRAME,
    RegionPropertiesResult, SketchCoordinateFrameView,
};
use oblikovati_command_core::{PanelValue, SketchOverlaySampler, SketchRenderPlane};
use oblikovati_foundation::{Diagnostic, Dimension, DocumentId, Quantity, UnitsOfMeasure};
use oblikovati_sketch::{DocumentSketchId, SketchKernelService, SketchToolKind, SketchToolSlice};
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

/// The open sketch; `Sketch.EditCoordinateSystem` changes a finished sketch that the user names.
pub(crate) fn target_sketch(
    state: &WorkspaceState,
    document: DocumentId,
    (tool, values): (&SketchToolSlice, &PanelValues),
) -> Result<DocumentSketchId, WorkspaceError> {
    let open = edited_sketch(state, document);
    if tool.kind() != SketchToolKind::EditCoordinateSystem {
        return open;
    }
    let refused = |expected: String| {
        WorkspaceError::Invalid(format!("Edit Coordinate System: expected {expected}"))
    };
    if let Ok(open) = open {
        let expected = format!("a finished sketch; finish sketch {} first", open.0);
        return Err(refused(expected));
    }
    let named = tool.named_sketch(values)?;
    let named = named.map(DocumentSketchId);
    named.ok_or_else(|| refused("the number of a sketch, got an empty field".into()))
}

/// Check the sketch, and select the entities that have a problem. The document stays unchanged.
pub(crate) fn report_problems(
    state: &mut WorkspaceState,
    (document, sketch): (DocumentId, DocumentSketchId),
    (tool, values): (&SketchToolSlice, &PanelValues),
) -> Result<String, WorkspaceError> {
    let part = state.require_part(document)?.document();
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let (report, entities) = tool.examine(values, placed.geometry())?;
    state.clear_selection();
    for entity in entities {
        let reference_key = format!("{}{entity}", entity_prefix(sketch));
        state.toggle_selection(SelectionItem {
            document,
            kind: SelectionKind::SketchEntity,
            label: reference_key.clone(),
            reference_key,
        });
    }
    Ok(report)
}

fn preview_frame(
    state: &mut WorkspaceState,
    document: DocumentId,
    (tool, values): (&SketchToolSlice, &PanelValues),
) -> Result<SketchCoordinateFrameView, WorkspaceError> {
    let sketch = target_sketch(state, document, (tool, values))?;
    let part = state.require_part(document)?.document();
    let index = part.sketches().wire_index(sketch).map_err(sketch_error)?;
    let (method, body) = if changes_frame(values) {
        let placed = part.sketches().get(sketch).map_err(sketch_error)?;
        let geometry = placed.geometry();
        let request = tool.contract_request(index, values, geometry, part.parameters())?;
        (METHOD_SKETCH_PREVIEW_COORDINATE_FRAME, request.1)
    } else {
        let present = serde_json::json!({"sketchIndex": index});
        (METHOD_SKETCH_GET_COORDINATE_FRAME, present)
    };
    let view = serde_json::from_slice(&dispatch(state, method, &body)?);
    view.map_err(|cause| WorkspaceError::Invalid(format!("{method}: expected its result: {cause}")))
}

fn changes_frame(values: &PanelValues) -> bool {
    ["origin", "axis"].iter().any(|field| {
        matches!(values.get(*field), Some(PanelValue::Text(text)) if !text.trim().is_empty())
    })
}

/// The measured region in the length unit of the document; the reply is in centimeters.
pub(crate) fn region_report(
    units: &UnitsOfMeasure,
    reply: &[u8],
) -> Result<String, WorkspaceError> {
    let region: RegionPropertiesResult = serde_json::from_slice(reply).map_err(|cause| {
        WorkspaceError::Invalid(format!(
            "region properties: expected its API result: {cause}"
        ))
    })?;
    let lines = report_lines(&region, length_scale(units)).join(", ");
    Ok(format!("Region Properties: {lines}"))
}

/// The name of the length unit of a document, and how many of them are one centimeter.
fn length_scale(units: &UnitsOfMeasure) -> (&str, f64) {
    let scale = units.to_preferred(Quantity::new(1.0, Dimension::Length));
    (units.preferred_name(Dimension::Length), scale)
}

/// The smallest closed region at a click: its measures, and its outline as short lines.
pub type PickedSketchRegion = (RegionPropertiesResult, Vec<[[f64; 2]; 2]>);

impl<F: DocumentFiles> Workspace<F> {
    /// The problems of the open sketch that the tests with these codes find. The document stays unchanged.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.diagnose_edited_sketch(&[]).is_err(), "no sketch is open");
    /// ```
    pub fn diagnose_edited_sketch(
        &self,
        tests: &[&str],
    ) -> Result<Vec<Diagnostic>, WorkspaceError> {
        let refused = || WorkspaceError::Invalid("Sketch Doctor: expected an open sketch".into());
        let sketch = self.edited_geometry().ok_or_else(refused)?;
        Ok(SketchToolSlice::diagnose(sketch, tests)?)
    }

    /// The code and the name of each test for [`Self::diagnose_edited_sketch`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(workspace.sketch_doctor_tests()[3].1, "Open loops");
    /// ```
    pub fn sketch_doctor_tests(&self) -> [(&'static str, &'static str); 5] {
        SketchToolSlice::doctor_tests()
    }

    /// The entities of the open sketch that have `problem`.
    ///
    /// # Example
    /// `let ids = workspace.entities_of_sketch_problem(&problem);`
    pub fn entities_of_sketch_problem(&self, problem: &Diagnostic) -> Vec<u64> {
        SketchToolSlice::entities_of_problem(problem)
    }

    /// Close Loop is a treatment for `problem`.
    ///
    /// # Example
    /// `if workspace.can_close_loop(&problem) { /* offer Close Loop */ }`
    pub fn can_close_loop(&self, problem: &Diagnostic) -> bool {
        SketchToolSlice::can_close_loop(problem)
    }

    /// The frame that OK in Edit Coordinate System would give to its sketch, or the present frame
    /// while the panel has no new origin and no axis. `None` for each other command.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(workspace.preview_sketch_frame().unwrap(), None);
    /// ```
    pub fn preview_sketch_frame(
        &mut self,
    ) -> Result<Option<SketchCoordinateFrameView>, WorkspaceError> {
        let open = self.repl().active_tool();
        let open = open.map(|tool| (tool_of(tool.command_id()), tool.commit_values()));
        let Some((Some(tool), values)) = open else {
            return Ok(None);
        };
        let document = self.active_document_id();
        let is_frame = tool.kind() == SketchToolKind::EditCoordinateSystem;
        let Some(document) = document.filter(|_| is_frame) else {
            return Ok(None);
        };
        preview_frame(&mut self.state, document, (&tool, &values)).map(Some)
    }

    /// The smallest closed region of the edited sketch at `point`, or at most `radius` (cm) away.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(workspace.pick_sketch_region([0.0, 0.0], 0.1), None);
    /// ```
    pub fn pick_sketch_region(&self, point: [f64; 2], radius: f64) -> Option<PickedSketchRegion> {
        SketchKernelService::region_at(self.edited_geometry()?, point, radius)
    }

    /// The report about all `regions` as one area, one line for each measure. It is in the length
    /// unit of the document, or in `unit` when the user wants a second report.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.sketch_regions_report(&[], None).is_empty());
    /// ```
    pub fn sketch_regions_report(
        &self,
        regions: &[RegionPropertiesResult],
        unit: Option<&str>,
    ) -> Vec<String> {
        let part = self.active_document().and_then(|it| it.as_part());
        let total = SketchKernelService::total_of_regions(regions);
        let Some((part, total)) = part.zip(total) else {
            return Vec::new();
        };
        let own = length_scale(part.document().parameters().units());
        report_lines(&total, unit.and_then(scale_of).unwrap_or(own))
    }

    /// The strokes at the pointer on a shade of the regions that Region Properties measures.
    ///
    /// # Example
    /// `workspace.shade_sketch_regions(strokes, plane, &[&outline])`
    pub fn shade_sketch_regions(
        &self,
        strokes: Arc<dyn SketchOverlaySampler>,
        plane: SketchRenderPlane,
        outlines: &[&[[[f64; 2]; 2]]],
    ) -> Arc<dyn SketchOverlaySampler> {
        SketchKernelService::shade_regions(strokes, plane, outlines)
    }
}

/// The length unit named `unit`, for example "in".
fn scale_of(unit: &str) -> Option<(&str, f64)> {
    let mut units = UnitsOfMeasure::default();
    units.set_preferred(Dimension::Length, unit).ok()?;
    Some((unit, length_scale(&units).1))
}

fn report_lines(region: &RegionPropertiesResult, (unit, scale): (&str, f64)) -> Vec<String> {
    let mut lines = size_lines(region, (unit, scale));
    let axes = rounded(region.rotation_angle.to_degrees());
    let radii = gyration_radii(region, scale);
    lines.push(format!("principal axes at {axes} deg"));
    lines.push(format!("radii of gyration {radii} {unit}"));
    lines
}

fn size_lines(region: &RegionPropertiesResult, (unit, scale): (&str, f64)) -> Vec<String> {
    let area = rounded(region.area * scale.powi(2));
    let perimeter = rounded(region.perimeter * scale);
    let center = scaled_csv(&region.centroid, scale, 1);
    let moments = scaled_csv(&region.moments_of_inertia, scale, 4);
    let principal = scaled_csv(&region.principal_moments, scale, 4);
    vec![
        format!("area {area} {unit}^2"),
        format!("perimeter {perimeter} {unit}"),
        format!("centroid ({center}) {unit}"),
        format!("moments of inertia Ixx, Iyy, Ixy ({moments}) {unit}^4"),
        format!("principal moments ({principal}) {unit}^4"),
    ]
}

/// The radius for each principal axis: `R1 20, R2 20`.
fn gyration_radii(region: &RegionPropertiesResult, scale: f64) -> String {
    let moments = region.principal_moments.iter().flatten();
    let radii = moments.map(|moment| (moment / region.area).sqrt() * scale);
    let named = radii.enumerate();
    let named = named.map(|(axis, radius)| format!("R{} {}", axis + 1, rounded(radius)));
    named.collect::<Vec<_>>().join(", ")
}

fn scaled_csv(values: &Option<Vec<f64>>, scale: f64, power: i32) -> String {
    values
        .iter()
        .flatten()
        .map(|v| rounded(v * scale.powi(power)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// At most three decimals, without zeros at the end.
fn rounded(value: f64) -> String {
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}
