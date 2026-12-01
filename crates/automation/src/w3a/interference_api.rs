// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `interference.analyze` (1 method).
use oblikovati_api::{Error, types::Point, wire::*};
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// All `interference.*` wire methods.
pub const INTERFERENCE_METHODS: [&str; 1] = [METHOD_INTERFERENCE_ANALYZE];

pub(super) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if method != METHOD_INTERFERENCE_ANALYZE {
        return Err(Error(format!(
            "interference: unsupported method {method:?}"
        )));
    }
    let args: AnalyzeInterferenceArgs = if request.is_empty() {
        AnalyzeInterferenceArgs::default()
    } else {
        crate::decode(method, request)?
    };
    let doc_id = files
        .workspace()
        .active_document()
        .ok_or_else(|| Error("interference.analyze: no active document".into()))?;
    let snapshot = files
        .workspace()
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let occurrences = snapshot
        .assembly
        .as_ref()
        .ok_or_else(|| Error("interference.analyze: active document is not an assembly".into()))?;
    let requested = args.occurrences.unwrap_or_default();
    let selected: Vec<&AssemblyOccurrenceRecipe> = if requested.is_empty() {
        occurrences
            .iter()
            .filter(|occ| !occ.suppressed && !occ.hidden)
            .collect()
    } else {
        let mut list = Vec::with_capacity(requested.len());
        for id in &requested {
            let occ = occurrences
                .iter()
                .find(|o| o.session_id == *id)
                .ok_or_else(|| {
                    Error(format!("interference.analyze: unknown occurrence id {id}"))
                })?;
            if !occ.suppressed && !occ.hidden {
                list.push(occ);
            }
        }
        list
    };

    let mut results = Vec::new();
    let mut total_volume = 0.0;
    for i in 0..selected.len() {
        let box_a = occurrence_aabb(selected[i]);
        for occ_b in selected.iter().skip(i + 1) {
            let box_b = occurrence_aabb(occ_b);
            if let Some((vol, center)) = aabb_overlap(box_a, box_b) {
                total_volume += vol;
                results.push(InterferenceResultInfo {
                    occurrence_a: selected[i].session_id,
                    occurrence_b: occ_b.session_id,
                    volume: vol,
                    center,
                });
            }
        }
    }
    crate::encode(&InterferenceResultsResult {
        results: Some(results),
        total_volume,
    })
}

fn occurrence_aabb(occ: &AssemblyOccurrenceRecipe) -> ([f64; 3], [f64; 3]) {
    let (tx, ty, tz) = if occ.transform.len() >= 12 {
        (occ.transform[3], occ.transform[7], occ.transform[11])
    } else {
        (0.0, 0.0, 0.0)
    };
    let half = 0.5;
    (
        [tx - half, ty - half, tz - half],
        [tx + half, ty + half, tz + half],
    )
}

fn aabb_overlap(a: ([f64; 3], [f64; 3]), b: ([f64; 3], [f64; 3])) -> Option<(f64, Point)> {
    let min_x = a.0[0].max(b.0[0]);
    let min_y = a.0[1].max(b.0[1]);
    let min_z = a.0[2].max(b.0[2]);
    let max_x = a.1[0].min(b.1[0]);
    let max_y = a.1[1].min(b.1[1]);
    let max_z = a.1[2].min(b.1[2]);
    let dx = max_x - min_x;
    let dy = max_y - min_y;
    let dz = max_z - min_z;
    if dx > 1e-9 && dy > 1e-9 && dz > 1e-9 {
        let volume = dx * dy * dz;
        let center = Point {
            x: 0.5 * (min_x + max_x),
            y: 0.5 * (min_y + max_y),
            z: 0.5 * (min_z + max_z),
        };
        Some((volume, center))
    } else {
        None
    }
}
