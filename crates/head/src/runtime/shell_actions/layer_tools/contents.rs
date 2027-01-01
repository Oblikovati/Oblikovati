// SPDX-License-Identifier: GPL-2.0-only
//! The layer commands that change or pick the bodies on the layers (#4405). Each change is one undo
//! step, and a locked layer keeps its bodies.

use super::{
    NO_LAYER, WireRequest,
    folders::LayerFolders,
    names,
    scene_delete::{self, Doomed},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    BodyCollectionInfo, CollectionResult, CollectionsAssignBodiesArgs, CollectionsCreateArgs,
    CollectionsDeleteArgs, CollectionsRenameArgs, METHOD_COLLECTIONS_ASSIGN_BODIES,
    METHOD_COLLECTIONS_CREATE, METHOD_COLLECTIONS_DELETE, METHOD_COLLECTIONS_RENAME,
};
use oblikovati_gui::DELETE_LAYERS_TITLE;
use oblikovati_workspace::DocumentFiles;

const DUPLICATE: &str = "Duplicate Layers and Contents";

/// What Delete Layers Folders and Contents takes away.
struct DoomedLayers {
    /// The selected rows and all that is below them, without the locked layers.
    rows: Vec<String>,
    objects: Doomed,
}

fn deletion(id: &str) -> Result<WireRequest, String> {
    let args = CollectionsDeleteArgs { id: id.into() };
    WireRequest::new(METHOD_COLLECTIONS_DELETE, &args)
}

fn ids_of(layers: &[BodyCollectionInfo]) -> Vec<String> {
    layers.iter().map(|layer| layer.id.clone()).collect()
}

