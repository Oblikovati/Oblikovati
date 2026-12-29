// SPDX-License-Identifier: GPL-2.0-only
//! The sketch commands that report on a sketch, and the sketch that each command works on (#4395).

use crate::{
    selection::{SelectionItem, SelectionKind},
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, edited_sketch, sketch_error},
    workspace_sketch_selection::entity_prefix,
    workspace_state::WorkspaceState,
};
use oblikovati_api::wire::RegionPropertiesResult;
use oblikovati_foundation::{Dimension, DocumentId, Quantity, UnitsOfMeasure};
use oblikovati_sketch::{DocumentSketchId, SketchKernelService, SketchToolKind, SketchToolSlice};
use oblikovati_storage::DocumentFiles;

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
    let unit = units.preferred_name(Dimension::Length);
    let scale = units.to_preferred(Quantity::new(1.0, Dimension::Length));
    Ok(format_region_report(&region, unit, scale))
}

impl<F: DocumentFiles> Workspace<F> {
    /// Pick the smallest closed 2D profile region containing or within `radius` (cm) of `point`
    /// in the edited sketch, and format its region properties report in the document's units.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(Workspace::new(MemoryDocumentFiles::default()).pick_sketch_region_report([0.0, 0.0], 0.1), None);
    /// ```
    pub fn pick_sketch_region_report(&self, point: [f64; 2], radius: f64) -> Option<String> {
        let document = self.state.active_document_id()?;
        let part = self.state.require_part(document).ok()?.document();
        let sketch = self.edited_geometry()?;
        let pick = SketchKernelService::pick_profile_at(sketch, point, radius)
            .ok()
            .flatten()?;
        let units = part.parameters().units();
        let unit = units.preferred_name(Dimension::Length);
        let scale = units.to_preferred(Quantity::new(1.0, Dimension::Length));
        let region = RegionPropertiesResult {
            area: pick.measure.area,
            perimeter: pick.measure.perimeter,
            centroid: Some(vec![pick.measure.centroid[0], pick.measure.centroid[1]]),
            moments_of_inertia: Some(pick.inertia.to_vec()),
            ..RegionPropertiesResult::default()
        };
        Some(format_region_report(&region, unit, scale))
    }
}

fn format_region_report(region: &RegionPropertiesResult, unit: &str, scale: f64) -> String {
    format!(
        "Region Properties: area {} {unit}^2, perimeter {} {unit}, centroid ({}) {unit}, \
         moments of inertia Ixx, Iyy, Ixy ({}) {unit}^4, \
         principal moments ({}) {unit}^4 at {} deg",
        rounded(region.area * scale.powi(2)),
        rounded(region.perimeter * scale),
        scaled_csv(&region.centroid, scale, 1),
        scaled_csv(&region.moments_of_inertia, scale, 4),
        scaled_csv(&region.principal_moments, scale, 4),
        rounded(region.rotation_angle.to_degrees()),
    )
}

fn scaled_csv(values: &Option<Vec<f64>>, scale: f64, power: i32) -> String {
    values
        .iter()
        .flatten()
        .map(|v| rounded(v * scale.powi(power)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// At most four decimals, without zeros at the end.
fn rounded(value: f64) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}
