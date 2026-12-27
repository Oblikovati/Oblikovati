// SPDX-License-Identifier: GPL-2.0-only
//! The folder for temporary files. `std::env::temp_dir` panics on `wasm32`.

/// `None` in a browser, which has no file system.
pub(crate) fn temporary_folder() -> Option<std::path::PathBuf> {
    #[cfg(not(target_arch = "wasm32"))]
    return Some(std::env::temp_dir());
    #[cfg(target_arch = "wasm32")]
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_native_system_has_a_folder_for_temporary_files() {
        assert_eq!(super::temporary_folder(), Some(std::env::temp_dir()));
    }
}
