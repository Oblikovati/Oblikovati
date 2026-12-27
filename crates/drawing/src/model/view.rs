// SPDX-License-Identifier: GPL-2.0-only
use super::{
    DrawingBreakOutSpec, DrawingBreakSpec, DrawingCropSpec, DrawingDetailSpec, DrawingError,
    DrawingOverlaySpec, DrawingSectionSpec, DrawingSliceSpec, DrawingTextStyleRun,
    DrawingViewSketchSpec, break_out, crop_view, overlay_view, slice_view, spelling,
    validation::require_label,
};
use oblikovati_api::types::{
    BaseViewOrientation, DRAWING_VIEW_AUXILIARY, DRAWING_VIEW_BASE, DRAWING_VIEW_BREAK,
    DRAWING_VIEW_BREAKOUT, DRAWING_VIEW_DETAIL, DRAWING_VIEW_DRAFT, DRAWING_VIEW_OVERLAY,
    DRAWING_VIEW_PROJECTED, DRAWING_VIEW_SECTION, DRAWING_VIEW_SLICE, DrawingViewStyle,
    DrawingViewType, FROM_BASE_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE,
};
use serde::{Deserialize, Serialize};

pub use super::projected_direction::{ProjectedDirection, projected_orientation};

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
    if (value - rounded).abs() < crate::tolerances::GEOM_EPS {
        format!("{}", rounded as i64)
    } else {
        let text = format!("{value:.4}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

#[path = "auxiliary.rs"]
mod auxiliary;
pub use auxiliary::AuxiliaryProjectionFrame;
pub(crate) use auxiliary::auxiliary_frame_from_parent_edge;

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
    pub(super) label_text: String,
    /// The pieces of the caption that are bold or italic; empty when all of it is upright.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) label_runs: Vec<DrawingTextStyleRun>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slices: Vec<DrawingSliceSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overlays: Vec<DrawingOverlaySpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<DrawingCropSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sketches: Vec<DrawingViewSketchSpec>,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub display_tangent_edges: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projected_direction: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub fold_angle_deg: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aligned_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub justification: Option<String>,
    /// The model point, in centimetres, in the middle of a view that is fixed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixed_center_cm: Option<[f64; 3]>,
    /// The view keeps its direction when the user turns the base view.
    #[serde(default, skip_serializing_if = "is_false")]
    pub independent_orientation: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft_size_mm: Option<[f64; 2]>,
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
            label_runs: Vec::new(),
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
            slices: Vec::new(),
            overlays: Vec::new(),
            crop: None,
            sketches: Vec::new(),
            display_tangent_edges: true,
            projected_direction: None,
            fold_angle_deg: 0.,
            section_type: None,
            aligned_to: None,
            alignment: None,
            justification: None,
            fixed_center_cm: None,
            independent_orientation: false,
            draft_size_mm: None,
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
        let mut view = self;
        // A loop of parents ends after as many steps as the sheet has views.
        for _ in 0..=views.len() {
            if let Some(reference) = view.own_model_reference() {
                return reference;
            }
            let Some(parent) = view.parent_in(views) else {
                break;
            };
            view = parent;
        }
        default_reference
    }
    fn own_model_reference(&self) -> Option<&str> {
        self.model_reference
            .as_deref()
            .or(self.source_model.as_deref())
            .filter(|name| !name.is_empty())
    }
    fn parent_in<'a>(&self, views: &'a [Self]) -> Option<&'a Self> {
        let name = self.parent_view.as_deref()?;
        views.iter().find(|v| v.name == name)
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
    /// Return whether the view caption label is shown.
    pub fn show_label(&self) -> bool {
        !self.hide_label
    }
    /// Return whether the view name is included in the caption label.
    pub fn show_name(&self) -> bool {
        !self.hide_name
    }
    /// Return whether the view scale is included in the caption label.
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
            self.write_label(text);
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
        if !is_supported_view_kind(self.kind)
            || spelling::base_orientation::name(&self.orientation).is_none()
            || spelling::view_style::name(&self.style).is_none()
        {
            return Err(DrawingError(format!(
                "view {:?}, kind {:?}, orientation {:?}, style {:?}: expected a base, projected, auxiliary, section, or detail view with canonical orientation and style",
                self.name, self.kind, self.orientation, self.style
            )));
        }
        self.require_child_spec()
    }
    fn require_child_spec(&self) -> Result<(), DrawingError> {
        if self.kind == DRAWING_VIEW_DETAIL {
            let msg = format!(
                "detail view {:?}: expected detail fence specification",
                self.name
            );
            self.detail.as_ref().ok_or(DrawingError(msg))?.validate()?;
        }
        if self.kind == DRAWING_VIEW_SECTION {
            let msg = format!(
                "section view {:?}: expected section cutting-line specification",
                self.name
            );
            self.section.as_ref().ok_or(DrawingError(msg))?.validate()?;
        }
        Ok(())
    }
    fn require_view_measurements(&self) -> Result<(), DrawingError> {
        self.require_finite_pose()?;
        self.breaks
            .iter()
            .try_for_each(DrawingBreakSpec::validate)?;
        break_out::validate_break_outs(&self.break_outs)?;
        slice_view::validate_slices(&self.slices)?;
        overlay_view::validate_overlays(&self.overlays)?;
        crop_view::validate_crop_and_sketches(self.crop.as_ref(), &self.sketches)
    }
    fn require_finite_pose(&self) -> Result<(), DrawingError> {
        let valid_scale = self.scale.is_finite() && self.scale > 0.;
        let valid_center = self.center_x_mm.is_finite() && self.center_y_mm.is_finite();
        if !valid_scale || !valid_center {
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
fn is_supported_view_kind(kind: DrawingViewType) -> bool {
    matches!(
        kind,
        DRAWING_VIEW_BASE
            | DRAWING_VIEW_PROJECTED
            | DRAWING_VIEW_AUXILIARY
            | DRAWING_VIEW_SECTION
            | DRAWING_VIEW_DETAIL
            | DRAWING_VIEW_BREAK
            | DRAWING_VIEW_SLICE
            | DRAWING_VIEW_BREAKOUT
            | DRAWING_VIEW_DRAFT
            | DRAWING_VIEW_OVERLAY
    )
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
fn default_true() -> bool {
    true
}
fn is_true(value: &bool) -> bool {
    *value
}
