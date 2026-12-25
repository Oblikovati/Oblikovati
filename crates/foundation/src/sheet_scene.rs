// SPDX-License-Identifier: GPL-2.0-only
//! What a drawing sheet shows, in sheet millimetres with the origin at the lower left corner.
//!
//! The drawing crate makes the scene and the user interface paints it. They do not depend on each
//! other, thus the types of the scene are here (#4399).

use crate::{Defect, PlanarCurve, SheetItem};

/// The type of a line or of a text on a sheet; the reader chooses the colour and the line type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SheetInk {
    Border,
    Visible,
    Hidden,
    /// Hatching, break symbols, and outlines of a view.
    Symbol,
    Sketch,
    /// The curves of an overlay, on a layer of their own.
    Overlay,
    Annotation,
    Dimension,
    /// What the user selected, and what the open panel uses.
    Selected,
    /// A dimension that lost its edge of the model: it shows its last known value.
    Lost,
}

/// One line of text on a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetText {
    pub ink: SheetInk,
    pub text: String,
    /// The middle of the text when `centred`, or else its lower left corner.
    pub position_mm: [f64; 2],
    pub height_mm: f64,
    pub centred: bool,
    /// The part of its width that a text that is not centred goes to the left: 1 puts its end at
    /// the position.
    pub shift: f64,
    /// The pieces of `text` that are not upright: how many bytes each piece has, if it is bold,
    /// and if it is italic. An empty list is a text without pieces.
    pub styles: Vec<(usize, bool, bool)>,
    /// The turn of the text around its position; 90 reads downward.
    pub clockwise_deg: f64,
    /// The name of the item of the sheet that the text is a part of; empty when the user cannot
    /// select it.
    pub item: String,
}

/// All that a sheet shows now, prepared for the display.
///
/// # Example
/// ```
/// use oblikovati_foundation::{SheetInk, SheetScene};
/// let mut scene = SheetScene::empty("Sheet:1", [420.0, 297.0]);
/// scene.strokes.push((SheetInk::Visible, vec![[10.0, 10.0], [50.0, 10.0]]));
/// assert_eq!(scene.size_mm, [420.0, 297.0]);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SheetScene {
    pub sheet: String,
    pub size_mm: [f64; 2],
    /// The revision of the sheet; empty for a sheet without one.
    pub revision: String,
    /// The surfaces of the shaded views, the farthest first: a brightness from 0 to 1, and the
    /// corners of a convex polygon. The lines are in front of them.
    pub fills: Vec<(f32, Vec<[f64; 2]>)>,
    /// Lines through points.
    pub strokes: Vec<(SheetInk, Vec<[f64; 2]>)>,
    pub texts: Vec<SheetText>,
    /// The name of each view with the lower left and the upper right corner of its curves.
    pub views: Vec<(String, [[f64; 2]; 2])>,
    /// The exact curves of the views that a user can pick, each with the index of its view.
    pub curves: Vec<(usize, PlanarCurve)>,
    /// The position of the text of each dimension with its name, thus a user can open it.
    pub dimensions: Vec<(String, [f64; 2])>,
    /// The changes of the views, for example the breaks.
    pub items: Vec<SheetItem>,
    /// What the sheet cannot show, each with its reason.
    pub defects: Vec<Defect>,
}

impl SheetScene {
    /// A sheet of the given size that shows nothing.
    ///
    /// # Example
    /// ```
    /// let scene = oblikovati_foundation::SheetScene::empty("Sheet:1", [210.0, 297.0]);
    /// assert!(scene.strokes.is_empty() && scene.texts.is_empty());
    /// ```
    pub fn empty(sheet: impl Into<String>, size_mm: [f64; 2]) -> Self {
        Self {
            sheet: sheet.into(),
            size_mm,
            revision: String::new(),
            fills: Vec::new(),
            strokes: Vec::new(),
            texts: Vec::new(),
            views: Vec::new(),
            curves: Vec::new(),
            dimensions: Vec::new(),
            items: Vec::new(),
            defects: Vec::new(),
        }
    }
}
