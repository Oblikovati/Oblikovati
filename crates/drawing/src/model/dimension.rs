// SPDX-License-Identifier: GPL-2.0-only
//! Drawing general dimension definitions, tolerance formatting, and ISO 286 fit deviations.
pub use super::arrowhead::DrawingArrowheadStyle;
use super::dimension_anchor::DrawingEdgeAnchor;
use super::dimension_style::DrawingDimensionStyle;
use serde::{Deserialize, Serialize};

/// Geometric kind of a drawing general dimension.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingDimensionKind {
    #[default]
    LinearHorizontal,
    LinearVertical,
    LinearAligned,
    LinearRotated,
    Radius,
}

/// Horizontal text alignment inside the Edit Dimension Text tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingTextAlignment {
    Left,
    #[default]
    Center,
    Right,
}

/// Tolerance presentation method on Precision and Tolerance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingToleranceMethod {
    #[default]
    Default,
    Basic,
    Reference,
    Symmetric,
    Deviation,
    LimitsStacked,
    LimitsLinear,
    Max,
    Min,
    LimitsFitsStacked,
    LimitsFitsLinear,
    LimitsFitsShowSize,
    LimitsFitsShowTolerance,
}

impl DrawingToleranceMethod {
    /// All tolerance methods in UI display order.
    pub const ALL: [Self; 13] = [
        Self::Default,
        Self::Basic,
        Self::Reference,
        Self::Symmetric,
        Self::Deviation,
        Self::LimitsStacked,
        Self::LimitsLinear,
        Self::Max,
        Self::Min,
        Self::LimitsFitsStacked,
        Self::LimitsFitsLinear,
        Self::LimitsFitsShowSize,
        Self::LimitsFitsShowTolerance,
    ];

    /// The user gives the upper and the lower value for these methods.
    pub(crate) const fn limits(self) -> [bool; 2] {
        match self {
            Self::Symmetric => [true, false],
            Self::Deviation | Self::LimitsStacked | Self::LimitsLinear => [true; 2],
            _ => [false; 2],
        }
    }

    /// The method shows the classes of the hole and of the shaft.
    pub(crate) const fn has_fit(self) -> bool {
        matches!(
            self,
            Self::LimitsFitsStacked
                | Self::LimitsFitsLinear
                | Self::LimitsFitsShowSize
                | Self::LimitsFitsShowTolerance
        )
    }

    /// Display label in the Edit Dimension tolerance method list.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_drawing::model::DrawingToleranceMethod;
    /// assert_eq!(DrawingToleranceMethod::Basic.label(), "Basic");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Basic => "Basic",
            Self::Reference => "Reference",
            Self::Symmetric => "Symmetric",
            Self::Deviation => "Deviation",
            Self::LimitsStacked => "Limits - Stacked",
            Self::LimitsLinear => "Limits - Linear",
            Self::Max => "MAX",
            Self::Min => "MIN",
            Self::LimitsFitsStacked => "Limits/Fits - Stacked",
            Self::LimitsFitsLinear => "Limits/Fits - Linear",
            Self::LimitsFitsShowSize => "Limits/Fits - Show size limits",
            Self::LimitsFitsShowTolerance => "Limits/Fits - Show tolerance",
        }
    }
}

/// Inspection frame outline shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingInspectionShape {
    #[default]
    None,
    Rounded,
    Angular,
}

