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

/// Active selected sketch entity format override shown in the expanded Format panel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchEntityFormatState {
    pub line_type: Option<String>,
    pub line_weight: Option<f64>,
    pub color: Option<[u8; 3]>,
}

/// One entity-format property update dispatched from the expanded Format panel.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSketchEntityFormatPatch {
    LineType(String),
    LineWeight(f64),
    Color(Option<[u8; 3]>),
}
