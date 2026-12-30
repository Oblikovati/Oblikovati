// SPDX-License-Identifier: GPL-2.0-only
//! Crease Edges and Uncrease Edges of a freeform body (#4405).
use super::{cage_edges_list, parse_ref_tail_index};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    CreaseFreeformEdgesArgs, FreeformGetCageResult, METHOD_FREEFORM_CREASE_EDGES,
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_freeform_crease(&mut self, sharpness: f64) -> Result<String, String> {
        let (id, cage) = self.picked_cage()?;
        let edges = selected_cage_edges(&self.frame.pending_freeform_refs, &cage)?;
        self.set_crease(id, edges, sharpness)?;
        Ok(format!("Creased edges on freeform feature {id}"))
    }

    /// An edge without a crease stays as it is, and the message tells how many there are.
    pub(super) fn commit_freeform_uncrease(&mut self) -> Result<String, String> {
        let (id, cage) = self.picked_cage()?;
        let edges = selected_cage_edges(&self.frame.pending_freeform_refs, &cage)?;
        let (creased, smooth): (Vec<_>, Vec<_>) =
            edges.into_iter().partition(|edge| is_creased(&cage, *edge));
        let count = creased.len();
        if count > 0 {
            self.set_crease(id, creased, 0.0)?;
        }
        let skipped = match smooth.len() {
            0 => String::new(),
            smooth => format!("; {smooth} skipped without a crease"),
        };
        Ok(format!(
            "Uncreased {count} edges on freeform feature {id}{skipped}"
        ))
    }

    fn picked_cage(&mut self) -> Result<(u64, FreeformGetCageResult), String> {
        let id = self.resolve_freeform_feature_id()?;
        Ok((id, self.query_freeform_cage(id)?))
    }

    fn set_crease(&mut self, id: u64, edges: Vec<[i64; 2]>, sharpness: f64) -> Result<(), String> {
        let args = CreaseFreeformEdgesArgs {
            id,
            edges: Some(edges),
            sharpness,
        };
        self.call_freeform_wire(METHOD_FREEFORM_CREASE_EDGES, &args)
            .map(drop)
    }
}

fn is_creased(cage: &FreeformGetCageResult, [a, b]: [i64; 2]) -> bool {
    let mut creased = cage.creased_edges.iter().flatten();
    creased.any(|edge| [edge.a.min(edge.b), edge.a.max(edge.b)] == [a, b] && edge.sharpness > 0.0)
}

fn selected_cage_edges(
    refs: &[String],
    cage: &FreeformGetCageResult,
) -> Result<Vec<[i64; 2]>, String> {
    let all = cage_edges_list(cage);
    let mut picked = Vec::new();
    for item in refs {
        if let Some(idx) = parse_ref_tail_index(item, "/edge/") {
            let pair = all
                .get(idx)
                .copied()
                .ok_or_else(|| format!("Freeform edge index {idx} out of range"))?;
            picked.push(pair);
        }
    }
    if picked.is_empty() {
        return Err("Select at least one freeform cage edge".into());
    }
    Ok(picked)
}

#[cfg(test)]
#[path = "crease_tests.rs"]
mod tests;
