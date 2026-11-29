// SPDX-License-Identifier: GPL-2.0-only
use super::{
    DrawingBreakOutSpec, DrawingBreakSpec, DrawingCropSpec, DrawingDetailSpec, DrawingError,
    DrawingSectionSpec, DrawingViewSketchSpec, break_out, crop_view, spelling,
    validation::require_label,
};
use oblikovati_api::types::{
    BASE_VIEW_BACK, BASE_VIEW_BOTTOM, BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_LEFT,
    BASE_VIEW_RIGHT, BASE_VIEW_TOP, BaseViewOrientation, DRAFTING_ANSI, DRAWING_VIEW_AUXILIARY,
    DRAWING_VIEW_BASE, DRAWING_VIEW_DETAIL, DRAWING_VIEW_PROJECTED, DRAWING_VIEW_SECTION,
    DraftingStandard, DrawingViewStyle, DrawingViewType, FROM_BASE_VIEW_STYLE,
    HIDDEN_LINE_VIEW_STYLE,
};
use serde::{Deserialize, Serialize};

/// Orthographic or isometric projection direction relative to a parent base view on the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectedDirection {
    Above,
    Below,
    Left,
    Right,
    Diagonal,
}
impl ProjectedDirection {
    /// Parse a canonical direction name; example: `ProjectedDirection::parse("below")`.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "above" => Self::Above,
            "below" => Self::Below,
            "left" => Self::Left,
            "right" => Self::Right,
            "iso" | "diagonal" => Self::Diagonal,
            _ => return None,
        })
    }
    /// Infer the dominant projection direction from a base center to a child center in sheet mm.
    pub fn from_offset(base: [f64; 2], child: [f64; 2]) -> Self {
        let [dx, dy] = [child[0] - base[0], child[1] - base[1]];
        let [ax, ay] = [dx.abs(), dy.abs()];
        if ax.min(ay) > 0.45 * ax.max(ay) && ax.max(ay) > 1. {
            return Self::Diagonal;
        }
        if ay >= ax {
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
    if direction == ProjectedDirection::Diagonal {
        return BASE_VIEW_ISO;
    }
    let third_angle = standard == DRAFTING_ANSI;
    let effective = if third_angle {
        direction
    } else {
        match direction {
            ProjectedDirection::Above => ProjectedDirection::Below,
            ProjectedDirection::Below => ProjectedDirection::Above,
            ProjectedDirection::Left => ProjectedDirection::Right,
            ProjectedDirection::Right => ProjectedDirection::Left,
            ProjectedDirection::Diagonal => ProjectedDirection::Diagonal,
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

#[path = "auxiliary.rs"]
mod auxiliary;
pub use auxiliary::{AuxiliaryProjectionFrame, auxiliary_frame_from_parent_edge};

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<DrawingDetailSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<DrawingSectionSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_model: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub alignment_broken: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment_callout: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub breaks: Vec<DrawingBreakSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub break_outs: Vec<DrawingBreakOutSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<DrawingCropSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sketches: Vec<DrawingViewSketchSpec>,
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
            detail: None,
            section: None,
            source_model: None,
            alignment_broken: false,
            alignment_callout: None,
            breaks: Vec::new(),
            break_outs: Vec::new(),
            crop: None,
            sketches: Vec::new(),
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
        let view = Self {
            kind: DRAWING_VIEW_PROJECTED,
            style: FROM_BASE_VIEW_STYLE,
            parent_view: Some(parent_view.into()),
            hide_label: true,
            ..Self::new(name, orientation, scale, center)?
        };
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
        let view = Self {
            kind: DRAWING_VIEW_AUXILIARY,
            style: FROM_BASE_VIEW_STYLE,
            parent_view: Some(parent_view.into()),
            auxiliary_frame: Some(frame),
            ..Self::new(name, parent_orientation, scale, center)?
        };
        view.validate()?;
        Ok(view)
    }
    /// Define a detail child view derived from a fenced region of a parent view.
    #[allow(clippy::too_many_arguments)]
    pub fn new_detail(
        name: &str,
        parent_view: &str,
        orientation: BaseViewOrientation,
        scale: f64,
        style: DrawingViewStyle,
        center: [f64; 2],
        detail: DrawingDetailSpec,
        source_model: Option<String>,
    ) -> Result<Self, DrawingError> {
        let mut view = Self::new(name, orientation, scale, center)?;
        view.kind = DRAWING_VIEW_DETAIL;
        view.style = style;
        view.parent_view = Some(parent_view.into());
        view.detail = Some(detail.normalized()?);
        view.source_model = source_model;
        view.hide_label = false;
        view.validate()?;
        Ok(view)
    }
    /// User-visible identifier (detail/section callout letter for child views, view name otherwise).
    pub fn display_identifier(&self) -> &str {
        self.detail
            .as_ref()
            .map(|spec| spec.identifier.as_str())
            .or_else(|| self.section.as_ref().map(|spec| spec.identifier.as_str()))
            .unwrap_or(self.name.as_str())
    }
    /// Whether this child view inherits its scale from its parent view.
    pub fn scale_from_base(&self) -> bool {
        if let Some(detail) = self.detail.as_ref() {
            return detail.scale_from_base;
        }
        if let Some(section) = self.section.as_ref() {
            return section.scale_from_base;
        }
        self.parent_view.is_some() && !self.independent_scale
    }
    /// Resolve the model reference for this view, falling back to its parent or the drawing default.
    pub fn resolved_model_reference<'a>(
        &'a self,
        views: &'a [Self],
        default_reference: &'a str,
    ) -> &'a str {
        let own = self
            .model_reference
            .as_deref()
            .or(self.source_model.as_deref())
            .filter(|r| !r.is_empty());
        if let Some(reference) = own {
            return reference;
        }
        self.parent_view
            .as_deref()
            .and_then(|parent_name| views.iter().find(|c| c.name == parent_name))
            .and_then(|parent| {
                parent
                    .model_reference
                    .as_deref()
                    .or(parent.source_model.as_deref())
            })
            .filter(|r| !r.is_empty())
            .unwrap_or(default_reference)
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
        let title = if self.kind == DRAWING_VIEW_DETAIL {
            format!("DETAIL {}", self.display_identifier())
        } else if self.kind == DRAWING_VIEW_SECTION {
            let id = self.display_identifier();
            format!("SECTION {id}-{id}")
        } else if self.kind == DRAWING_VIEW_PROJECTED && self.alignment_broken {
            let callout = self.alignment_callout.as_deref().unwrap_or("A");
            format!("VIEW {callout}-{callout}")
        } else {
            self.name.clone()
        };
        match (self.show_name(), self.show_scale()) {
            (true, true) => format!("{title}  SCALE {}", format_scale(self.scale)),
            (true, false) => title,
            (false, true) => format!("SCALE {}", format_scale(self.scale)),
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
            DRAWING_VIEW_BASE
                | DRAWING_VIEW_PROJECTED
                | DRAWING_VIEW_AUXILIARY
                | DRAWING_VIEW_SECTION
                | DRAWING_VIEW_DETAIL
        ) || spelling::base_orientation::name(&self.orientation).is_none()
            || spelling::view_style::name(&self.style).is_none()
        {
            return Err(DrawingError(format!(
                "view {:?}, kind {:?}, orientation {:?}, style {:?}: expected a base, projected, auxiliary, section, or detail view with canonical orientation and style",
                self.name, self.kind, self.orientation, self.style
            )));
        }
        if self.kind == DRAWING_VIEW_DETAIL {
            let Some(detail) = self.detail.as_ref() else {
                return Err(DrawingError(format!(
                    "detail view {:?}: expected detail fence specification",
                    self.name
                )));
            };
            detail.validate()?;
        }
        if self.kind == DRAWING_VIEW_SECTION {
            let Some(section) = self.section.as_ref() else {
                return Err(DrawingError(format!(
                    "section view {:?}: expected section cutting-line specification",
                    self.name
                )));
            };
            section.validate()?;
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
        for brk in &self.breaks {
            brk.validate()?;
        }
        break_out::validate_break_outs(&self.break_outs)?;
        crop_view::validate_crop_and_sketches(self.crop.as_ref(), &self.sketches)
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
