// SPDX-License-Identifier: GPL-2.0-only
//! Whole-file package reader boundary for native and in-memory storage backends.

use std::{io, path::Path};

/// Injected whole-file input; the package codec owns validation after reading.
pub trait PackageFileReader {
    /// Read a snapshot without retaining a file handle. Example: `reader.read(path)?`.
    fn read(&mut self, path: &Path) -> io::Result<Vec<u8>>;
}

/// Native buffered package reads.
pub struct NativePackageReader;

impl PackageFileReader for NativePackageReader {
    fn read(&mut self, path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }
}
