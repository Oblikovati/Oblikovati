// SPDX-License-Identifier: GPL-2.0-only
//! Section view specification, property edits, and cutting-line helpers for drawing views.
use super::{
    AuxiliaryProjectionFrame, DrawingBaseViewDefinition, DrawingDocument, DrawingError,
    HALF_SECTION, auxiliary_frame_from_parent_edge, break_view::view_index,
    validation::require_label,
};
use crate::view_frame::ViewFrame;
use oblikovati_api::types::{DRAWING_VIEW_SECTION, DrawingViewStyle};
use serde::{Deserialize, Serialize};

/// Section depth mode for a drawing section view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SectionDepthMode {
    #[default]
    Full,
    Distance,
}

/// Section projection method.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SectionMethod {
    #[default]
    Projected,
    Aligned,
}

/// Section cut edge display style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SectionCutEdges {
    #[default]
    Smooth,
    Jagged,
}

/// Arrowhead terminator style on a section cutting line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SectionArrowheadStyle {
    #[default]
    ByStyle,
    Open,
    Closed,
    Filled,
    Circle,
    None,
}

impl SectionArrowheadStyle {
    pub const ALL: [Self; 6] = [
        Self::ByStyle,
        Self::Open,
        Self::Closed,
        Self::Filled,
        Self::Circle,
        Self::None,
    ];

    /// Return the display label for this cutting-line arrowhead style.
    pub const fn label(self) -> &'static str {
        match self {
            Self::ByStyle => "By Style",
            Self::Open => "Open",
            Self::Closed => "Closed",
            Self::Filled => "Filled",
            Self::Circle => "Circle",
            Self::None => "None",
        }
    }
}

/// Default finite section depth distance in sheet/model millimetres.
pub const DEFAULT_SECTION_DEPTH_MM: f64 = 10.0;

fn default_true() -> bool {
    true
}

fn default_depth_mm() -> f64 {
    DEFAULT_SECTION_DEPTH_MM
}

/// Authored parameters for a section view derived from a cutting line on a parent view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawingSectionSpec {
    pub identifier: String,
    #[serde(default)]
    pub sketch_name: String,
    /// Cutting line vertices relative to the parent view center in sheet millimetres.
    pub line_points_mm: Vec<[f64; 2]>,
    #[serde(default)]
    pub reversed: bool,
    #[serde(default = "default_true")]
    pub show_entire_line: bool,
    #[serde(default)]
    pub depth_mode: SectionDepthMode,
    #[serde(default = "default_depth_mm")]
    pub depth_distance_mm: f64,
    #[serde(default)]
    pub include_slice: bool,
    #[serde(default)]
    pub slice_whole_part: bool,
    #[serde(default)]
    pub method: SectionMethod,
    #[serde(default)]
    pub cut_edges: SectionCutEdges,
    #[serde(default)]
    pub view_projection: SectionMethod,
    #[serde(default)]
    pub first_arrowhead: SectionArrowheadStyle,
    #[serde(default)]
    pub second_arrowhead: SectionArrowheadStyle,
    #[serde(default = "default_true")]
    pub scale_from_base: bool,
}

impl DrawingSectionSpec {
    /// Enforce slice/depth invariants and validate cutting-line geometry.
    pub fn normalized(mut self) -> Result<Self, DrawingError> {
        if !self.include_slice {
            self.slice_whole_part = false;
        }
        if self.sketch_name.trim().is_empty() {
            self.sketch_name = format!("Sketch {}", self.identifier.trim());
        }
        self.validate()?;
        Ok(self)
    }

    pub(super) fn validate(&self) -> Result<(), DrawingError> {
        require_label("section identifier", &self.identifier)?;
        self.validate_cutting_line()?;
        if !self.depth_distance_mm.is_finite() || self.depth_distance_mm <= 0. {
            return Err(DrawingError(format!(
                "section {:?} depth distance {}: expected positive finite distance",
                self.identifier, self.depth_distance_mm
            )));
        }
        Ok(())
    }

