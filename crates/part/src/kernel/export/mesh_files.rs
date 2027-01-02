// SPDX-License-Identifier: GPL-2.0-only
//! OBJ, PLY, 3MF, and glTF 2.0 files from the triangles of an exchange document. OBJ, PLY, and
//! 3MF keep the model axes (Z up, mm); glTF 2.0 converts to meters and Y up per the specification.
//! The writers use memory, thus the browser has the same formats as the desktop.
use martensite_tkde3mf::rw_3mf::Rw3mfCafWriter;
use martensite_tkdegltf::rw_gltf::RwGltfCafWriter;
use martensite_tkdeobj::rw_obj::RwObjCafWriter;
use martensite_tkdeply::rw_ply::RwPlyCafWriter;
use martensite_tkernel::{
    message::ProgressRange,
    ncollection::IndexedDataMap,
    osd::{FileSystemHandle, InMemoryFileSystem},
    standard::{Failure, Handle},
    tcollection::AsciiString,
};
use martensite_tklcaf::tdoc_std::TDocStdDocument;
use std::sync::Arc;

type Document = Handle<TDocStdDocument>;

pub(super) fn encode_obj(document: &Document) -> Result<Vec<u8>, String> {
    in_memory("OBJ", |name, files| {
        let mut writer = RwObjCafWriter::new(name);
        writer.set_file_system(files);
        let information = IndexedDataMap::default();
        writer.perform(document, &information, &ProgressRange::default())
    })
}

pub(super) fn encode_ply(document: &Document) -> Result<Vec<u8>, String> {
    in_memory("PLY", |name, files| {
        let mut writer = RwPlyCafWriter::new(name);
        writer.set_file_system(files);
        // The model gives no colors, and the writer would make each point white.
        writer.set_colors(false);
        let information = IndexedDataMap::default();
        writer.perform(document, &information, &ProgressRange::default())
    })
}

pub(super) fn encode_3mf(document: &Document) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let information = IndexedDataMap::default();
    let progress = ProgressRange::default();
    let written = Rw3mfCafWriter::new().write_stream(&mut bytes, document, &information, &progress);
    require_triangles("3MF", written)?;
    Ok(bytes)
}

pub(super) fn encode_gltf(document: &Document, binary: bool) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let information = IndexedDataMap::default();
    let progress = ProgressRange::default();
    let writer = RwGltfCafWriter::new(binary);
    let written = writer.write_stream(&mut bytes, document, &information, &progress);
    require_triangles(if binary { "GLB" } else { "glTF" }, written)?;
    Ok(bytes)
}

/// The kernel writers of these formats accept only a file name.
fn in_memory(
    format: &str,
    write: impl FnOnce(&AsciiString, &FileSystemHandle) -> Result<bool, Failure>,
) -> Result<Vec<u8>, String> {
    let files = InMemoryFileSystem::new();
    let name = AsciiString::from("model");
    let handle: FileSystemHandle = Arc::new(files.clone());
    require_triangles(format, write(&name, &handle))?;
    files
        .remove(&name)
        .ok_or_else(|| format!("{format} export: expected the file that the writer made"))
}

fn require_triangles(format: &str, written: Result<bool, Failure>) -> Result<(), String> {
    match written {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!(
            "{format} export: expected at least one triangle for the bodies"
        )),
        Err(cause) => Err(format!("{format} export: {cause}")),
    }
}
