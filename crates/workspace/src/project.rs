// SPDX-License-Identifier: GPL-2.0-only
//! Active `DesignProject` managing workspace root, search paths, templates, and libraries.

use std::path::{Path, PathBuf};

/// Deterministic resolution of a referenced CAD document path against a [`DesignProject`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedReference {
    pub requested: String,
    pub candidates: Vec<PathBuf>,
}

/// Active CAD Design Project defining search roots, templates, and asset library paths.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DesignProject {
    name: String,
    file: Option<PathBuf>,
    root: Option<PathBuf>,
    search_paths: Vec<PathBuf>,
    library_paths: Vec<PathBuf>,
    template_paths: Vec<PathBuf>,
    design_data: Option<PathBuf>,
}

impl DesignProject {
    /// Construct a named design project rooted at `root`.
    pub fn new(name: impl Into<String>, root: impl Into<PathBuf>) -> Self {
        Self {
            name: name.into(),
            root: Some(root.into()),
            ..Self::default()
        }
    }

    /// The `.opj` file of the project; `None` for a project that only this session has.
    ///
    /// ```
    /// assert!(oblikovati_workspace::DesignProject::new("Gears", "/work").file().is_none());
    /// ```
    pub fn file(&self) -> Option<&Path> {
        self.file.as_deref()
    }

    pub(crate) fn set_file(&mut self, file: impl Into<PathBuf>) {
        self.file = Some(file.into());
    }

    /// The folder with the design data of the project.
    ///
    /// ```
    /// assert!(oblikovati_workspace::DesignProject::default().design_data().is_none());
    /// ```
    pub fn design_data(&self) -> Option<&Path> {
        self.design_data.as_deref()
    }

    /// Set the folder with the design data of the project, such as its materials and appearances.
    ///
    /// ```
    /// let mut project = oblikovati_workspace::DesignProject::new("Gears", "/work");
    /// project.set_design_data("/work/design");
    /// assert_eq!(project.design_data(), Some(std::path::Path::new("/work/design")));
    /// ```
    pub fn set_design_data(&mut self, folder: impl Into<PathBuf>) {
        self.design_data = Some(folder.into());
    }

    /// Return the human-readable name of this design project.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return the configured workspace root directory, if any.
    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    /// Set the workspace root directory for resolving relative references.
    pub fn set_root(&mut self, root: impl Into<PathBuf>) {
        self.root = Some(root.into());
    }

    /// Return the ordered list of workspace search paths.
    pub fn search_paths(&self) -> &[PathBuf] {
        &self.search_paths
    }

    /// Append a unique directory to the project search paths.
    pub fn add_search_path(&mut self, path: impl Into<PathBuf>) {
        push_unique(&mut self.search_paths, path.into());
    }

    /// Return the ordered list of read-only library paths.
    pub fn library_paths(&self) -> &[PathBuf] {
        &self.library_paths
    }

    /// Append a unique directory to the project library paths.
    pub fn add_library_path(&mut self, path: impl Into<PathBuf>) {
        push_unique(&mut self.library_paths, path.into());
    }

    /// Return the ordered list of document template search paths.
    pub fn template_paths(&self) -> &[PathBuf] {
        &self.template_paths
    }

    /// Append a unique directory to the project template paths.
    pub fn add_template_path(&mut self, path: impl Into<PathBuf>) {
        push_unique(&mut self.template_paths, path.into());
    }

    /// Build ordered candidate paths for `reference` relative to `referrer_dir`, root, and search paths.
    pub fn resolve_reference(
        &self,
        reference: &str,
        referrer_dir: Option<&Path>,
    ) -> ResolvedReference {
        let mut candidates = Vec::new();
        let rel = Path::new(reference);
        if rel.is_absolute() {
            candidates.push(rel.to_path_buf());
        } else {
            self.collect_relative_candidates(rel, referrer_dir, &mut candidates);
        }
        ResolvedReference {
            requested: reference.to_owned(),
            candidates,
        }
    }

    fn collect_relative_candidates(
        &self,
        rel: &Path,
        referrer_dir: Option<&Path>,
        out: &mut Vec<PathBuf>,
    ) {
        if let Some(dir) = referrer_dir {
            push_unique(out, dir.join(rel));
        }
        if let Some(root) = &self.root {
            push_unique(out, root.join(rel));
        }
        for dir in self.search_paths.iter().chain(&self.library_paths) {
            push_unique(out, dir.join(rel));
        }
        push_unique(out, rel.to_path_buf());
    }
}

fn push_unique(list: &mut Vec<PathBuf>, path: PathBuf) {
    if !list.contains(&path) {
        list.push(path);
    }
}
