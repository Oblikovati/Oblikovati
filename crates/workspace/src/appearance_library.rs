// SPDX-License-Identifier: GPL-2.0-only
//! Appearances go from a library into the document, from the document into the project library,
//! and out of the document again (#4429).

use crate::{appearance_editing::canonical_body_reference, workspace::Workspace};
use oblikovati_api::types::ASSET_PROJECT;
use oblikovati_assets::{AppearanceAsset, DocumentAssets};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// Remove an appearance from the active document as one undo step. An appearance in use is
    /// refused, and the refusal names what has it.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.delete_appearance("custom-steel").is_err(), "no document is open");
    /// ```
    pub fn delete_appearance(&mut self, id: &str) -> Result<(), String> {
        let name = self.document_appearance(id)?.info().display_name;
        let users = self.appearance_users(id)?;
        if !users.is_empty() {
            return Err(format!("{name} is in use by {}", users.join(", ")));
        }
        let change = |assets: &mut DocumentAssets| assets.remove_appearance(id);
        self.state.change_appearances("Delete Appearance", change)?;
        if self.appearance_edit().is_some_and(|(open, _)| open == id) {
            self.close_appearance_edit();
        }
        Ok(())
    }

    /// Copy an appearance of the project library or of the supplied library into the active
    /// document as one undo step.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let steel = ws.library_appearances()[0].id.clone();
    /// assert!(ws.add_library_appearance(&steel).is_err(), "no document is open");
    /// ```
    pub fn add_library_appearance(&mut self, id: &str) -> Result<(), String> {
        let known = self.state.preferences();
        let own = known.project_assets.appearances().get(id);
        let found = own.or_else(|| known.builtin_assets.appearances().get(id));
        let found = found
            .ok_or_else(|| format!("appearance {id:?}: expected one of a library"))?
            .clone();
        let change = |assets: &mut DocumentAssets| assets.add_library_appearance(&found);
        self.state.change_appearances("Add Appearance", change)
    }

    /// Copy an appearance of the active document into the library of the project, and write the
    /// library to disk. The library has only the look, not the settings of the editor.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.add_appearance_to_project("custom-steel").is_err(), "no document is open");
    /// ```
    pub fn add_appearance_to_project(&mut self, id: &str) -> Result<(), String> {
        let asset = self.document_appearance(id)?.with_source(ASSET_PROJECT)?;
        let name = asset.info().display_name;
        if self.project().design_data().is_none() {
            return Err(format!(
                "{name}: expected a project with a folder for its design data, got {:?}",
                self.project().name()
            ));
        }
        let library = &self.preferences().project_assets;
        if library.appearances().get(id).is_some() {
            return Err(format!("{name} is already in the project library"));
        }
        let next = library.with_appearance(asset)?;
        self.keep_project_assets(next)
    }

    fn document_appearance(&self, id: &str) -> Result<&AppearanceAsset, String> {
        let assets = self.active_document().and_then(|it| it.assets());
        let found = assets.and_then(|it| it.appearances().get(id));
        found.ok_or_else(|| format!("appearance {id:?}: expected one of the active document"))
    }

    /// The names of what has the appearance in the active document.
    fn appearance_users(&mut self, id: &str) -> Result<Vec<String>, String> {
        let document = self.active_document().ok_or("expected an open document")?;
        let usage = document.assets().map(|it| it.appearance_usage(id));
        let usage = usage.unwrap_or_default();
        let whole = usage.whole.then(|| document.display_name().to_owned());
        let components = self.components_with_appearance(id);
        let bodies = self.bodies_with_appearance(id, usage.bodies)?;
        let faces = (usage.faces > 0).then(|| counted(usage.faces, "face", "faces"));
        let materials = usage.materials.into_iter();
        let materials = materials.map(|name| format!("the material {name}"));
        let users = whole.into_iter().chain(components).chain(bodies);
        Ok(users.chain(faces).chain(materials).collect())
    }

    /// A body of a suppressed feature keeps its appearance, but it has no row with a name.
    fn bodies_with_appearance(&mut self, id: &str, count: usize) -> Result<Vec<String>, String> {
        let part = self.state.active_document_id().filter(|_| count > 0);
        let Some(part) = part else {
            return Ok(Vec::new());
        };
        let rows = self.part_body_rows(part).map_err(|it| it.to_string())?;
        let assets = self.active_document().and_then(|it| it.assets());
        let assigned = &assets.ok_or("expected a document with assets")?.assignments;
        let has_it = |key: &str| {
            let body = canonical_body_reference(key).ok();
            body.and_then(|body| assigned.body_appearance_id(&body)) == Some(id)
        };
        let named = rows.into_iter().filter(|row| has_it(&row.key));
        let mut names: Vec<String> = named.map(|row| row.name).collect();
        let hidden = count.saturating_sub(names.len());
        if hidden > 0 {
            names.push(counted(hidden, "suppressed body", "suppressed bodies"));
        }
        Ok(names)
    }

    fn components_with_appearance(&self, id: &str) -> Vec<String> {
        let assembly = self.active_document().and_then(|it| it.as_assembly());
        let Some(assembly) = assembly.map(|it| it.document()) else {
            return Vec::new();
        };
        let has_it = |component: u64| {
            let own = assembly.occurrence_asset_override(component);
            let own = own.and_then(|it| it.appearance_id.as_deref());
            own == Some(id) || assembly.shown_appearance(component) == Some(id)
        };
        let rows = assembly.occurrences().iter();
        let rows = rows.filter(|row| has_it(row.session_id));
        rows.map(|row| row.name.clone()).collect()
    }
}

fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}