/// Persisted drawing general dimension annotation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingDimensionDefinition {
    pub name: String,
    pub view_name: String,
    // Renamed to avoid colliding with `DrawingAnnotationDefinition`'s `#[serde(tag = "kind")]`
    // during `.odd` YAML/JSON round-trip serialization (#4301).
    #[serde(rename = "dimensionKind", default)]
    pub kind: DrawingDimensionKind,
    pub anchor_start_mm: [f64; 2],
    pub anchor_end_mm: [f64; 2],
    pub text_position_mm: [f64; 2],
    pub model_value_mm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub precision: Option<u8>,
    #[serde(default)]
    pub override_displayed_value: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub displayed_value_override: String,
    #[serde(default)]
    pub hide_dimension_value: bool,
    #[serde(default = "default_text_template")]
    pub text_template: String,
    #[serde(default)]
    pub text_alignment: DrawingTextAlignment,
    #[serde(default)]
    pub tolerance_method: DrawingToleranceMethod,
    #[serde(default)]
    pub upper_tolerance: f64,
    #[serde(default)]
    pub lower_tolerance: f64,
    #[serde(default = "default_tol_precision")]
    pub tolerance_precision: u8,
    #[serde(default = "default_hole_fit")]
    pub hole_fit: String,
    #[serde(default = "default_shaft_fit")]
    pub shaft_fit: String,
    #[serde(default)]
    pub inspection_enabled: bool,
    #[serde(default)]
    pub inspection_shape: DrawingInspectionShape,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inspection_label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inspection_rate: String,
    #[serde(default = "default_true")]
    pub first_arrowhead_inside: bool,
    #[serde(default = "default_true")]
    pub second_arrowhead_inside: bool,
    #[serde(default)]
    pub leader: bool,
    /// A point of the dimension line, when a leader lets the text leave it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_through_mm: Option<[f64; 2]>,
    #[serde(default)]
    pub first_arrowhead_style: DrawingArrowheadStyle,
    #[serde(default)]
    pub second_arrowhead_style: DrawingArrowheadStyle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_set_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wire_type: Option<String>,
    #[serde(default)]
    pub value_deg: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub prefix: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub suffix: String,
    #[serde(default)]
    pub dual_unit: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieved_from: Option<String>,
    /// The model edges that the two ends follow. An end without one stays on its sheet position.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_on: Option<DrawingEdgeAnchor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_on: Option<DrawingEdgeAnchor>,
}

/// Formatted drawing dimension text and frame metadata for sheet rendering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormattedDrawingDimension {
    pub primary_text: String,
    /// What comes after the stacked values; empty when there are none.
    pub trailing_text: String,
    pub stacked_upper: Option<String>,
    pub stacked_lower: Option<String>,
    pub stacked_in_parens: bool,
    pub stacked_divider: bool,
    pub basic_frame: bool,
    pub inspection_shape: DrawingInspectionShape,
}

impl DrawingDimensionDefinition {
    /// Create a default dimension with canonical settings.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_drawing::model::{DrawingDimensionDefinition, DrawingDimensionKind};
    /// let dim = DrawingDimensionDefinition::new(
    ///     "Dim1", "VIEW1", DrawingDimensionKind::LinearHorizontal,
    ///     [0.0, 0.0], [10.0, 0.0], [5.0, -8.0], 10.0,
    /// );
    /// assert_eq!(dim.name, "Dim1");
    /// ```
    pub fn new(
        name: impl Into<String>,
        view_name: impl Into<String>,
        kind: DrawingDimensionKind,
        anchor_start_mm: [f64; 2],
        anchor_end_mm: [f64; 2],
        text_position_mm: [f64; 2],
        model_value_mm: f64,
    ) -> Self {
        Self {
            name: name.into(),
            view_name: view_name.into(),
            kind,
            anchor_start_mm,
            anchor_end_mm,
            text_position_mm,
            model_value_mm,
            precision: None,
            override_displayed_value: false,
            displayed_value_override: String::new(),
            hide_dimension_value: false,
            text_template: default_text_template(),
            text_alignment: DrawingTextAlignment::Center,
            tolerance_method: DrawingToleranceMethod::Default,
            upper_tolerance: 0.0,
            lower_tolerance: 0.0,
            tolerance_precision: 2,
            hole_fit: default_hole_fit(),
            shaft_fit: default_shaft_fit(),
            inspection_enabled: false,
            inspection_shape: DrawingInspectionShape::None,
            inspection_label: String::new(),
            inspection_rate: String::new(),
            first_arrowhead_inside: true,
            second_arrowhead_inside: true,
            leader: kind == DrawingDimensionKind::Radius,
            line_through_mm: None,
            first_arrowhead_style: DrawingArrowheadStyle::ByStyle,
            second_arrowhead_style: DrawingArrowheadStyle::ByStyle,
            style_name: None,
            baseline_set_id: None,
            wire_type: None,
            value_deg: 0.0,
            prefix: String::new(),
            suffix: String::new(),
            dual_unit: false,
            retrieved_from: None,
            start_on: None,
            end_on: None,
        }
    }

