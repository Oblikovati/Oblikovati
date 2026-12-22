// SPDX-License-Identifier: GPL-2.0-only
//! Wavefront OBJ encoding through the kernel exchange document.
use super::EncodedShapes;
use martensite_tkbrep::topods::Shape;
use martensite_tkdeobj::rw_obj::RwObjCafWriter;
use martensite_tkernel::{
    message::ProgressRange,
    ncollection::IndexedDataMap,
    standard::{Failure, Handle},
    tcollection::{AsciiString, ExtendedString},
};
use martensite_tklcaf::tdoc_std::TDocStdDocument;
use martensite_tkxcaf::xcaf_doc::XCAFDocDocumentTool;
use std::path::Path;

/// Encode the triangles that `shape` already has. The axes stay as in the model (Z up).
pub(super) fn encode_obj(shape: &Shape) -> Result<EncodedShapes, String> {
    let text = |cause: std::io::Error| format!("OBJ export temporary file: {cause}");
    // The kernel OBJ writer accepts only a path, so the file goes through a private directory.
    let folder = tempfile::tempdir().map_err(text)?;
    let path = folder.path().join("model.obj");
    let document = exchange_document(shape).map_err(|cause| format!("OBJ export: {cause}"))?;
    write_document(&document, &path)?;
    let bytes = std::fs::read(&path).map_err(text)?;
    let lines = bytes.split(|byte| *byte == b'\n');
    Ok(EncodedShapes {
        triangle_count: lines.filter(|line| line.starts_with(b"f ")).count(),
        bytes,
    })
}

fn exchange_document(shape: &Shape) -> Result<Handle<TDocStdDocument>, Failure> {
    let missing = |what| Failure::with_type("Standard_NullObject", what, "");
    let document = TDocStdDocument::new(&ExtendedString::new("BinXCAF"))?;
    let live = document
        .get()
        .ok_or_else(|| missing("expected a new exchange document"))?;
    let tool = XCAFDocDocumentTool::shape_tool(&live.main()?)?;
    let shapes = tool
        .get()
        .ok_or_else(|| missing("expected the shape tool of the document"))?;
    shapes.add_shape(shape, true, true)?;
    Ok(document)
}

fn write_document(document: &Handle<TDocStdDocument>, path: &Path) -> Result<(), String> {
    let name = path
        .to_str()
        .ok_or_else(|| format!("OBJ export path {path:?}: expected UTF-8 text"))?;
    let written = RwObjCafWriter::new(&AsciiString::from(name)).perform(
        document,
        &IndexedDataMap::default(),
        &ProgressRange::default(),
    );
    match written {
        Ok(true) => Ok(()),
        Ok(false) => Err("OBJ export: expected at least one triangle for the bodies".into()),
        Err(cause) => Err(format!("OBJ export: {cause}")),
    }
}
