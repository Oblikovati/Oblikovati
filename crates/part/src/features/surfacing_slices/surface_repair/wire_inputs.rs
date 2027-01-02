// SPDX-License-Identifier: GPL-2.0-only
//! Read the inputs that only some operations of Edit Mesh have (#4405).
use super::{
    super::source_args::SourceArgs,
    bridge,
    panel::BORDERS,
    reduce::{self, ReduceLimit},
    smooth, subset,
    wire_add::above_zero,
};
use crate::{
    feature::surfacing_feature::{MeshToolInputs, SurfacingMeshKind},
    features::{spec::prelude::*, wire_helpers::wire_err},
    surfacing::mesh::{TriangleMesh, nearest_shell, shell_numbers, weld_duplicate_vertices},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use serde_json::Value;

/// The inputs of the operation `kind` for `mesh`.
pub(super) fn tool_inputs(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    (kind, mesh): (SurfacingMeshKind, &TriangleMesh),
) -> Result<MeshToolInputs, DomainError> {
    let mut inputs = MeshToolInputs::default();
    match kind {
        SurfacingMeshKind::MeshReverse => inputs.shell = shell_of(source, mesh)?,
        SurfacingMeshKind::MeshPatch => inputs = patch_inputs(doc, source)?,
        SurfacingMeshKind::MeshRepair => inputs = repair_inputs(source),
        SurfacingMeshKind::MeshSmooth => inputs.smooth = smooth::limits(doc, source)?,
        SurfacingMeshKind::MeshBridge => inputs = bridge::inputs(source)?,
        SurfacingMeshKind::MeshSubset => inputs = subset::inputs(source)?,
        SurfacingMeshKind::MeshReduce => inputs.percent = percent(doc, source)?,
        _ => {}
    }
    Ok(inputs)
}

fn patch_inputs(doc: &PartDocument, source: SourceArgs<'_>) -> Result<MeshToolInputs, DomainError> {
    Ok(MeshToolInputs {
        tolerance: above_zero(doc, source, ("tolerance", 0.05))?,
        borders: listed_numbers(source, BORDERS)?,
        ..Default::default()
    })
}

/// A list of numbers from 0; an empty one when the request does not have it.
///
/// Example: `let borders = listed_numbers(source, "borders")?;`
pub(in super::super) fn listed_numbers(
    source: SourceArgs<'_>,
    key: &str,
) -> Result<Vec<usize>, DomainError> {
    let Some(given) = source.args.get(key).filter(|it| !it.is_null()) else {
        return Ok(Vec::new());
    };
    serde_json::from_value(given.clone()).map_err(|cause| {
        let label = format!("{} {given}", source.label(key));
        wire_err(label, format!("numbers of 0 or more: {cause}"))
    })
}

/// 0 for a reduction with another limit.
fn percent(doc: &PartDocument, source: SourceArgs<'_>) -> Result<u32, DomainError> {
    Ok(match reduce::limit(doc, source)? {
        ReduceLimit::Percent(percent, _) => percent,
        _ => 0,
    })
}

fn repair_inputs(source: SourceArgs<'_>) -> MeshToolInputs {
    let is_on = |key| source.args.get(key).and_then(Value::as_bool) == Some(true);
    MeshToolInputs {
        only_check: is_on("onlyCheck"),
        unfolds: is_on("checkFolded"),
        finds_crossings: is_on("checkCrossings"),
        ..Default::default()
    }
}

/// The component with a number from 1, or the one that is nearest to the point `near` in cm.
/// Without them, the operation changes all components.
fn shell_of(source: SourceArgs<'_>, mesh: &TriangleMesh) -> Result<Option<usize>, DomainError> {
    let welded = weld_duplicate_vertices(mesh, GEOMETRIC_COINCIDENCE_TOL);
    let welded = welded.map_err(|cause| wire_err(source.label("surface"), cause))?;
    if let Some(at) = source.vector("near")? {
        return Ok(nearest_shell(&welded, at));
    }
    let number = source.count("component", 0)?;
    let count = shell_numbers(&welded)
        .iter()
        .max()
        .map_or(0, |last| last + 1);
    match number <= count {
        true => Ok(number.checked_sub(1)),
        false => Err(wire_err(
            format!("{} {number}", source.label("component")),
            format!("0 for all components, or 1 to {count}"),
        )),
    }
}