    /// Resolve effective precision (0..=8) from override or assigned style.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_drawing::model::{DrawingDimensionDefinition, DrawingDimensionKind, DrawingDimensionStyle};
    /// let dim = DrawingDimensionDefinition::new("D1", "V1", DrawingDimensionKind::LinearHorizontal, [0.0; 2], [10.0, 0.0], [5.0, 0.0], 10.0);
    /// assert!(dim.effective_precision(&DrawingDimensionStyle::default()) <= 8);
    /// ```
    pub fn effective_precision(&self, style: &DrawingDimensionStyle) -> usize {
        self.precision.unwrap_or(style.linear_precision).min(8) as usize
    }

    /// Return the precise model value converted into the style's linear units.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_drawing::model::{DrawingDimensionDefinition, DrawingDimensionKind, DrawingDimensionStyle};
    /// let dim = DrawingDimensionDefinition::new("D1", "V1", DrawingDimensionKind::LinearHorizontal, [0.0; 2], [10.0, 0.0], [5.0, 0.0], 10.0);
    /// assert!(dim.model_value_in_style_units(&DrawingDimensionStyle::default()) > 0.0);
    /// ```
    pub fn model_value_in_style_units(&self, style: &DrawingDimensionStyle) -> f64 {
        style.linear_unit.from_mm(self.model_value_mm)
    }

    /// Format the dimension text and frame decoration for display on the drawing sheet.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_drawing::model::{DrawingDimensionDefinition, DrawingDimensionKind, DrawingDimensionStyle};
    /// let dim = DrawingDimensionDefinition::new("D1", "V1", DrawingDimensionKind::LinearHorizontal, [0.0; 2], [10.0, 0.0], [5.0, 0.0], 10.0);
    /// assert!(!dim.format(&DrawingDimensionStyle::default()).primary_text.is_empty());
    /// ```
    pub fn format(&self, style: &DrawingDimensionStyle) -> FormattedDrawingDimension {
        let mut out = self.format_body(None, style);
        if !self.hide_dimension_value {
            out.primary_text = self.apply_text_template(out.primary_text);
        }
        out
    }

    /// Format a single-line wire representation of the dimension text.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_drawing::model::{DrawingDimensionDefinition, DrawingDimensionKind, DrawingDimensionStyle};
    /// let dim = DrawingDimensionDefinition::new("D1", "V1", DrawingDimensionKind::LinearHorizontal, [0.0; 2], [10.0, 0.0], [5.0, 0.0], 10.0);
    /// assert_eq!(dim.format_wire_text("horizontal", &DrawingDimensionStyle::default()), "10.00");
    /// ```
    pub fn format_wire_text(&self, type_str: &str, style: &DrawingDimensionStyle) -> String {
        if self.hide_dimension_value {
            return self
                .format_hidden(self.effective_inspection_shape())
                .primary_text;
        }
        let mut core = self.wire_core_text(type_str, style);
        core.push_str(&self.dual_unit_text(type_str, style));
        self.apply_text_template(core)
    }

