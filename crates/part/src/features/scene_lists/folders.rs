// SPDX-License-Identifier: GPL-2.0-only
//! `collectionFolders.*`. The checks that only a request needs are here: the window gives no
//! unknown identity.

use super::Reply;
use crate::{
    document::{LayerFolders, PartDocument},
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
};
use oblikovati_api::{
    types::Color,
    wire::{
        CollectionFolder, CollectionFolderResult, CollectionFoldersCreateArgs,
        CollectionFoldersDeleteArgs, CollectionFoldersMoveArgs, CollectionFoldersResult,
        CollectionFoldersSetPropertiesArgs, METHOD_COLLECTION_FOLDERS_CREATE as CREATE,
        METHOD_COLLECTION_FOLDERS_DELETE as DELETE, METHOD_COLLECTION_FOLDERS_MOVE as MOVE,
        METHOD_COLLECTION_FOLDERS_SET_PROPERTIES as SET, OKResult,
    },
};
use oblikovati_foundation::DomainError;

fn one_folder(folders: &LayerFolders, id: &str) -> Reply {
    let folder = folders.get(id).map(CollectionFolder::from);
    let folder = folder.ok_or_else(|| unknown(folders, "id", id))?;
    encode_json(&CollectionFolderResult { folder })
}

fn unknown(folders: &LayerFolders, field: &str, id: &str) -> DomainError {
    let count = folders.iter().count();
    let expected = format!("the identity of one of the {count} folders");
    wire_err(format!("{field} {id:?}"), expected)
}

pub(super) fn list_folders(doc: &PartDocument) -> Reply {
    encode_json(&CollectionFoldersResult {
        folders: Some(doc.layer_folders()),
    })
}

/// Each of `ids` is a layer or a folder of the part, and is there one time.
fn check_rows(doc: &PartDocument, field: &str, ids: &[String]) -> Result<(), DomainError> {
    for (at, id) in ids.iter().enumerate() {
        let is_layer = doc.collections().iter().any(|layer| layer.id == *id);
        if !is_layer && doc.layer_tree().get(id).is_none() {
            let expected = "the identity of a collection or of a folder";
            return Err(wire_err(format!("{field} {id:?}"), expected));
        }
        if ids[..at].contains(id) {
            return Err(wire_err(
                format!("{field} {id:?}"),
                "each identity one time",
            ));
        }
    }
    Ok(())
}

pub(super) fn create_folder(doc: &mut PartDocument, json: &str) -> Reply {
    let args: CollectionFoldersCreateArgs = decode_json(CREATE, json)?;
    let members = args.members.unwrap_or_default();
    check_rows(doc, "members", &members)?;
    let id = doc.change_layer_tree(|folders| folders.create(&args.name, &members))?;
    one_folder(doc.layer_tree(), &id)
}

pub(super) fn delete_folder(doc: &mut PartDocument, json: &str) -> Reply {
    let args: CollectionFoldersDeleteArgs = decode_json(DELETE, json)?;
    if doc.layer_tree().get(&args.id).is_none() {
        return Err(unknown(doc.layer_tree(), "id", &args.id));
    }
    doc.change_layer_tree(|folders| folders.dissolve(&args.id));
    encode_json(&OKResult { ok: true })
}

pub(super) fn move_rows(doc: &mut PartDocument, json: &str) -> Reply {
    let args: CollectionFoldersMoveArgs = decode_json(MOVE, json)?;
    let ids = args.i_ds.unwrap_or_default();
    if ids.is_empty() {
        return Err(wire_err("ids []", "one or more collections or folders"));
    }
    check_rows(doc, "ids", &ids)?;
    check_target(doc.layer_tree(), &args.folder, &ids)?;
    doc.change_layer_tree(|folders| match args.folder.is_empty() {
        true => ids.iter().for_each(|id| folders.take_out(id)),
        false => folders.put_in(&args.folder, &ids),
    });
    list_folders(doc)
}

fn check_target(folders: &LayerFolders, folder: &str, ids: &[String]) -> Result<(), DomainError> {
    if folder.is_empty() {
        return Ok(());
    }
    if folders.get(folder).is_none() {
        return Err(unknown(folders, "folder", folder));
    }
    let is_around = |id: &&String| folders.below(id).iter().any(|it| it == folder);
    match ids.iter().find(is_around) {
        None => Ok(()),
        Some(id) => Err(wire_err(
            format!("folder {folder:?}"),
            format!("a folder that is not {id:?} and not in it"),
        )),
    }
}

pub(super) fn set_folder_properties(doc: &mut PartDocument, json: &str) -> Reply {
    let args: CollectionFoldersSetPropertiesArgs = decode_json(SET, json)?;
    let color = requested_color(args.color.as_deref(), args.clear_color)?;
    doc.change_layer_tree(|folders| {
        if let Some(name) = &args.name {
            folders.rename(&args.id, name)?;
        }
        match color {
            Some(color) => folders.set_color(&args.id, color),
            None => Ok(()),
        }
    })?;
    one_folder(doc.layer_tree(), &args.id)
}

/// The new color, or nothing when it stays. A folder has no opacity.
fn requested_color(
    color: Option<&Color>,
    clear: bool,
) -> Result<Option<Option<[u8; 3]>>, DomainError> {
    match color {
        Some(color) if clear => Err(wire_err(
            format!("clearColor true with color {color:?}"),
            "only one of the two",
        )),
        Some(color) if color.opacity != 1.0 => {
            Err(wire_err(format!("color.opacity {}", color.opacity), "1"))
        }
        Some(color) => Ok(Some(Some([color.r, color.g, color.b]))),
        None => Ok(clear.then_some(None)),
    }
}
