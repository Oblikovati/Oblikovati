// SPDX-License-Identifier: GPL-2.0-only
//! Platform per-user configuration directory resolution and fsynced atomic config writes.

use crate::{NativeAtomicFiles, NativeDocumentFiles, replace_file};
use std::path::{Path, PathBuf};

/// Resolve the Oblikovati per-user config directory without filesystem I/O.
///
/// # Example
/// ```
/// use oblikovati_storage::user_config_directory;
/// use std::path::Path;
/// let dir = user_config_directory(None, Some(Path::new("/home/alice")), None, false).unwrap();
/// assert_eq!(dir, Path::new("/home/alice/.oblikovati"));
/// ```
pub fn user_config_directory(
    explicit: Option<&Path>,
    home: Option<&Path>,
    roaming: Option<&Path>,
    windows: bool,
) -> Result<PathBuf, String> {
    if let Some(root) = explicit.filter(|root| !root.as_os_str().is_empty()) {
        return Ok(root.into());
    }
    let (root, suffix, variable) = if windows {
        (roaming, "oblikovati", "APPDATA")
    } else {
        (home, ".oblikovati", "HOME")
    };
    root.filter(|root| !root.as_os_str().is_empty())
        .map(|root| root.join(suffix))
        .ok_or_else(|| {
            format!("user config {variable}={root:?}: expected a nonempty platform directory")
        })
}

impl NativeDocumentFiles {
    /// Resolve a file path inside the Oblikovati per-user config directory without I/O.
    ///
    /// # Example
    /// ```
    /// use oblikovati_storage::NativeDocumentFiles;
    /// use std::path::Path;
    /// let file = NativeDocumentFiles::user_config_file(
    ///     None,
    ///     Some(Path::new("/home/alice")),
    ///     None,
    ///     false,
    ///     "options.yaml",
    /// )
    /// .unwrap();
    /// assert_eq!(file, Path::new("/home/alice/.oblikovati/options.yaml"));
    /// ```
    pub fn user_config_file(
        explicit: Option<&Path>,
        home: Option<&Path>,
        roaming: Option<&Path>,
        windows: bool,
        file_name: &str,
    ) -> Result<PathBuf, String> {
        if file_name.is_empty() {
            return Err("user config file name \"\": expected a nonempty file name".to_owned());
        }
        let dir = user_config_directory(explicit, home, roaming, windows)?;
        Ok(dir.join(file_name))
    }

    /// Create missing parent directories for `path` and atomically replace `path` after `sync_all`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_storage::NativeDocumentFiles;
    /// use std::path::Path;
    /// NativeDocumentFiles::write_atomic_creating_parents(
    ///     Path::new("/tmp/obk/options.yaml"),
    ///     b"prompts: {}\n",
    /// )
    /// .unwrap();
    /// ```
    pub fn write_atomic_creating_parents(path: &Path, bytes: &[u8]) -> Result<(), String> {
        ensure_parent_directory(path)?;
        let mut files = NativeAtomicFiles;
        let result = replace_file(path, bytes, &mut files);
        result.map_err(|err| err.to_string())
    }
}

fn ensure_parent_directory(path: &Path) -> Result<(), String> {
    let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) else {
        return Ok(());
    };
    std::fs::create_dir_all(parent).map_err(|err| {
        format!(
            "parent directory '{}': expected a creatable directory ({err})",
            parent.display()
        )
    })
}
