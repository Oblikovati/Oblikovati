// SPDX-License-Identifier: GPL-2.0-only
//! Dimension labels and marks of a sketch, in model space, ready for a projection (#4308).

/// The text of one sketch dimension and the lines that show what it measures.
///
/// ```
/// use oblikovati_command_core::SketchDimensionLabel;
/// let label = SketchDimensionLabel { text: "40".into(), unit: "mm".into(), ..Default::default() };
/// assert!(!label.driven);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchDimensionLabel {
    pub sketch: u64,
    pub constraint: u64,
    pub at: [f64; 3],
    /// The user put the text at `at`, thus a view must not move it away from other labels.
    pub placed: bool,
    /// The ends of the measurement line, when the dimension has one.
    pub line: Option<[[f64; 3]; 2]>,
    /// The points between the ends of a curved line, as for an angle; empty for a straight one.
    pub bend: Vec<[f64; 3]>,
    /// The measured points for the two ends of `line`.
    pub witnesses: Option<[[f64; 3]; 2]>,
    pub text: String,
    pub unit: String,
    /// A basic dimension has a frame around its text.
    pub basic_box: bool,
    /// A driven dimension only measures.
    pub driven: bool,
    /// Name and source text of the parameter; an editor starts with them.
    pub parameter: String,
    pub expression: String,
}

/// One item that a window writes or draws near sketch geometry.
///
/// ```
/// use oblikovati_command_core::SketchAnnotation;
/// let mark = SketchAnnotation::Relation {
///     sketch: 1, constraint: 4, at: [0.; 3], text: "H", related: vec![3], shown: true,
/// };
/// assert!(matches!(mark, SketchAnnotation::Relation { text: "H", .. }));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum SketchAnnotation {
    Dimension(Box<SketchDimensionLabel>),
    /// The mark of a geometric relation. `shown` is the state that the sketch stores; a window can
    /// also show a mark because a related entity is selected.
    Relation {
        sketch: u64,
        constraint: u64,
        at: [f64; 3],
        text: &'static str,
        related: Vec<u64>,
        shown: bool,
    },
    /// The directions in which an entity can still move, as points near `at`.
    Freedom {
        sketch: u64,
        at: [f64; 3],
        tips: Vec<[f64; 3]>,
        rotation: bool,
    },
    /// An item that cannot be shown, with its reason.
    Declined {
        sketch: u64,
        cause: String,
    },
}