/// The rows that are not in a folder of a different selected row.
fn outermost(chosen: &[String], folders: &LayerFolders) -> Vec<String> {
    let is_inside = |id: &String| {
        let mut others = chosen.iter().filter(|it| *it != id);
        others.any(|other| folders.below(other).contains(id))
    };
    chosen.iter().filter(|id| !is_inside(id)).cloned().collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The selected rows with all that is below the folders.
    fn chosen_with_contents(&mut self) -> Result<Vec<String>, String> {
        let chosen = self.chosen_layer_rows()?;
        if chosen.is_empty() {
            return Err(NO_LAYER.into());
        }
        let folders = self.layer_folders()?;
        let mut rows = Vec::new();
        for id in chosen.iter().flat_map(|id| folders.below(id)) {
            if !rows.contains(&id) {
                rows.push(id);
            }
        }
        Ok(rows)
    }

    /// A hidden body and a body on a locked layer are not picked.
    pub(super) fn pick_layer_objects(&mut self) -> Result<(), String> {
        let rows = self.chosen_with_contents()?;
        let mut layers = self.listed_layers()?;
        layers.retain(|layer| rows.contains(&layer.id) && !layer.reference_lock);
        self.pick_bodies_where(|body| layers.iter().any(|it| scene_delete::has_body(it, body)))
    }

    pub(super) fn delete_unused_layers(&mut self) -> Result<(), String> {
        self.status_message = match self.delete_unused_rows("Delete Unused Layers")? {
            0 => scene_delete::NOTHING.into(),
            count => format!("{count} layers and folders deleted"),
        };
        Ok(())
    }

    /// Delete the layers without a body and the folders without a layer as the undo step `step`.
    /// Returns their number.
    pub(in crate::runtime) fn delete_unused_rows(&mut self, step: &str) -> Result<usize, String> {
        let (layers, bodies) = (self.listed_layers()?, self.listed_bodies()?);
        let unused = scene_delete::empty_layers(layers, &bodies);
        let count = unused.len() + self.unused_layer_folders(&unused)?.len();
        if count > 0 {
            self.in_one_step(step, |rt| rt.delete_layers(&unused, true))?;
        }
        Ok(count)
    }

    /// The folders that have no layer after the deletion of the layers `gone`.
    pub(in crate::runtime) fn unused_layer_folders(
        &mut self,
        gone: &[String],
    ) -> Result<Vec<String>, String> {
        let mut layers = ids_of(&self.listed_layers()?);
        layers.retain(|id| !gone.contains(id));
        Ok(self.layer_folders()?.unused(&layers))
    }

    /// Delete the layers and their places in the folders, and with `folders_too` also the folders
    /// without a layer. The caller opens the undo step.
    pub(in crate::runtime) fn delete_layers(
        &mut self,
        ids: &[String],
        folders_too: bool,
    ) -> Result<(), String> {
        let old = self.layer_folders()?;
        let mut new = old.clone();
        let unused = match folders_too {
            true => self.unused_layer_folders(ids)?,
            false => Vec::new(),
        };
        for id in ids {
            self.request_reply(&deletion(id)?)?;
            new.take_out(id);
        }
        unused.iter().for_each(|id| new.dissolve(id));
        self.write_layer_folders(&old, &new)
    }

    fn doomed_layers(&mut self) -> Result<DoomedLayers, String> {
        let mut rows = self.chosen_with_contents()?;
        let (layers, mut bodies) = (self.listed_layers()?, self.listed_bodies()?);
        let chosen = |layer: &&BodyCollectionInfo| rows.contains(&layer.id);
        let taken: Vec<_> = layers.iter().filter(chosen).collect();
        bodies.retain(|body| {
            taken
                .iter()
                .any(|layer| scene_delete::has_body(layer, body))
        });
        let objects = scene_delete::doomed(&bodies, &layers, &self.feature_order());
        rows.retain(|id| !layers.iter().any(|it| it.id == *id && it.reference_lock));
        Ok(DoomedLayers { rows, objects })
    }

    pub(super) fn ask_delete_layers(&mut self) -> Result<(), String> {
        let doomed = self.doomed_layers()?;
        let (rows, objects) = (doomed.rows.len(), doomed.objects.features.len());
        let text = format!("Delete {rows} layers and folders with {objects} objects?");
        self.ask_deletion(DELETE_LAYERS_TITLE, &text);
        Ok(())
    }

    pub(super) fn delete_chosen_layers(&mut self) -> Result<(), String> {
        let doomed = self.doomed_layers()?;
        self.clear_picked_items()?;
        self.in_one_step(DELETE_LAYERS_TITLE, |rt| rt.delete_doomed_layers(&doomed))?;
        let objects = &doomed.objects;
        self.status_message = scene_delete::report(objects.features.len(), objects.locked);
        Ok(())
    }

    fn delete_doomed_layers(&mut self, doomed: &DoomedLayers) -> Result<(), String> {
        for feature in &doomed.objects.features {
            let request = self.feature_deletion(*feature)?;
            self.request_reply(&request)?;
        }
        let live = ids_of(&self.listed_layers()?);
        let (layers, folders): (Vec<_>, Vec<_>) = doomed
            .rows
            .iter()
            .cloned()
            .partition(|id| live.contains(id));
        self.delete_layers(&layers, false)?;
        let old = self.layer_folders()?;
        let mut new = old.clone();
        // A folder with a locked layer stays.
        let unused = old.unused(&ids_of(&self.listed_layers()?));
        let empty = folders.iter().filter(|id| unused.contains(id));
        empty.for_each(|id| new.dissolve(id));
        self.write_layer_folders(&old, &new)
    }

    pub(super) fn duplicate_layers(&mut self) -> Result<(), String> {
        let chosen = self.chosen_layer_rows()?;
        if chosen.is_empty() {
            return Err(NO_LAYER.into());
        }
        let mut copies = Vec::new();
        self.in_one_step(DUPLICATE, |rt| {
            copies = rt.duplicate_rows(&chosen)?;
            Ok(())
        })?;
        self.status_message = format!("{} layers and folders duplicated", copies.len());
        self.select_layer_rows(copies);
        Ok(())
    }

    /// Each copy goes into the folder of its source.
    fn duplicate_rows(&mut self, chosen: &[String]) -> Result<Vec<String>, String> {
        let old = self.layer_folders()?;
        let mut folders = old.clone();
        let mut copies = Vec::new();
        for id in outermost(chosen, &old) {
            let copy = self.duplicate_row(&id, &mut folders)?;
            if let Some(parent) = old.parent(&id) {
                folders.put_in(&parent, std::slice::from_ref(&copy));
            }
            copies.push(copy);
        }
        self.write_layer_folders(&old, &folders)?;
        Ok(copies)
    }

    /// Copy the layer or the folder `id` with its content. Returns the identity of the copy.
    fn duplicate_row(&mut self, id: &str, folders: &mut LayerFolders) -> Result<String, String> {
        let Some(source) = folders.get(id).cloned() else {
            return self.duplicate_layer(id);
        };
        let mut copies = Vec::new();
        for member in &source.members {
            copies.push(self.duplicate_row(member, folders)?);
        }
        let name = names::copy_name(&source.name, |name| folders.has_name(name));
        let copy = folders.create(&name, &copies);
        if let Some(folder) = folders.get_mut(&copy) {
            folder.color = source.color;
        }
        Ok(copy)
    }

    fn duplicate_layer(&mut self, id: &str) -> Result<String, String> {
        let layers = self.listed_layers()?;
        let layer = layers.iter().find(|layer| layer.id == id);
        let layer = layer.ok_or_else(|| format!("layer {id:?}: expected a layer of the part"))?;
        let bodies = self.copy_bodies(layer)?;
        let args = CollectionsCreateArgs {
            name: names::copy_name(&layer.name, |name| layers.iter().any(|it| it.name == name)),
            visible: Some(Box::new(layer.visible)),
            color: layer.color.clone(),
            reference_lock: layer.reference_lock,
            body_keys: (!bodies.is_empty()).then_some(bodies),
        };
        let reply = self.request_reply(&WireRequest::new(METHOD_COLLECTIONS_CREATE, &args)?)?;
        let made: CollectionResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_COLLECTIONS_CREATE} reply: {cause}"))?;
        Ok(made.collection.id)
    }

    /// Copy the bodies on the layer. The clipboard of the user keeps its objects.
    fn copy_bodies(&mut self, layer: &BodyCollectionInfo) -> Result<Vec<String>, String> {
        let mut bodies = self.listed_bodies()?;
        bodies.retain(|body| scene_delete::has_body(layer, body));
        if bodies.is_empty() {
            return Ok(Vec::new());
        }
        let keys: Vec<String> = bodies.into_iter().map(|body| body.key).collect();
        let pasted = self.paste_copies_of(&keys)?;
        let mut copies = self.listed_bodies()?;
        copies.retain(|body| pasted.contains(&body.feature_id));
        Ok(copies.into_iter().map(|body| body.key).collect())
    }

    /// The identities of the new features.
    fn paste_copies_of(&mut self, keys: &[String]) -> Result<Vec<u64>, String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Duplicate Layers: expected an open part")?;
        let evaluated = self.workspace.evaluate_part(document);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let pasted = self.workspace.edit_part(document, DUPLICATE, |part| {
            let copied = part.copied_objects(&evaluated, keys)?;
            part.paste_objects(&copied)
        });
        let (features, _) = pasted.map_err(|cause| cause.to_string())?;
        Ok(features.into_iter().map(|feature| feature.0).collect())
    }

    pub(super) fn merge_duplicate_layers(&mut self) -> Result<(), String> {
        let layers = self.listed_layers()?;
        let sets = names::duplicates(&layers);
        if sets.is_empty() {
            self.status_message = "No duplicate layers".into();
            return Ok(());
        }
        self.in_one_step("Merge Duplicate Layers", |rt| {
            let mut sets = sets.iter();
            sets.try_for_each(|(name, set)| rt.merge_layers(name, set))
        })?;
        self.status_message = format!("{} sets of duplicate layers merged", sets.len());
        Ok(())
    }

    /// Put all bodies on the first layer of `set`, and give it the name of the original.
    fn merge_layers(&mut self, name: &str, set: &[&BodyCollectionInfo]) -> Result<(), String> {
        let Some((kept, others)) = set.split_first() else {
            return Ok(());
        };
        self.take_bodies(&kept.id, others)?;
        let gone: Vec<String> = others.iter().map(|layer| layer.id.clone()).collect();
        self.delete_layers(&gone, false)?;
        if kept.name == name {
            return Ok(());
        }
        let args = CollectionsRenameArgs {
            id: kept.id.clone(),
            name: name.into(),
        };
        self.request_reply(&WireRequest::new(METHOD_COLLECTIONS_RENAME, &args)?)?;
        Ok(())
    }

    /// Put the bodies of the layers `from` also on the layer `id`.
    fn take_bodies(&mut self, id: &str, from: &[&BodyCollectionInfo]) -> Result<(), String> {
        let keys = from.iter().flat_map(|it| it.body_keys.iter().flatten());
        let keys: Vec<String> = keys.cloned().collect();
        if keys.is_empty() {
            return Ok(());
        }
        let args = CollectionsAssignBodiesArgs {
            id: id.into(),
            body_keys: Some(keys),
            mode: "add".into(),
        };
        self.request_reply(&WireRequest::new(METHOD_COLLECTIONS_ASSIGN_BODIES, &args)?)?;
        Ok(())
    }
}