    pub(super) fn format_body(
        &self,
        type_str: Option<&str>,
        style: &DrawingDimensionStyle,
    ) -> FormattedDrawingDimension {
        let inspection_shape = self.effective_inspection_shape();
        if self.hide_dimension_value {
            return self.format_hidden(inspection_shape);
        }
        let prec = self.effective_precision(style);
        let nominal_val = self.model_value_in_style_units(style);
        let nominal = self.format_nominal(style, nominal_val, prec, type_str);
        let symbol = self.dimension_symbol(type_str);
        let tol_prec = self.tolerance_precision.min(8) as usize;
        let ctx = super::dimension_tolerance::ToleranceFormatCtx {
            nominal,
            symbol,
            nominal_val,
            prec,
            tol_prec,
            style,
            inspection_shape,
        };
        self.apply_tolerance(ctx)
    }

    fn wire_core_text(&self, type_str: &str, style: &DrawingDimensionStyle) -> String {
        if type_str == "angular" {
            return self
                .effective_override()
                .map(str::to_owned)
                .unwrap_or_else(|| self.angle_text(style));
        }
        let formatted = self.format_body(Some(type_str), style);
        if self.tolerance_method == DrawingToleranceMethod::LimitsStacked
            && let (Some(up), Some(lo)) = (&formatted.stacked_upper, &formatted.stacked_lower)
        {
            return format!("{}{up} / {lo}", formatted.primary_text);
        }
        formatted.primary_text
    }

    fn angle_text(&self, style: &DrawingDimensionStyle) -> String {
        let places = self.precision.unwrap_or(style.angular_precision).min(8);
        format!("{}°", style.number(self.value_deg, usize::from(places)))
    }

    fn is_diameter(&self, type_str: Option<&str>) -> bool {
        type_str == Some("diameter") || self.wire_type.as_deref() == Some("diameter")
    }

    fn dimension_symbol(&self, type_str: Option<&str>) -> &'static str {
        if self.is_diameter(type_str) {
            "Ø"
        } else if self.kind == DrawingDimensionKind::Radius || type_str == Some("radius") {
            "R"
        } else {
            ""
        }
    }

    pub(super) fn effective_override(&self) -> Option<&str> {
        let text = self.displayed_value_override.trim();
        (self.override_displayed_value && !text.is_empty()).then_some(text)
    }

    fn effective_inspection_shape(&self) -> DrawingInspectionShape {
        if self.inspection_enabled {
            self.inspection_shape
        } else {
            DrawingInspectionShape::None
        }
    }

    fn apply_text_template(&self, primary_text: String) -> String {
        let body = if self.text_template == "<<>>" || self.text_template.is_empty() {
            primary_text
        } else {
            self.text_template.replace("<<>>", &primary_text)
        };
        format!("{}{body}{}", self.prefix, self.suffix)
    }

    fn format_hidden(&self, inspection_shape: DrawingInspectionShape) -> FormattedDrawingDimension {
        let trimmed = self.text_template.replace("<<>>", "");
        let combined = format!("{}{trimmed}{}", self.prefix, self.suffix);
        let text = if combined.trim().is_empty() {
            "<TEXT>".to_string()
        } else {
            combined
        };
        super::dimension_tolerance::plain_formatted(text, false, inspection_shape)
    }

    fn format_nominal(
        &self,
        style: &DrawingDimensionStyle,
        nominal_val: f64,
        prec: usize,
        type_str: Option<&str>,
    ) -> String {
        let suffix = style.unit_string_suffix();
        let symbol = self.dimension_symbol(type_str);
        let base_num = self
            .effective_override()
            .map(str::to_owned)
            .unwrap_or_else(|| style.number(nominal_val, prec));
        format!("{symbol}{}{base_num}{suffix}{}", style.prefix, style.suffix)
    }
}

fn default_text_template() -> String {
    "<<>>".into()
}

fn default_tol_precision() -> u8 {
    2
}

fn default_hole_fit() -> String {
    "H7".into()
}

fn default_shaft_fit() -> String {
    "h7".into()
}

fn default_true() -> bool {
    true
}
