// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_gui::GuiDimensionLabelRole;
use oblikovati_model::sketch::SketchPlane;

/// A model-plane annotation; example: project `annotation.position` through its current view.
#[derive(Clone, Debug, PartialEq)]
pub struct HeadDimensionAnnotation {
    pub plane: SketchPlane,
    pub position: [f64; 2],
    /// A distance dimension's measured line in sketch coordinates.
    pub line: Option<[[f64; 2]; 2]>,
    /// Measured endpoints corresponding to the two ends of the dimension line.
    pub witnesses: Option<[[f64; 2]; 2]>,
    pub unit: Option<&'static str>,
    pub text: String,
    pub basic_box: bool,
    pub role: GuiDimensionLabelRole,
    pub edit: Option<oblikovati_gui::GuiDimensionEdit>,
}
/// Local annotation failures retain other labels; example: show `annotations.declines` in command feedback.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeadDimensionAnnotations {
    pub labels: Vec<HeadDimensionAnnotation>,
    pub declines: Vec<String>,
}
