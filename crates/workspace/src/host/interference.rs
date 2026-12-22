// SPDX-License-Identifier: GPL-2.0-only
//! `interference.analyze`: common volumes of the solid bodies of placed assembly occurrences.

use super::{decode_wire_arguments, documents::active_id, encode_wire_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, types::Point, wire::*};
use oblikovati_assembly::{AssemblyOccurrenceRecipe, compose_placements};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{EvaluatedPart, SolidOverlap};
use std::sync::Arc;

const MAX_ASSEMBLY_DEPTH: usize = 128;

/// One top-level occurrence with each of its leaf parts, placed in the frame of the assembly.
struct PlacedOccurrence {
    id: u64,
    parts: Vec<PlacedPart>,
}

struct PlacedPart {
    part: Arc<EvaluatedPart>,
    pose: [f64; 16],
}

pub(super) fn analyze(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AnalyzeInterferenceArgs =
        decode_wire_arguments(METHOD_INTERFERENCE_ANALYZE, request)?;
    let assembly = active_id(ws)?;
    let rows = select_rows(
        ws,
        assembly,
        args.occurrences.as_deref().unwrap_or_default(),
    )?;
    let mut placed = Vec::with_capacity(rows.len());
    for row in &rows {
        placed.push(place_occurrence(ws, assembly, row)?);
    }
    let results = overlapping_pairs(&placed)?;
    encode_wire_reply(&InterferenceResultsResult {
        total_volume: results.iter().map(|found| found.volume).sum(),
        results: Some(results),
    })
}

fn select_rows(
    ws: &WorkspaceState,
    assembly: DocumentId,
    requested: &[u64],
) -> Result<Vec<AssemblyOccurrenceRecipe>, Error> {
    let session = ws.require_assembly(assembly);
    let session = session.map_err(|e| Error(format!("interference.analyze: {e}")))?;
    let all = session.document().occurrences();
    if let Some(id) = requested
        .iter()
        .find(|id| all.iter().all(|row| row.session_id != **id))
    {
        return Err(Error(format!(
            "interference.analyze: occurrence id {id}: expected an occurrence of the active assembly"
        )));
    }
    let wanted = |row: &&AssemblyOccurrenceRecipe| {
        is_visible(row) && (requested.is_empty() || requested.contains(&row.session_id))
    };
    Ok(all.iter().filter(wanted).cloned().collect())
}

fn is_visible(row: &AssemblyOccurrenceRecipe) -> bool {
    !row.suppressed && !row.hidden
}

fn place_occurrence(
    ws: &mut WorkspaceState,
    assembly: DocumentId,
    row: &AssemblyOccurrenceRecipe,
) -> Result<PlacedOccurrence, Error> {
    let mut parts = Vec::new();
    collect_parts(ws, assembly, row, None, 1, &mut parts)?;
    Ok(PlacedOccurrence {
        id: row.session_id,
        parts,
    })
}

fn collect_parts(
    ws: &mut WorkspaceState,
    assembly: DocumentId,
    row: &AssemblyOccurrenceRecipe,
    parent: Option<&[f64; 16]>,
    depth: usize,
    parts: &mut Vec<PlacedPart>,
) -> Result<(), Error> {
    if depth > MAX_ASSEMBLY_DEPTH {
        return Err(Error(format!(
            "occurrence {:?} depth {depth}: expected at most {MAX_ASSEMBLY_DEPTH} levels without a cycle",
            row.name
        )));
    }
    let local = row.placement().map_err(Error)?.cells;
    let pose = parent.map_or(local, |outer| compose_placements(outer, &local));
    // A virtual component has no geometry, so it cannot interfere.
    let Some(reference) = row.component_reference() else {
        return Ok(());
    };
    let source = ws
        .dependencies
        .source_of(assembly, reference)
        .ok_or_else(|| {
            Error(format!(
                "occurrence {:?} component {reference:?}: expected a fully loaded component",
                row.name
            ))
        })?;
    let Some(children) = visible_children(ws, source) else {
        let part = ws.evaluate_part(source).map_err(|e| Error(e.to_string()))?;
        parts.push(PlacedPart { part, pose });
        return Ok(());
    };
    children
        .iter()
        .try_for_each(|child| collect_parts(ws, source, child, Some(&pose), depth + 1, parts))
}

/// Return the visible occurrences of a subassembly, or `None` for a part.
fn visible_children(
    ws: &WorkspaceState,
    source: DocumentId,
) -> Option<Vec<AssemblyOccurrenceRecipe>> {
    let rows = ws.document(source)?.as_assembly()?.document().occurrences();
    Some(rows.iter().filter(|row| is_visible(row)).cloned().collect())
}

fn overlapping_pairs(placed: &[PlacedOccurrence]) -> Result<Vec<InterferenceResultInfo>, Error> {
    let mut results = Vec::new();
    for (index, a) in placed.iter().enumerate() {
        for b in &placed[index + 1..] {
            results.extend(pair_result(a, b)?);
        }
    }
    Ok(results)
}

fn pair_result(
    a: &PlacedOccurrence,
    b: &PlacedOccurrence,
) -> Result<Option<InterferenceResultInfo>, Error> {
    let mut overlaps = Vec::new();
    for (first, second) in a
        .parts
        .iter()
        .flat_map(|p| b.parts.iter().map(move |q| (p, q)))
    {
        let found = first
            .part
            .solid_overlaps(&first.pose, &second.part, &second.pose);
        overlaps.extend(found.map_err(|cause| {
            Error(format!(
                "interference of occurrences {} and {}: {cause}",
                a.id, b.id
            ))
        })?);
    }
    Ok(
        combine(&overlaps).map(|(volume, center)| InterferenceResultInfo {
            occurrence_a: a.id,
            occurrence_b: b.id,
            volume,
            center,
        }),
    )
}

/// Join the overlaps of one pair into the total volume and its volume-weighted centroid.
fn combine(overlaps: &[SolidOverlap]) -> Option<(f64, Point)> {
    let volume: f64 = overlaps.iter().map(|found| found.volume).sum();
    let moment = |axis: usize| -> f64 {
        overlaps
            .iter()
            .map(|found| found.volume * found.centroid[axis])
            .sum()
    };
    (!overlaps.is_empty()).then(|| {
        let center = Point {
            x: moment(0) / volume,
            y: moment(1) / volume,
            z: moment(2) / volume,
        };
        (volume, center)
    })
}
