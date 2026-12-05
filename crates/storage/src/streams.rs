// SPDX-License-Identifier: GPL-2.0-only
//! Standalone named stream files and Corliss compound-document stream framing.

use crate::{atomic::replace_file, envelope::RawDocumentPackage, files::DocumentFiles};
use std::{io, path::Path};

/// Read owned bytes from a named stream inside an `.opd` or manifest-free YAML container.
pub fn read_stream_file<F: DocumentFiles>(
    path: &Path,
    stream: &str,
    files: &mut F,
) -> io::Result<Vec<u8>> {
    let encoded = files.read_bytes(path)?;
    let package = decode_stream_container(path, &encoded)?;
    package.streams().get(stream).cloned().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("stream {stream:?} in {path:?}: expected an existing named stream"),
        )
    })
}

/// Atomically replace one named stream while preserving every unrelated section and stream.
pub fn write_stream_file<F: DocumentFiles>(
    path: &Path,
    stream: &str,
    bytes: &[u8],
    files: &mut F,
) -> io::Result<()> {
    let package = match files.read_bytes(path) {
        Ok(encoded) => decode_stream_container(path, &encoded)?,
        Err(err) if err.kind() == io::ErrorKind::NotFound => RawDocumentPackage::empty_container(),
        Err(err) => return Err(err),
    };
    let encoded = package
        .with_stream(stream, bytes)
        .encode()
        .map_err(|err| io::Error::other(format!("package {path:?}: {err}")))?;
    replace_file(path, &encoded, files).map_err(io::Error::other)
}

fn decode_stream_container(path: &Path, encoded: &[u8]) -> io::Result<RawDocumentPackage> {
    RawDocumentPackage::decode(encoded).map_err(|err| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("package {path:?}: expected a valid raw container: {err}"),
        )
    })
}

/// Detect whether raw bytes begin with an OLE/CFB compound document header supported by Corliss.
pub fn is_corliss_container(bytes: &[u8]) -> bool {
    const CFB_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    bytes.starts_with(&CFB_MAGIC)
}

/// List top-level and nested stream paths inside a Corliss OLE/CFB compound container.
#[cfg(not(target_arch = "wasm32"))]
pub fn list_corliss_streams(bytes: &[u8]) -> Result<Vec<String>, crate::envelope::StorageError> {
    let container = corliss::Container::from_bytes(bytes)
        .map_err(|e| crate::envelope::StorageError::codec("corliss", format!("{e}")))?;
    let mut paths = Vec::new();
    for (path, entry) in container.entries() {
        if matches!(entry, corliss::container::ContainerEntry::Stream { .. }) {
            paths.push(path.clone());
        }
    }
    paths.sort();
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::MemoryDocumentFiles;

    #[test]
    fn standalone_stream_file_creates_updates_and_preserves_siblings() {
        let mut files = MemoryDocumentFiles::new();
        let path = Path::new("/mem/addin.opd");
        write_stream_file(path, "addin/a", &[1, 2], &mut files).unwrap();
        write_stream_file(path, "addin/b", &[3, 4], &mut files).unwrap();
        assert_eq!(
            read_stream_file(path, "addin/a", &mut files).unwrap(),
            vec![1, 2]
        );
        assert_eq!(
            read_stream_file(path, "addin/b", &mut files).unwrap(),
            vec![3, 4]
        );
        assert!(read_stream_file(path, "addin/missing", &mut files).is_err());

        assert!(is_corliss_container(&[
            0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1, 0
        ]));
        assert!(!is_corliss_container(b"schemaVersion: 3\n"));
        #[cfg(not(target_arch = "wasm32"))]
        assert!(list_corliss_streams(b"not-a-cfb").is_err());
    }
}
