// SPDX-License-Identifier: GPL-2.0-only
//! Schema-agnostic Oblikovati storage layer: atomic file writes, `DocumentFiles`,
//! bounded YAML graph parsing & merge-key guards, Corliss OLE framing, and `RawDocumentPackage`.

mod atomic;
mod binary_text;
mod corliss_framing;
mod document_attributes;
mod document_properties;
mod embedded_file;
mod file_access;
mod named_views;
mod preview_picture;
mod probe;
mod raw_package;
mod reader;
mod saved_camera;
mod stream_file;
mod user_config;
mod view_optics;
mod yaml_graph;
mod yaml_write_guard;

#[cfg(test)]
mod raw_package_tests;
#[cfg(test)]
mod saved_camera_tests;
#[cfg(test)]
mod user_config_tests;

pub use atomic::{
    AtomicFiles, AtomicWriteError, NativeAtomicFiles, StagedFile, create_file, replace_file,
};
pub use binary_text::{decode_base64, decode_raw_url_base64};
pub use corliss_framing::{
    CorlissStreamSummary, StorageError, is_ole_compound_file, probe_corliss_streams,
};
pub use document_properties::{read_document_properties, write_document_properties};
pub use embedded_file::EmbeddedFile;
pub use file_access::{DocumentFiles, MemoryDocumentFiles, NativeDocumentFiles};
pub use preview_picture::{
    MAX_PREVIEW_DIM, SavedPicture, decode_preview_section, encode_preview_section,
    encode_preview_section_png, extract_preview_picture_reader, preview_picture_of_file,
};
pub use probe::{NativeProjectFileProbe, ProjectFileProbe, ProjectLookupError, files_in_folder};
pub use raw_package::{
    DocumentPackageCodec, PackageCodecError, PackageManifest, RawDocumentPackage,
};
pub use reader::{NativePackageReader, PackageFileReader};
pub use saved_camera::{SavedDocumentCamera, write_saved_camera_section};
pub use stream_file::{read_stream_file, write_stream_file};
pub use user_config::user_config_directory;
pub use view_optics::ViewOptics;
pub use yaml_write_guard::reject_ambiguous_merge_keys;
