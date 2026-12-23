// SPDX-License-Identifier: GPL-2.0-only
//! Bytes in memory under a file name, for the kernel readers that take only a name.
//!
//! The kernel asks a process-wide list of file systems for each name. This one answers only the
//! names that it made, thus all other files stay with the file system of the computer.
use martensite_tkernel::{
    osd::{
        FileSystem, InMemoryFileSystem, IosOpenMode, SharedIStream, SharedOStream, SharedStreamBuf,
        add_default_protocol,
    },
    standard::Failure,
    tcollection::AsciiString,
};
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicU64, Ordering},
};

const PREFIX: &str = "oblikovati-embedded-";

#[derive(Default)]
struct NamedBytes(InMemoryFileSystem);

impl FileSystem for NamedBytes {
    fn is_supported_path(&self, url: &AsciiString) -> bool {
        url.as_bytes().starts_with(PREFIX.as_bytes())
    }
    fn is_open_istream(&self, stream: &SharedIStream) -> bool {
        self.0.is_open_istream(stream)
    }
    fn is_open_ostream(&self, stream: &SharedOStream) -> bool {
        self.0.is_open_ostream(stream)
    }
    fn open_stream_buffer(
        &self,
        url: &AsciiString,
        mode: IosOpenMode,
        offset: i64,
        size: Option<&mut i64>,
    ) -> Result<Option<SharedStreamBuf>, Failure> {
        self.0.open_stream_buffer(url, mode, offset, size)
    }
}

fn registered() -> &'static InMemoryFileSystem {
    static FILES: OnceLock<InMemoryFileSystem> = OnceLock::new();
    FILES.get_or_init(|| {
        let files = InMemoryFileSystem::new();
        add_default_protocol(Arc::new(NamedBytes(files.clone())), true);
        files
    })
}

/// Give `read` the name of a file that contains `bytes` until it returns.
/// Example: `with_named_bytes(bytes, |name| RwStl::read_file(&name.into(), &progress))`.
pub(super) fn with_named_bytes<T>(bytes: &[u8], read: impl FnOnce(&str) -> T) -> T {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    // The number keeps two parallel readers apart.
    let name = format!("{PREFIX}{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let held = HeldName(name.as_str().into());
    registered().insert(&held.0, bytes.to_vec());
    read(&name)
}

/// Takes the bytes out also when the reader panics.
struct HeldName(AsciiString);

impl Drop for HeldName {
    fn drop(&mut self) {
        drop(registered().remove(&self.0));
    }
}

#[cfg(test)]
#[path = "named_bytes_tests.rs"]
mod tests;
