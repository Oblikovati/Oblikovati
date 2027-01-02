// SPDX-License-Identifier: GPL-2.0-only
//! The pieces of a curve `Rail` that a tool divides are `Rail_1`, `Rail_2`, and so on, from the
//! start of the curve to its end (#4405).

use crate::runtime::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::wire::{BodyInfo, BodyRenameArgs, METHOD_BODY_RENAME};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Name the pieces that the `divisions` of each curve left. An item has the name of the curve,
    /// and its features in the order in which they divided it.
    pub(super) fn name_pieces(&mut self, divisions: &[(String, Vec<u64>)]) -> Result<(), String> {
        let bodies = self.listed_bodies()?;
        let named = divisions
            .iter()
            .flat_map(|(name, features)| piece_names(name, features, &bodies));
        for args in named.collect::<Vec<_>>() {
            self.run_request(&WireRequest::new(METHOD_BODY_RENAME, &args)?)?;
        }
        Ok(())
    }
}

/// Each feature divides the first piece of the feature before it, thus the pieces of the last one
/// are at the start of the curve. A closed curve with one opening stays one curve with its name.
fn piece_names(name: &str, features: &[u64], bodies: &[BodyInfo]) -> Vec<BodyRenameArgs> {
    let made_by = |id: &u64| {
        let id = *id;
        bodies.iter().filter(move |body| body.feature_id == id)
    };
    let pieces: Vec<&BodyInfo> = features.iter().rev().flat_map(made_by).collect();
    let is_divided = pieces.len() > 1;
    let numbered = pieces.iter().zip(1..).map(|(piece, number)| {
        let name = match is_divided {
            true => format!("{name}_{number}"),
            false => name.to_owned(),
        };
        BodyRenameArgs {
            body_index: piece.index,
            name,
        }
    });
    numbered.collect()
}

#[cfg(test)]
#[path = "piece_names_tests.rs"]
mod tests;
