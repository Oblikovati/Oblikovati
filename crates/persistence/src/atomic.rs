// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler re-export of `oblikovati-storage` atomic writes (retired in T12).

pub use oblikovati_storage::{
    AtomicFiles, AtomicWriteError, NativeAtomicFiles, NativeStagedFile, StagedFile, create_file,
    replace_file,
};