    fn validate_cutting_line(&self) -> Result<(), DrawingError> {
        let finite = self
            .line_points_mm
            .iter()
            .all(|p| p[0].is_finite() && p[1].is_finite());
        if self.line_points_mm.len() < 2 || !finite {
            return Err(DrawingError(format!(
                "section {:?} cutting line: expected at least two finite vertices",
                self.identifier
            )));
        }
        if let Some(leg) = self.line_points_mm.windows(2).find(|l| leg_too_short(l)) {
            return Err(DrawingError(format!(
                "section {:?} cutting line at {:?}: expected a leg with a length",
                self.identifier, leg[0]
            )));
        }
        Ok(())
    }

    /// Apply partial property updates to this section specification.
    pub fn apply_edit(&mut self, edit: DrawingSectionPropertiesEdit) -> Result<(), DrawingError> {
        self.apply_section_flags(&edit);
        self.apply_section_style(edit);
        if !self.include_slice {
            self.slice_whole_part = false;
        }
        self.validate()
    }

    fn apply_section_flags(&mut self, edit: &DrawingSectionPropertiesEdit) {
        if let Some(v) = edit.reversed {
            self.reversed = v;
        }
        if let Some(v) = edit.show_entire_line {
            self.show_entire_line = v;
        }
        if let Some(v) = edit.depth_mode {
            self.depth_mode = v;
        }
        if let Some(v) = edit.depth_distance_mm {
            self.depth_distance_mm = v;
        }
        if let Some(v) = edit.include_slice {
            self.include_slice = v;
        }
        if let Some(v) = edit.slice_whole_part {
            self.slice_whole_part = v;
        }
    }

    fn apply_section_style(&mut self, edit: DrawingSectionPropertiesEdit) {
        if let Some(v) = edit.method {
            self.method = v;
        }
        if let Some(v) = edit.cut_edges {
            self.cut_edges = v;
        }
        if let Some(v) = edit.view_projection {
            self.view_projection = v;
        }
        if let Some(v) = edit.first_arrowhead {
            self.first_arrowhead = v;
        }
        if let Some(v) = edit.second_arrowhead {
            self.second_arrowhead = v;
        }
        if let Some(v) = edit.line_points_mm {
            self.line_points_mm = v;
        }
    }

    /// Unit direction of the first leg of the cutting line. The view looks across this leg.
    pub fn line_direction(&self) -> [f64; 2] {
        let [a, b] = [0, 1].map(|index| self.line_points_mm[index]);
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = dx.hypot(dy).max(crate::tolerances::MODEL_EPS);
        [dx / len, dy / len]
    }

    /// Unit normal vector pointing in the cutting-line arrow viewing direction in sheet mm.
    pub fn arrow_direction(&self) -> [f64; 2] {
        let [ux, uy] = self.line_direction();
        let sign = if self.reversed { -1.0 } else { 1.0 };
        [sign * uy, -sign * ux]
    }
}

/// Editable section-specific properties for an existing section view.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingSectionPropertiesEdit {
    pub reversed: Option<bool>,
    pub show_entire_line: Option<bool>,
    pub depth_mode: Option<SectionDepthMode>,
    pub depth_distance_mm: Option<f64>,
    pub include_slice: Option<bool>,
    pub slice_whole_part: Option<bool>,
    pub method: Option<SectionMethod>,
    pub cut_edges: Option<SectionCutEdges>,
    pub view_projection: Option<SectionMethod>,
    pub first_arrowhead: Option<SectionArrowheadStyle>,
    pub second_arrowhead: Option<SectionArrowheadStyle>,
    pub line_points_mm: Option<Vec<[f64; 2]>>,
    /// A half section: the cut ends at the last point of the line.
    pub ends_at_line: Option<bool>,
}

