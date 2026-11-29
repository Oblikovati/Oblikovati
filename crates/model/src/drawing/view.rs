// SPDX-License-Identifier: GPL-2.0-only
use super::{DrawingError, spelling, validation::require_label};
use oblikovati_api::types::{
    BASE_VIEW_BACK, BASE_VIEW_BOTTOM, BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_LEFT,
    BASE_VIEW_RIGHT, BASE_VIEW_TOP, BaseViewOrientation, DRAFTING_ANSI, DRAWING_VIEW_AUXILIARY,
    DRAWING_VIEW_BASE, DRAWING_VIEW_PROJECTED, DraftingStandard, DrawingViewStyle, DrawingViewType,
    FROM_BASE_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE,
};
use serde::{Deserialize, Serialize};

/// Orthographic projection direction relative to a parent base view on the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectedDirection {
    Above,
    Below,
    Left,
    Right,
}
impl ProjectedDirection {
    /// Parse a canonical direction name; example: `ProjectedDirection::parse("below")`.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "above" => Some(Self::Above),
            "below" => Some(Self::Below),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
    /// Infer the dominant projection direction from a base center to a child center in sheet mm.
    pub fn from_offset(base: [f64; 2], child: [f64; 2]) -> Self {
        let dx = child[0] - base[0];
        let dy = child[1] - base[1];
        if dy.abs() >= dx.abs() {
            if dy < 0. { Self::Below } else { Self::Above }
        } else if dx < 0. {
            Self::Left
        } else {
            Self::Right
        }
    }
}

/// Compute the orthographic orientation of a projected child view from its base view.
pub fn projected_orientation(
    base: BaseViewOrientation,
    direction: ProjectedDirection,
    standard: DraftingStandard,
) -> BaseViewOrientation {
    let third_angle = standard == DRAFTING_ANSI;
    let effective = if third_angle {
        direction
    } else {
        match direction {
            ProjectedDirection::Above => ProjectedDirection::Below,
            ProjectedDirection::Below => ProjectedDirection::Above,
            ProjectedDirection::Left => ProjectedDirection::Right,
            ProjectedDirection::Right => ProjectedDirection::Left,
        }
    };
    match (base, effective) {
        (BASE_VIEW_FRONT, ProjectedDirection::Above) => BASE_VIEW_TOP,
        (BASE_VIEW_FRONT, ProjectedDirection::Below) => BASE_VIEW_BOTTOM,
        (BASE_VIEW_FRONT, ProjectedDirection::Left) => BASE_VIEW_LEFT,
        (BASE_VIEW_FRONT, ProjectedDirection::Right) => BASE_VIEW_RIGHT,
        (BASE_VIEW_BACK, ProjectedDirection::Above) => BASE_VIEW_TOP,
        (BASE_VIEW_BACK, ProjectedDirection::Below) => BASE_VIEW_BOTTOM,
        (BASE_VIEW_BACK, ProjectedDirection::Left) => BASE_VIEW_RIGHT,
        (BASE_VIEW_BACK, ProjectedDirection::Right) => BASE_VIEW_LEFT,
        (BASE_VIEW_TOP, ProjectedDirection::Above) => BASE_VIEW_BACK,
        (BASE_VIEW_TOP, ProjectedDirection::Below) => BASE_VIEW_FRONT,
        (BASE_VIEW_TOP, ProjectedDirection::Left) => BASE_VIEW_LEFT,
        (BASE_VIEW_TOP, ProjectedDirection::Right) => BASE_VIEW_RIGHT,
        (BASE_VIEW_BOTTOM, ProjectedDirection::Above) => BASE_VIEW_FRONT,
        (BASE_VIEW_BOTTOM, ProjectedDirection::Below) => BASE_VIEW_BACK,
        (BASE_VIEW_BOTTOM, ProjectedDirection::Left) => BASE_VIEW_LEFT,
        (BASE_VIEW_BOTTOM, ProjectedDirection::Right) => BASE_VIEW_RIGHT,
        (BASE_VIEW_RIGHT, ProjectedDirection::Above) => BASE_VIEW_TOP,
        (BASE_VIEW_RIGHT, ProjectedDirection::Below) => BASE_VIEW_BOTTOM,
        (BASE_VIEW_RIGHT, ProjectedDirection::Left) => BASE_VIEW_FRONT,
        (BASE_VIEW_RIGHT, ProjectedDirection::Right) => BASE_VIEW_BACK,
        (BASE_VIEW_LEFT, ProjectedDirection::Above) => BASE_VIEW_TOP,
        (BASE_VIEW_LEFT, ProjectedDirection::Below) => BASE_VIEW_BOTTOM,
        (BASE_VIEW_LEFT, ProjectedDirection::Left) => BASE_VIEW_BACK,
        (BASE_VIEW_LEFT, ProjectedDirection::Right) => BASE_VIEW_FRONT,
        _ => BASE_VIEW_ISO,
    }
}

