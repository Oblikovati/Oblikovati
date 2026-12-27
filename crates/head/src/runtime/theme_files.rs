// SPDX-License-Identifier: GPL-2.0-only
//! The custom themes of the user: one Blender XML file each in `<config_dir>/themes` (#4422).
//!
//! The folder and the file format are those of the Go application, thus its themes stay usable.

use super::{DesktopRuntime, prompt_preferences};
use oblikovati_api::types::THEME_CUSTOM;
use oblikovati_command_core::{ThemeDefinition, ThemeLibrary};
use oblikovati_workspace::{DocumentFiles, NativeDocumentFiles};
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};

const ACTIVE_KEY: &str = "active_theme";

pub(super) struct ThemeFiles {
    options: PathBuf,
    folder: PathBuf,
    /// The file of each saved theme.
    sources: BTreeMap<String, PathBuf>,
}

impl ThemeFiles {
    /// Read the saved themes. A file that is not a usable theme does not hide the other themes;
    /// the list has the reason for each such file.
    fn load(options: &Path) -> Result<(Self, ThemeLibrary, Vec<String>), String> {
        let mut files = Self {
            options: options.into(),
            folder: options.with_file_name("themes"),
            sources: BTreeMap::new(),
        };
        let (customs, refused) = files.read_all()?;
        let active: Option<String> = prompt_preferences::load_section(options, ACTIVE_KEY)?;
        let library = ThemeLibrary::new(customs, &active.unwrap_or_default())?;
        Ok((files, library, refused))
    }

    fn read_all(&mut self) -> Result<(Vec<ThemeDefinition>, Vec<String>), String> {
        let (mut customs, mut refused) = (Vec::new(), Vec::new());
        for path in theme_paths(&self.folder)? {
            match self.read(&path) {
                Ok(theme) => {
                    self.sources.insert(theme.name().into(), path);
                    customs.push(theme);
                }
                Err(cause) => refused.push(format!("theme file '{}': {cause}", path.display())),
            }
        }
        Ok((customs, refused))
    }

    fn read(&self, path: &Path) -> Result<ThemeDefinition, String> {
        let bytes = std::fs::read(path).map_err(|cause| cause.to_string())?;
        // A plain Blender theme has no name in the file.
        let file_name = path.file_stem().unwrap_or_default().to_string_lossy();
        let theme = ThemeDefinition::from_xml(&bytes, &file_name, THEME_CUSTOM)?;
        let name = theme.name();
        if self.sources.contains_key(name) || ["Dark", "Light"].contains(&name) {
            return Err(format!("name {name:?}: expected a name that no theme has"));
        }
        Ok(theme)
    }

    fn save(&mut self, theme: &ThemeDefinition) -> Result<(), String> {
        let path = match self.sources.get(theme.name()) {
            Some(path) => path.clone(),
            None => self.free_path(theme.name()),
        };
        NativeDocumentFiles::write_atomic_creating_parents(&path, &theme.to_xml()?)?;
        self.sources.insert(theme.name().into(), path);
        self.save_active(theme)
    }

    /// The next start selects this theme; a theme without a file cannot come back.
    fn save_active(&self, theme: &ThemeDefinition) -> Result<(), String> {
        let is_custom = theme.kind() == &THEME_CUSTOM;
        if is_custom && !self.sources.contains_key(theme.name()) {
            return Ok(());
        }
        prompt_preferences::save_section(&self.options, ACTIVE_KEY, &theme.name())
    }

    fn remove(&mut self, name: &str) -> Result<(), String> {
        let Some(path) = self.sources.get(name) else {
            return Ok(());
        };
        match std::fs::remove_file(path) {
            Err(cause) if cause.kind() != io::ErrorKind::NotFound => Err(format!(
                "theme file '{}': expected a file that can be deleted ({cause})",
                path.display()
            )),
            _ => {
                self.sources.remove(name);
                Ok(())
            }
        }
    }

    /// Two names can give the same file name, thus a used file name gets a number.
    fn free_path(&self, name: &str) -> PathBuf {
        let base = file_base(name);
        let numbered = (2..).map(|number| format!("{base}-{number}"));
        let names = std::iter::once(base.clone()).chain(numbered);
        let mut paths = names.map(|name| self.folder.join(name + ".xml"));
        paths
            .find(|path| !path.exists())
            .unwrap_or_else(|| self.folder.join("theme.xml"))
    }
}

/// The theme files in a fixed order; no folder means no themes.
fn theme_paths(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let refused = |cause: io::Error| {
        let folder = folder.display();
        format!("theme folder '{folder}': expected a readable folder ({cause})")
    };
    let entries = match std::fs::read_dir(folder) {
        Err(cause) if cause.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries.map_err(refused)?,
    };
    let paths = entries.map(|entry| entry.map(|entry| entry.path()));
    let mut paths: Vec<PathBuf> = paths.collect::<Result<_, _>>().map_err(refused)?;
    paths.retain(|path| path.extension().is_some_and(|kind| kind == "xml"));
    paths.sort();
    Ok(paths)
}

/// Lowercase letters and digits, which each file system accepts.
fn file_base(name: &str) -> String {
    let lower = name.to_lowercase();
    let safe = |sign: char| {
        if sign.is_ascii_alphanumeric() {
            sign
        } else {
            '-'
        }
    };
    let base: String = lower.chars().map(safe).collect();
    match base.trim_matches('-') {
        "" => "theme".into(),
        base => base.into(),
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Use the saved themes and the theme of the last session.
    pub(super) fn load_themes(&mut self, options: &Path) -> Result<(), String> {
        let (files, library, refused) = ThemeFiles::load(options)?;
        self.workspace.preferences_mut().themes = library;
        self.frame.theme_files = Some(files);
        self.frame.theme_revision = None;
        if !refused.is_empty() {
            self.status_message = refused.join("; ");
        }
        Ok(())
    }

    pub(super) fn save_theme(&mut self, name: &str) -> Result<(), String> {
        let Some(files) = &mut self.frame.theme_files else {
            return Err(format!(
                "theme {name:?}: expected a settings folder, got none"
            ));
        };
        let library = &self.workspace.preferences().themes;
        let theme = library.customs().find(|theme| theme.name() == name);
        let theme = theme.ok_or_else(|| format!("theme {name:?}: expected a custom theme"))?;
        files.save(theme)?;
        self.status_message = format!("The theme {name} is saved");
        Ok(())
    }

    /// The file goes first: a theme that stays on the disk must also stay in the list.
    pub(super) fn delete_theme(&mut self, name: &str) -> Result<(), String> {
        if let Some(files) = &mut self.frame.theme_files {
            files.remove(name)?;
        }
        self.workspace.preferences_mut().themes.remove(name)?;
        self.keep_active_theme()
    }

    pub(super) fn keep_active_theme(&self) -> Result<(), String> {
        let active = self.workspace.preferences().themes.active();
        let files = self.frame.theme_files.as_ref();
        files.map_or(Ok(()), |files| files.save_active(active))
    }
}
