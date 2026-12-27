// SPDX-License-Identifier: GPL-2.0-only
//! `interference.analyze`: common volumes of the solid bodies of placed assembly occurrences, as
//! the features of the assembly leave them.

use super::{decode_wire_arguments, documents::active_id, encode_wire_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, types::Point, wire::*};
use oblikovati_assembly::{AssemblyOccurrenceRecipe, EvaluatedAssembly};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{EvaluatedPart, SolidOverlap};
use std::sync::Arc;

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
    let evaluated = evaluated_for_interference(ws, assembly)?;
    let placed: Vec<_> = rows
        .iter()
        .map(|r| place_occurrence(&evaluated, r.session_id))
        .collect();
    let results = overlapping_pairs(&placed)?;
    encode_wire_reply(&InterferenceResultsResult {
        total_volume: results.iter().map(|found| found.volume).sum(),
        results: Some(results),
    })
}

fn evaluated_for_interference(
    ws: &mut WorkspaceState,
    assembly: DocumentId,
) -> Result<Arc<EvaluatedAssembly>, Error> {
    let evaluated = super::assembly_features::evaluated(ws, assembly)
        .map_err(|cause| Error(format!("interference.analyze: {cause}")))?;
    if let Some((_, missing)) = evaluated.unresolved_components().first() {
        return Err(Error(format!(
            "interference.analyze: component {missing}: expected a loaded model"
        )));
    }
    Ok(evaluated)
}

fn select_rows(
    ws: &WorkspaceState,
    assembly: DocumentId,
    requested: &[u64],
) -> Result<Vec<AssemblyOccurrenceRecipe>, Error> {
    let session = ws
        .require_assembly(assembly)
        .map_err(|e| Error(format!("interference.analyze: {e}")))?;
    let all = session.document().occurrences();
    ensure_requested_exist(all, requested)?;
    let wanted = |row: &&AssemblyOccurrenceRecipe| {
        is_visible(row) && (requested.is_empty() || requested.contains(&row.session_id))
    };
    Ok(all.iter().filter(wanted).cloned().collect())
}

fn ensure_requested_exist(
    all: &[AssemblyOccurrenceRecipe],
    requested: &[u64],
) -> Result<(), Error> {
    if let Some(id) = requested
        .iter()
        .find(|id| all.iter().all(|r| r.session_id != **id))
    {
        return Err(Error(format!(
            "interference.analyze: occurrence id {id}: expected an occurrence of the active assembly"
        )));
    }
    Ok(())
}

fn is_visible(row: &AssemblyOccurrenceRecipe) -> bool {
    !row.suppressed && !row.hidden
}

fn place_occurrence(evaluated: &EvaluatedAssembly, id: u64) -> PlacedOccurrence {
    let parts = evaluated.occurrences().iter();
    let parts =
        parts.filter(|placed| !placed.hidden && placed.occurrence_path.first() == Some(&id));
    let parts = parts.map(|placed| PlacedPart {
        part: Arc::clone(&placed.part),
        pose: placed.world_transform,
    });
    PlacedOccurrence {
        id,
        parts: parts.collect(),
    }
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
    let overlaps = collect_pair_overlaps(a, b)?;
    Ok(
        combine(&overlaps).map(|(volume, center)| InterferenceResultInfo {
            occurrence_a: a.id,
            occurrence_b: b.id,
            volume,
            center,
        }),
    )
}

fn collect_pair_overlaps(
    a: &PlacedOccurrence,
    b: &PlacedOccurrence,
) -> Result<Vec<SolidOverlap>, Error> {
    let mut overlaps = Vec::new();
    for first in &a.parts {
        for second in &b.parts {
            let found = first
                .part
                .solid_overlaps(&first.pose, &second.part, &second.pose)
                .map_err(|e| overlap_err(a.id, b.id, e))?;
            overlaps.extend(found);
        }
    }
    Ok(overlaps)
}

fn overlap_err(a: u64, b: u64, cause: impl std::fmt::Display) -> Error {
    Error(format!("interference of occurrences {a} and {b}: {cause}"))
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