/// Format a positive drawing scale cleanly as a ratio; example: `format_scale(0.01) == "1:100"`.
pub fn format_scale(scale: f64) -> String {
    if !scale.is_finite() || scale <= 0. {
        return "1:1".into();
    }
    if scale >= 1. {
        format!("{}:1", format_ratio_number(scale))
    } else {
        format!("1:{}", format_ratio_number(1. / scale))
    }
}
fn format_ratio_number(value: f64) -> String {
    let rounded = value.round();
    if (value - rounded).abs() < 1e-6 {
        format!("{}", rounded as i64)
    } else {
        let text = format!("{value:.4}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

/// Orthonormal 3D viewing frame for an auxiliary view derived from a parent edge.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuxiliaryProjectionFrame {
    pub normal: [f64; 3],
    pub x_direction: [f64; 3],
}

/// Derive a 3D auxiliary projection frame perpendicular to a 2D straight edge on the parent view.
pub fn auxiliary_frame_from_parent_edge(
    parent_orientation: BaseViewOrientation,
    edge_dir_sheet: [f64; 2],
    side: f64,
) -> Result<AuxiliaryProjectionFrame, DrawingError> {
    let edge_len = edge_dir_sheet[0].hypot(edge_dir_sheet[1]);
    if !edge_len.is_finite() || edge_len <= 1e-9 || !side.is_finite() {
        return Err(DrawingError(format!(
            "auxiliary edge direction {edge_dir_sheet:?}: expected a non-zero finite direction"
        )));
    }
    let [dx, dy] = [edge_dir_sheet[0] / edge_len, edge_dir_sheet[1] / edge_len];
    let (z_raw, x_raw) = match parent_orientation {
        BASE_VIEW_FRONT => ([0., -1., 0.], [-1., 0., 0.]),
        BASE_VIEW_BACK => ([0., 1., 0.], [1., 0., 0.]),
        BASE_VIEW_TOP => ([0., 0., 1.], [-1., 0., 0.]),
        BASE_VIEW_BOTTOM => ([0., 0., -1.], [-1., 0., 0.]),
        BASE_VIEW_RIGHT => ([1., 0., 0.], [0., -1., 0.]),
        BASE_VIEW_LEFT => ([-1., 0., 0.], [0., 1., 0.]),
        BASE_VIEW_ISO => ([1., -1., 1.], [-1., -1., 0.]),
        _ => {
            return Err(DrawingError(format!(
                "parent orientation {parent_orientation:?}: expected a standard base orientation"
            )));
        }
    };
    let z = normalize3(z_raw);
    let x = normalize3(x_raw);
    let up = normalize3(cross3(x, z));
    let hinge = normalize3([
        dx * x[0] + dy * up[0],
        dx * x[1] + dy * up[1],
        dx * x[2] + dy * up[2],
    ]);
    let sign = if side < 0. { -1. } else { 1. };
    let normal = normalize3([
        sign * (-dy * x[0] + dx * up[0]),
        sign * (-dy * x[1] + dx * up[1]),
        sign * (-dy * x[2] + dx * up[2]),
    ]);
    Ok(AuxiliaryProjectionFrame {
        normal,
        x_direction: hinge,
    })
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize3(v: [f64; 3]) -> [f64; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len <= 1e-12 {
        [0., 0., 1.]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// Editable fields for updating an existing base view definition.
#[derive(Default)]
pub struct DrawingBaseViewEdit<'a> {
    pub name: Option<&'a str>,
    pub orientation: Option<BaseViewOrientation>,
    pub scale: Option<f64>,
    pub scale_from_base: Option<bool>,
    pub style: Option<DrawingViewStyle>,
    pub show_label: Option<bool>,
    pub label_text: Option<&'a str>,
}

/// Changes to a view caption. Omitted fields retain their authored values.
#[derive(Default)]
pub struct DrawingViewLabelEdit<'a> {
    pub text: Option<&'a str>,
    pub show_label: Option<bool>,
    pub show_name: Option<bool>,
    pub show_scale: Option<bool>,
    pub position_mm: Option<[f64; 2]>,
}

/// An authored base-view definition. Its source must still be resolved and projected before display.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingBaseViewDefinition {
    pub name: String,
    #[serde(rename = "type", default, with = "spelling::view_kind")]
    pub kind: DrawingViewType,
    #[serde(default, with = "spelling::base_orientation")]
    pub orientation: BaseViewOrientation,
    #[serde(default = "unit_scale")]
    pub scale: f64,
    #[serde(default, with = "spelling::view_style")]
    pub style: DrawingViewStyle,
    #[serde(default, rename = "centerXmm")]
    pub center_x_mm: f64,
    #[serde(default, rename = "centerYmm")]
    pub center_y_mm: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation_deg: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    label_text: String,
    #[serde(default, skip_serializing_if = "is_false")]
    hide_label: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    hide_name: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    hide_scale: bool,
    #[serde(default, rename = "labelXmm", skip_serializing_if = "is_zero")]
    label_x_mm: f64,
    #[serde(default, rename = "labelYmm", skip_serializing_if = "is_zero")]
    label_y_mm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_view: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub independent_scale: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auxiliary_frame: Option<AuxiliaryProjectionFrame>,
}
impl DrawingBaseViewDefinition {
    /// Define a base view without inventing its projection; example: `DrawingBaseViewDefinition::new("Front", BASE_VIEW_FRONT, 1., [100.,100.])?`.
    pub fn new(
        name: &str,
        orientation: BaseViewOrientation,
        scale: f64,
        center: [f64; 2],
    ) -> Result<Self, DrawingError> {
        let view = Self {
            name: name.into(),
            kind: DRAWING_VIEW_BASE,
            orientation,
            scale,
            style: HIDDEN_LINE_VIEW_STYLE,
            center_x_mm: center[0],
            center_y_mm: center[1],
            rotation_deg: 0.,
            label_text: String::new(),
            hide_label: false,
            hide_name: false,
            hide_scale: false,
            label_x_mm: 0.,
            label_y_mm: 0.,
            parent_view: None,
            independent_scale: false,
            model_reference: None,
            auxiliary_frame: None,
        };
        view.validate()?;
        Ok(view)
    }
    /// Define a projected child view attached to a parent base view.
    pub fn new_projected(
        name: &str,
        parent_view: &str,
        orientation: BaseViewOrientation,
        scale: f64,
        center: [f64; 2],
    ) -> Result<Self, DrawingError> {
        let mut view = Self::new(name, orientation, scale, center)?;
        view.kind = DRAWING_VIEW_PROJECTED;
        view.style = FROM_BASE_VIEW_STYLE;
        view.parent_view = Some(parent_view.into());
        view.hide_label = true;
        view.validate()?;
        Ok(view)
    }
    /// Define an auxiliary child view projected normal to a straight edge of its parent view.
    pub fn new_auxiliary(
        name: &str,
        parent_view: &str,
        parent_orientation: BaseViewOrientation,
        frame: AuxiliaryProjectionFrame,
        scale: f64,
        center: [f64; 2],
    ) -> Result<Self, DrawingError> {
        let mut view = Self::new(name, parent_orientation, scale, center)?;
        view.kind = DRAWING_VIEW_AUXILIARY;
        view.style = FROM_BASE_VIEW_STYLE;
        view.parent_view = Some(parent_view.into());
        view.auxiliary_frame = Some(frame);
        view.validate()?;
        Ok(view)
    }
    /// Whether this child view inherits its scale from its parent view.
    pub fn scale_from_base(&self) -> bool {
        self.parent_view.is_some() && !self.independent_scale
    }
    /// Resolve the model reference for this view, falling back to its parent or the drawing default.
    pub fn resolved_model_reference<'a>(
        &'a self,
        views: &'a [Self],
        default_reference: &'a str,
    ) -> &'a str {
        if let Some(reference) = self.model_reference.as_deref()
            && !reference.is_empty()
        {
            return reference;
        }
        if let Some(parent_name) = self.parent_view.as_deref()
            && let Some(parent) = views.iter().find(|candidate| candidate.name == parent_name)
            && let Some(reference) = parent.model_reference.as_deref()
            && !reference.is_empty()
        {
            return reference;
        }
        default_reference
    }
    /// Resolve `FROM_BASE_VIEW_STYLE` against the sheet's views.
    pub fn resolved_style(&self, views: &[Self]) -> DrawingViewStyle {
        if self.style != FROM_BASE_VIEW_STYLE {
            return self.style;
        }
        self.parent_view
            .as_deref()
            .and_then(|parent| views.iter().find(|candidate| candidate.name == parent))
            .map(|parent| parent.style)
            .filter(|style| *style != FROM_BASE_VIEW_STYLE)
            .unwrap_or(HIDDEN_LINE_VIEW_STYLE)
    }
    pub(super) fn validate(&self) -> Result<(), DrawingError> {
        require_label("view name", &self.name)?;
        self.require_view_options()?;
        self.require_view_measurements()?;
        self.validate_label(&self.label_text, self.label_position_mm())
    }
    /// Compose the visible caption from its override or enabled default components.
    pub fn label(&self) -> String {
        if self.hide_label {
            return String::new();
        }
        if !self.label_text.is_empty() {
            return self.label_text.clone();
        }
        let scale = || scale_note(self.scale);
        match (self.show_name(), self.show_scale()) {
            (true, true) => format!("{}  SCALE {}", self.name, scale()),
            (true, false) => self.name.clone(),
            (false, true) => format!("SCALE {}", scale()),
            (false, false) => String::new(),
        }
    }
    pub fn show_label(&self) -> bool {
        !self.hide_label
    }
    pub fn show_name(&self) -> bool {
        !self.hide_name
    }
    pub fn show_scale(&self) -> bool {
        !self.hide_scale
    }
    /// Return the authored caption position. The zero pair selects automatic placement.
    pub fn label_position_mm(&self) -> [f64; 2] {
        [self.label_x_mm, self.label_y_mm]
    }
    pub(super) fn set_label(&mut self, edit: DrawingViewLabelEdit<'_>) -> Result<(), DrawingError> {
        let position = edit.position_mm.unwrap_or_else(|| self.label_position_mm());
        self.validate_label(edit.text.unwrap_or(&self.label_text), position)?;
        if let Some(text) = edit.text {
            self.label_text = text.into();
        }
        self.hide_label = !edit.show_label.unwrap_or_else(|| self.show_label());
        self.hide_name = !edit.show_name.unwrap_or_else(|| self.show_name());
        self.hide_scale = !edit.show_scale.unwrap_or_else(|| self.show_scale());
        [self.label_x_mm, self.label_y_mm] = position;
        Ok(())
    }
    fn validate_label(&self, text: &str, [x, y]: [f64; 2]) -> Result<(), DrawingError> {
        if text.contains('\0') || !x.is_finite() || !y.is_finite() {
            return Err(DrawingError(format!(
                "view {:?}: expected caption text without NUL and finite caption coordinates",
                self.name
            )));
        }
        Ok(())
    }
    fn require_view_options(&self) -> Result<(), DrawingError> {
        if !matches!(
            self.kind,
            DRAWING_VIEW_BASE | DRAWING_VIEW_PROJECTED | DRAWING_VIEW_AUXILIARY
        ) || spelling::base_orientation::name(&self.orientation).is_none()
            || spelling::view_style::name(&self.style).is_none()
        {
            return Err(DrawingError(format!(
                "view {:?}, kind {:?}, orientation {:?}, style {:?}: expected a base, projected, or auxiliary view with canonical orientation and style",
                self.name, self.kind, self.orientation, self.style
            )));
        }
        Ok(())
    }
    fn require_view_measurements(&self) -> Result<(), DrawingError> {
        if !self.scale.is_finite()
            || self.scale <= 0.
            || !self.center_x_mm.is_finite()
            || !self.center_y_mm.is_finite()
        {
            return Err(DrawingError(format!(
                "view {:?} scale {}, center [{}, {}]: expected positive finite scale and finite sheet coordinates",
                self.name, self.scale, self.center_x_mm, self.center_y_mm
            )));
        }
        if !self.rotation_deg.is_finite() {
            return Err(DrawingError(format!(
                "view {:?} rotation {}: expected finite degrees",
                self.name, self.rotation_deg
            )));
        }
        Ok(())
    }
}
fn unit_scale() -> f64 {
    1.
}
fn is_zero(value: &f64) -> bool {
    *value == 0.
}
fn is_false(value: &bool) -> bool {
    !*value
}
fn scale_note(scale: f64) -> String {
    format_scale(scale)
}
