// SPDX-License-Identifier: GPL-2.0-only
//! The changes that a user made to a view of a sheet, for example a break or a crop (#4434).

/// The type of a change to a view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetItemKind {
    Break,
    BreakOut,
    Crop,
    Slice,
    Overlay,
    /// A sketch that belongs to the view.
    Sketch,
}

impl SheetItemKind {
    /// The name of the type as the menus show it.
    ///
    /// # Example
    /// ```
    /// assert_eq!(oblikovati_foundation::SheetItemKind::BreakOut.label(), "Break Out");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            Self::Break => "Break",
            Self::BreakOut => "Break Out",
            Self::Crop => "Crop",
            Self::Slice => "Slice",
            Self::Overlay => "Overlay View",
            Self::Sketch => "Sketch",
        }
    }
}

/// One change of a view.
///
/// # Example
/// ```
/// use oblikovati_foundation::{SheetItem, SheetItemKind};
/// let item = SheetItem::new("Front", "Break1", SheetItemKind::Break);
/// assert!(item.marks.is_empty(), "the sheet has not drawn it yet");
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SheetItem {
    /// The view that has the change.
    pub view: String,
    pub name: String,
    pub kind: SheetItemKind,
    /// The sketch that gives the shape of the change; empty without one.
    pub sketch: String,
    /// The lines that show the user where the change is, in sheet millimetres.
    pub marks: Vec<Vec<[f64; 2]>>,
    /// The sheet shows the lines of a crop.
    pub shows_lines: bool,
    /// The sketch has a closed profile, thus it can be the boundary of a crop or of a break-out.
    pub is_closed: bool,
}

/// What two clicks draw in a sketch of a view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetSketchShape {
    /// From the first point to the second point.
    Line,
    /// Around the first point, through the second point.
    Circle,
    /// Between two opposite corners.
    Rectangle,
}

impl SheetItem {
    /// A change without a sketch and without lines.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{SheetItem, SheetItemKind};
    /// assert_eq!(SheetItem::new("Front", "Crop", SheetItemKind::Crop).name, "Crop");
    /// ```
    pub fn new(view: &str, name: &str, kind: SheetItemKind) -> Self {
        Self {
            view: view.to_owned(),
            name: name.to_owned(),
            kind,
            sketch: String::new(),
            marks: Vec::new(),
            shows_lines: false,
            is_closed: false,
        }
    }
}
