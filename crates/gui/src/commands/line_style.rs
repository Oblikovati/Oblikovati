// SPDX-License-Identifier: GPL-2.0-only
/// How a sketch's lines are drawn; a part left unset draws as the application's default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchLineStyle {
    pub color: Option<[u8; 3]>,
    pub line_type: Option<String>,
    /// In millimeters.
    pub weight: Option<f32>,
    pub scale: Option<f32>,
}

/// The style of selected curves of a 3D sketch, or of points and curves of a 2D sketch (#4430). A part that varies stays as it is in each
/// curve.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSpatialCurveStyle {
    pub curves: Vec<oblikovati_foundation::SketchLocalEntityId>,
    pub style: GuiSketchLineStyle,
    pub varies: GuiStyleVaries,
}

/// The parts of a style that are different in the selected lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiStyleVaries {
    pub color: bool,
    pub line_type: bool,
    pub weight: bool,
}
