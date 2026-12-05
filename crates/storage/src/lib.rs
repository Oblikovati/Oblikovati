// SPDX-License-Identifier: GPL-2.0-only
//! Format-agnostic document storage: atomic file I/O, `DocumentFiles`, Corliss framing,
//! and raw `.opd` envelopes with zero domain recipe schema dependencies.

mod atomic;
mod envelope;
mod files;
mod streams;
mod yaml_guard;

pub use atomic::{
    AtomicFiles, AtomicWriteError, NativeAtomicFiles, NativeStagedFile, StagedFile, create_file,
    replace_file,
};
pub use envelope::{PackageManifest, RawDocumentPackage, StorageError};
pub use files::{DocumentFiles, MemoryDocumentFiles, MemoryStagedFile, NativeDocumentFiles};
#[cfg(not(target_arch = "wasm32"))]
pub use streams::list_corliss_streams;
pub use streams::{is_corliss_container, read_stream_file, write_stream_file};
