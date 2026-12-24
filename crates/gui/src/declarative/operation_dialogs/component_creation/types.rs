// SPDX-License-Identifier: GPL-2.0-only
//! What the host and the Create In-Place Component window tell each other (#4433).

use crate::{GuiProjectTemplate, GuiTemplateFolder, GuiTemplateKind};
use oblikovati_api::types::BOMStructure;
use std::path::PathBuf;

/// The window is open while the host gives this state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiComponentCreation {
    /// A new number starts the window again with new values.
    pub request: u64,
    /// The names of the present components and documents; a proposed name is different from them.
    pub taken_names: Vec<String>,
    /// The proposed folder for the file of the component.
    pub location: String,
    /// The value of the plane option when a component was last created in this session.
    pub constrain_to_plane: bool,
    /// Why the host did not accept the last OK.
    pub refusal: Option<String>,
}

/// A template that can make a component: a file of the project, or a built-in one without a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiComponentTemplate {
    pub title: String,
    pub kind: GuiTemplateKind,
    pub folder: GuiTemplateFolder,
    pub path: Option<PathBuf>,
}

impl GuiComponentTemplate {
    /// The folder and the file name of the template.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiComponentTemplate, GuiTemplateFolder, GuiTemplateKind};
    /// let template = GuiComponentTemplate {
    ///     title: "Plate".into(),
    ///     kind: GuiTemplateKind::Part,
    ///     folder: GuiTemplateFolder::Root,
    ///     path: Some("/work/Plate.opd".into()),
    /// };
    /// assert_eq!(template.label(), "Plate.opd");
    /// ```
    pub fn label(&self) -> String {
        let file = self.path.as_ref().and_then(|path| path.file_name());
        let name = file.map_or_else(
            || self.title.clone(),
            |file| file.to_string_lossy().into_owned(),
        );
        match self.folder {
            GuiTemplateFolder::Root => name,
            GuiTemplateFolder::Units(units) => format!("{}/{name}", units.folder()),
        }
    }

    /// Whether the component is a subassembly.
    ///
    /// # Example
    /// ```
    /// let part = oblikovati_gui::GuiComponentTemplate {
    ///     title: "Part".into(),
    ///     kind: oblikovati_gui::GuiTemplateKind::Part,
    ///     folder: oblikovati_gui::GuiTemplateFolder::Root,
    ///     path: None,
    /// };
    /// assert!(!part.is_assembly());
    /// ```
    pub fn is_assembly(&self) -> bool {
        self.kind == GuiTemplateKind::Assembly
    }

    /// Drawings and presentations are not components.
    fn of_file(file: &GuiProjectTemplate) -> Option<Self> {
        matches!(
            file.kind,
            GuiTemplateKind::Part | GuiTemplateKind::SheetMetal | GuiTemplateKind::Assembly
        )
        .then(|| Self {
            title: file.title.clone(),
            kind: file.kind,
            folder: file.folder,
            path: Some(file.path.clone()),
        })
    }

    /// The templates of the project, or the built-in ones when the project has none.
    pub(super) fn offered(files: &[GuiProjectTemplate]) -> Vec<Self> {
        let found: Vec<_> = files.iter().filter_map(Self::of_file).collect();
        if !found.is_empty() {
            return found;
        }
        let built_in = [
            ("Part", GuiTemplateKind::Part),
            ("Sheet Metal Part", GuiTemplateKind::SheetMetal),
            ("Assembly", GuiTemplateKind::Assembly),
        ];
        let template = |(title, kind): (&str, _)| Self {
            title: title.to_owned(),
            kind,
            folder: GuiTemplateFolder::Root,
            path: None,
        };
        built_in.map(template).into()
    }
}

/// Where the new component gets its contents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiComponentSource {
    /// The component has no document; it is only a line in the bill of materials.
    Virtual,
    File {
        template: GuiComponentTemplate,
        /// The folder of the new file; empty when the user saves the component later.
        location: String,
        constrain_to_plane: bool,
    },
}

/// The component that the user asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiNewComponent {
    pub name: String,
    pub structure: BOMStructure,
    pub source: GuiComponentSource,
}

/// How the user leaves the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiComponentCreationAction {
    Create(GuiNewComponent),
    Cancel,
}
