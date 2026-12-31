// SPDX-License-Identifier: GPL-2.0-only
//! The files of the linked images (#4430): show a file that another program changed, and ask for a
//! file that is not at its place.

use super::DesktopRuntime;
use oblikovati_gui::{GuiMissingImage, GuiSketchImageAction as Ask};
use oblikovati_workspace::DocumentFiles;
use std::{
    collections::{BTreeSet, VecDeque},
    path::Path,
};

/// The missing files of the active document. The first one is in the window.
#[derive(Default)]
pub(super) struct ImageLinkSession {
    /// The user answers one time for each opened document.
    known: BTreeSet<u64>,
    document: u64,
    missing: VecDeque<String>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Another program can change the files while its window has the keys.
    pub(super) fn follow_image_files(&mut self) {
        let changed = self.workspace.follow_picture_files();
        let shown = changed.map_err(|cause| cause.to_string());
        let shown = shown.and_then(|changed| match changed {
            true => self.show_accepted_scene(),
            false => Ok(()),
        });
        if let Err(cause) = shown {
            self.status_message = cause;
        }
    }

    /// Look for the files one time after a document opens.
    pub(super) fn find_missing_images(&mut self) -> Result<(), String> {
        let Some(document) = self.active_document_number() else {
            return Ok(());
        };
        if !self.frame.image_links.known.insert(document) {
            return Ok(());
        }
        let missing = self.workspace.missing_pictures();
        let missing = missing.map_err(|cause| cause.to_string())?;
        if !missing.is_empty() {
            self.frame.image_links.document = document;
            self.frame.image_links.missing = missing.into();
        }
        Ok(())
    }

    /// The window waits while the user works in a different document.
    pub(super) fn missing_image(&self) -> Option<GuiMissingImage> {
        let links = &self.frame.image_links;
        let file = links.missing.front()?.clone();
        let is_active = self.active_document_number() == Some(links.document);
        is_active.then(|| GuiMissingImage {
            file,
            document: self.missing_image_owner(),
        })
    }

    /// The file of the document, or its name before the first save.
    fn missing_image_owner(&self) -> String {
        let document = self.workspace.active_document();
        let owner = document.map(|open| match open.path() {
            Some(path) => path.to_string_lossy().into_owned(),
            None => open.display_name().to_owned(),
        });
        owner.unwrap_or_default()
    }

    /// Skip keeps the picture that the document has. A refused file keeps the window.
    pub(super) fn resolve_image_link(&mut self, asked: &Ask) -> Result<(), String> {
        if let Ask::ResolveLink(path) = asked {
            let missing = self.frame.image_links.missing.front().cloned();
            let missing = missing.ok_or_else(|| format!("{path:?}: expected a missing image"))?;
            let linked = self.workspace.relink_pictures(&missing, Path::new(path));
            linked.map_err(|cause| cause.to_string())?;
            self.sync_display_from_workspace()?;
        }
        let missing = &mut self.frame.image_links.missing;
        match asked {
            Ask::SkipAllLinks => missing.clear(),
            _ => drop(missing.pop_front()),
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/image_links_tests.rs"]
mod tests;