impl DrawingDocument {
    /// Update section-specific properties of an existing section view on one sheet.
    /// Example: `drawing.edit_section_properties(0, "A", DrawingSectionPropertiesEdit { ends_at_line: Some(true), ..Default::default() })?`.
    pub fn edit_section_properties(
        &mut self,
        sheet: usize,
        name: &str,
        edit: DrawingSectionPropertiesEdit,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        let ends_at_line = edit.ends_at_line;
        let next = updated_section_spec(&target.views[index], name, edit)?;
        let parent_name = target.views[index].parent_view.as_deref().unwrap_or("");
        let parent = &target.views[view_index(target, parent_name)?];
        let frame = section_frame_from_cutting_line(parent, &next)?;
        store_section_update(&mut target.views[index], next, frame, ends_at_line);
        Ok(())
    }
}

fn leg_too_short(leg: &[[f64; 2]]) -> bool {
    (leg[1][0] - leg[0][0]).hypot(leg[1][1] - leg[0][1]) <= crate::tolerances::GEOM_EPS
}

fn updated_section_spec(
    view: &DrawingBaseViewDefinition,
    name: &str,
    edit: DrawingSectionPropertiesEdit,
) -> Result<DrawingSectionSpec, DrawingError> {
    let mut next = view
        .section
        .clone()
        .ok_or_else(|| DrawingError(format!("drawing view {name:?}: expected a section view")))?;
    next.apply_edit(edit)?;
    Ok(next)
}

fn store_section_update(
    view: &mut DrawingBaseViewDefinition,
    next: DrawingSectionSpec,
    frame: AuxiliaryProjectionFrame,
    ends_at_line: Option<bool>,
) {
    if let Some(is_half) = ends_at_line {
        view.section_type = Some(if is_half { HALF_SECTION } else { "none" }.into());
    }
    (view.auxiliary_frame, view.section) = (Some(frame), Some(next));
}

/// Derive the 3D viewing frame for a section view from its parent orientation and cutting line.
fn section_frame_from_cutting_line(
    parent: &DrawingBaseViewDefinition,
    spec: &DrawingSectionSpec,
) -> Result<AuxiliaryProjectionFrame, DrawingError> {
    let dir = spec.line_direction();
    let side = if spec.reversed { -1.0 } else { 1.0 };
    let parent = ViewFrame::of_view(parent).map_err(DrawingError)?;
    auxiliary_frame_from_parent_edge(parent, dir, side)
}

/// Return the next alphabetic section identifier not yet used on the sheet.
pub fn next_section_identifier<'a>(existing: impl Iterator<Item = &'a str>) -> String {
    super::next_detail_identifier(existing)
}

impl DrawingBaseViewDefinition {
    /// Define a section child view derived from a cutting line on a parent view.
    pub fn new_section(
        name: &str,
        parent: &Self,
        scale: f64,
        style: DrawingViewStyle,
        center: [f64; 2],
        section: DrawingSectionSpec,
    ) -> Result<Self, DrawingError> {
        let spec = section.normalized()?;
        let frame = section_frame_from_cutting_line(parent, &spec)?;
        let mut view = Self::new(name, parent.orientation, scale, center)?;
        configure_section_view(&mut view, parent, style, frame, spec)?;
        view.validate()?;
        Ok(view)
    }
}

fn configure_section_view(
    view: &mut DrawingBaseViewDefinition,
    parent: &DrawingBaseViewDefinition,
    style: DrawingViewStyle,
    frame: AuxiliaryProjectionFrame,
    spec: DrawingSectionSpec,
) -> Result<(), DrawingError> {
    view.kind = DRAWING_VIEW_SECTION;
    view.style = style;
    view.parent_view = Some(parent.name.clone());
    view.auxiliary_frame = Some(frame);
    view.independent_scale = !spec.scale_from_base;
    view.section = Some(spec);
    view.source_model.clone_from(&parent.source_model);
    let edit = super::DrawingViewLabelEdit {
        show_label: Some(true),
        ..Default::default()
    };
    view.set_label(edit)
}

#[cfg(test)]
#[path = "section_tests.rs"]
mod tests;
