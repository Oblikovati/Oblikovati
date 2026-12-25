// SPDX-License-Identifier: GPL-2.0-only
//! The parts of the assembly, and the clicks that exclude them.

use super::{PROMPT, SimplifyWindow};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::DocumentFiles;
use std::{collections::BTreeSet, path::PathBuf};

/// One visible part of the assembly, also below a subassembly.
pub(super) struct SourcePart {
    pub(super) path: Vec<u64>,
    pub(super) name: String,
    pub(super) placement: [f64; 16],
    pub(super) file: Option<PathBuf>,
    /// The appearance that the component has in the assembly.
    pub(super) appearance: Option<String>,
}

/// What one click excludes: a part, or a component at the top with all its parts.
pub(super) struct Item {
    pub(super) path: Vec<u64>,
    pub(super) diagonal: f64,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The items of the parts, or of the components at the top.
    pub(super) fn simplify_items(
        &mut self,
        assembly: DocumentId,
        parts: &[SourcePart],
        is_top: bool,
    ) -> Result<Vec<Item>, String> {
        let depth = |part: &SourcePart| if is_top { 1 } else { part.path.len() };
        let paths = parts.iter().map(|part| part.path[..depth(part)].to_vec());
        let paths: BTreeSet<Vec<u64>> = paths.collect();
        let item = |path: Vec<u64>| {
            let inside = parts.iter().map(|part| part.path.as_slice());
            let inside: Vec<_> = inside.filter(|part| part.starts_with(&path)).collect();
            let around = self
                .workspace
                .envelope_around(assembly, &inside, "orthogonalBox");
            let (sizes, _, _) = around.map_err(|cause| cause.to_string())?;
            let diagonal = sizes.iter().map(|size| size * size).sum::<f64>().sqrt();
            Ok(Item { path, diagonal })
        };
        paths.into_iter().map(item).collect()
    }

    pub(super) fn simplify_sources(
        &mut self,
        assembly: DocumentId,
    ) -> Result<Vec<SourcePart>, String> {
        let evaluated = self.workspace.evaluate_assembly(assembly);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let shown = evaluated.occurrences().iter().filter(|it| !it.hidden);
        let parts = shown
            .filter(|it| !it.bodies.is_empty())
            .map(|it| SourcePart {
                path: it.occurrence_path.clone(),
                name: it.name_path.join("/"),
                placement: it.world_transform,
                file: self.workspace.component_file(assembly, &it.occurrence_path),
                appearance: self.workspace.component_appearance(it.occurrence_path[0]),
            });
        let parts: Vec<_> = parts.collect();
        match parts.is_empty() {
            true => {
                Err("Simplify: expected an assembly with a visible solid part, got none".into())
            }
            false => Ok(parts),
        }
    }

    /// A click excludes the part in front. Where all parts are excluded already, a click takes the
    /// first one back, because the user cannot see it.
    pub(in crate::runtime) fn pick_simplify_item(&mut self, position: [i32; 2]) {
        let picked = self.simplify_path_at(position);
        let done = picked.and_then(|path| match path {
            Some(path) => self.toggle_simplify_path(&path),
            None => Ok(()),
        });
        if let Err(reason) = done {
            self.status_message = reason;
        }
    }

    fn simplify_path_at(&mut self, position: [i32; 2]) -> Result<Option<Vec<u64>>, String> {
        if let Some(face) = self.item_at(SelectorKind::Face, position)? {
            return component_path(&face).map(Some);
        }
        let Some(window) = &self.frame.simplify else {
            return Ok(None);
        };
        let (assembly, veiled) = (window.assembly, window.veiled());
        let _ = self.workspace.veil_components(assembly, BTreeSet::new());
        let found = self.item_at(SelectorKind::Face, position);
        let _ = self.workspace.veil_components(assembly, veiled);
        found?.map(|face| component_path(&face)).transpose()
    }

    /// A browser row stands for a component, thus all items below it change.
    pub(in crate::runtime) fn offer_simplify_item(&mut self, item: &str) -> Result<(), String> {
        self.toggle_simplify_path(&component_path(item)?)
    }

    fn toggle_simplify_path(&mut self, path: &[u64]) -> Result<(), String> {
        let Some(window) = &mut self.frame.simplify else {
            return Ok(());
        };
        window.toggle(path);
        let excluded = window.excluded().count();
        let included = window.items.len() - excluded;
        self.status_message = format!("{PROMPT}. {excluded} parts excluded. {included} included.");
        self.solve_simplify()
    }
}

impl SimplifyWindow {
    fn toggle(&mut self, path: &[u64]) {
        let is_meant =
            |item: &&super::Item| item.path.starts_with(path) || path.starts_with(&item.path);
        let meant = self.items.iter().filter(is_meant);
        let changes: Vec<_> = meant
            .map(|item| (item.path.clone(), !self.is_excluded(item)))
            .collect();
        self.picked.extend(changes);
    }
}

/// The identities in an item, for example 1 and 2 of "occurrence/1/2/face:0a".
fn component_path(item: &str) -> Result<Vec<u64>, String> {
    let steps = item
        .strip_prefix("occurrence/")
        .unwrap_or_default()
        .split('/');
    let path: Vec<u64> = steps.map_while(|step| step.parse().ok()).collect();
    match path.is_empty() {
        true => Err(format!("Simplify: {item:?}: expected a component")),
        false => Ok(path),
    }
}
