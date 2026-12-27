// SPDX-License-Identifier: GPL-2.0-only
//! What the Copy Components and Mirror Components windows show, and what the user asks for there.

/// The two commands that share the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCopyKind {
    #[default]
    Copy,
    Mirror,
}

impl GuiCopyKind {
    /// The title of the window.
    ///
    /// # Example
    /// `assert_eq!(oblikovati_gui::GuiCopyKind::Mirror.title(), "Mirror Components");`
    pub const fn title(self) -> &'static str {
        match self {
            Self::Copy => "Copy Components",
            Self::Mirror => "Mirror Components",
        }
    }

    /// The File Name rule of a new window.
    ///
    /// # Example
    /// `assert_eq!(oblikovati_gui::GuiCopyKind::Copy.file_rule(), "<Source File Name>_CPY");`
    pub const fn file_rule(self) -> &'static str {
        match self {
            Self::Copy => "<Source File Name>_CPY",
            Self::Mirror => "<Source File Name>_MIR",
        }
    }
}

/// What the command does with one component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCopyStatus {
    #[default]
    NewFile,
    Reuse,
    Exclude,
}

/// The names that a rule can contain, each one between "<" and ">".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiNameToken {
    AssemblyName,
    Year,
    Month,
    Day,
    ProjectName,
    SourceFileName,
    UniqueNumber,
    /// The output file name; only a Display Name rule has it.
    FileName,
}

impl GuiNameToken {
    /// The tokens of the menu of the File Name rule.
    pub const FILE: [Self; 7] = [
        Self::AssemblyName,
        Self::Year,
        Self::Month,
        Self::Day,
        Self::ProjectName,
        Self::SourceFileName,
        Self::UniqueNumber,
    ];

    /// The text of the token in the menu.
    ///
    /// # Example
    /// `assert_eq!(oblikovati_gui::GuiNameToken::Year.label(), "Year");`
    pub const fn label(self) -> &'static str {
        match self {
            Self::AssemblyName => "Assembly Name",
            Self::Year => "Year",
            Self::Month => "Month",
            Self::Day => "Day",
            Self::ProjectName => "Project Name",
            Self::SourceFileName => "Source File Name",
            Self::UniqueNumber => "Unique Number",
            Self::FileName => "File Name",
        }
    }
}

/// The inputs that the user changes in the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCopyDraft {
    /// The File Names stage is open; the Status stage is before it.
    pub names_files: bool,
    pub relationships: bool,
    pub grounded: bool,
    pub shows_more: bool,
    /// A component from a library of the project is used again, and it gets no new file.
    pub reuses_standard: bool,
    /// The preview shows the new, the reused, and the standard components.
    pub previews: [bool; 3],
    pub new_assembly: bool,
    /// A name that exists in the folder gets the next number.
    pub increment: bool,
    pub file_rule: String,
    pub display_rule: String,
    /// The selected row of the Status stage.
    pub row: Option<u64>,
    /// The next click gives the mirror plane and not a component.
    pub picks_plane: bool,
}

impl GuiCopyDraft {
    /// The inputs of a new window.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiCopyDraft, GuiCopyKind};
    /// assert!(GuiCopyDraft::new(GuiCopyKind::Copy, true).grounded);
    /// ```
    pub fn new(kind: GuiCopyKind, grounded: bool) -> Self {
        Self {
            names_files: false,
            relationships: true,
            grounded,
            shows_more: false,
            reuses_standard: true,
            previews: [true; 3],
            new_assembly: false,
            increment: false,
            file_rule: kind.file_rule().into(),
            display_rule: "<File Name>".into(),
            row: None,
            picks_plane: false,
        }
    }
}

/// One selected component.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiCopyComponent {
    pub id: u64,
    pub name: String,
    pub status: GuiCopyStatus,
}

/// One row of the File Names stage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiCopyFile {
    pub source: String,
    pub output: String,
    pub display: String,
    pub location: String,
    pub status: String,
}

/// The window; the host owns all of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCopyWindow {
    pub kind: GuiCopyKind,
    pub draft: GuiCopyDraft,
    pub assembly: String,
    pub components: Vec<GuiCopyComponent>,
    /// The name of the mirror plane; empty before the user selects one.
    pub plane: String,
    pub files: Vec<GuiCopyFile>,
    /// A proposed name exists in the folder, thus Increment has an effect.
    pub can_increment: bool,
    /// Next in the first stage, and OK in the second one.
    pub can_continue: bool,
    /// Why the user cannot continue.
    pub refusal: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiCopyAction {
    Change(Box<GuiCopyDraft>),
    SetStatus(u64, GuiCopyStatus),
    /// An origin plane of the assembly, by its name.
    Plane(&'static str),
    Accept,
    Close,
}
