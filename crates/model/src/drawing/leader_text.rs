// SPDX-License-Identifier: GPL-2.0-only
//! Persisted drawing leader text notes, unit attribute overrides, and document operations.
use super::{
    DrawingAnnotationDefinition, DrawingArrowheadStyle, DrawingDocument, DrawingError,
    validation::require_label,
};
use serde::{Deserialize, Serialize};

/// Per-leader unit attribute overrides shown in the Edit Unit Attributes dialog.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawingLeaderUnitAttributes {
    #[serde(default = "default_true")]
    pub use_standards_notation: bool,
    #[serde(default = "default_mm")]
    pub primary_linear_units: String,
    #[serde(default = "default_period")]
    pub primary_decimal_marker: String,
    #[serde(default)]
    pub primary_unit_string: bool,
    #[serde(default = "default_true")]
    pub primary_leading_zeros: bool,
    #[serde(default)]
    pub primary_trailing_zeros: bool,
    #[serde(default)]
    pub alternate_units_enabled: bool,
    #[serde(default = "default_in")]
    pub alternate_linear_units: String,
    #[serde(default = "default_period")]
    pub alternate_decimal_marker: String,
    #[serde(default)]
    pub alternate_unit_string: bool,
    #[serde(default = "default_true")]
    pub alternate_leading_zeros: bool,
    #[serde(default)]
    pub alternate_trailing_zeros: bool,
    #[serde(default = "default_display_style")]
    pub alternate_display_style: String,
    #[serde(default = "default_precision")]
    pub alternate_precision: u8,
}

impl Default for DrawingLeaderUnitAttributes {
    fn default() -> Self {
        Self {
            use_standards_notation: true,
            primary_linear_units: default_mm(),
            primary_decimal_marker: default_period(),
            primary_unit_string: false,
            primary_leading_zeros: true,
            primary_trailing_zeros: false,
            alternate_units_enabled: false,
            alternate_linear_units: default_in(),
            alternate_decimal_marker: default_period(),
            alternate_unit_string: false,
            alternate_leading_zeros: true,
            alternate_trailing_zeros: false,
            alternate_display_style: default_display_style(),
            alternate_precision: default_precision(),
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_mm() -> String {
    "mm".into()
}
fn default_in() -> String {
    "in".into()
}
fn default_period() -> String {
    "Period".into()
}
fn default_display_style() -> String {
    "[Primary]".into()
}
fn default_precision() -> u8 {
    2
}

/// Persisted drawing leader text note attached to a drawing-view edge or sheet location.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingLeaderTextDefinition {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_name: Option<String>,
    /// Ordered polyline in sheet mm: `points_mm[0]` is the terminator tip; `points_mm.last()` is the text end.
    pub points_mm: Vec<[f64; 2]>,
    pub text: String,
    #[serde(default)]
    pub arrowhead_style: DrawingArrowheadStyle,
    #[serde(default = "default_true")]
    pub attached_to_leader: bool,
    #[serde(default)]
    pub unit_attributes: DrawingLeaderUnitAttributes,
}

impl DrawingLeaderTextDefinition {
    /// Construct a new leader text note with default terminator and standard unit attributes.
    pub fn new(
        name: impl Into<String>,
        view_name: Option<String>,
        points_mm: Vec<[f64; 2]>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            view_name,
            points_mm,
            text: text.into(),
            arrowhead_style: DrawingArrowheadStyle::ByStyle,
            attached_to_leader: true,
            unit_attributes: DrawingLeaderUnitAttributes::default(),
        }
    }

    /// Validate leader geometry and note content.
    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("leader text name", &self.name)?;
        require_label("leader text", &self.text)?;
        if self.points_mm.len() < 2 {
            return Err(DrawingError(format!(
                "leader text {:?} has {} points: expected at least 2 points",
                self.name,
                self.points_mm.len()
            )));
        }
        if self
            .points_mm
            .iter()
            .flat_map(|p| p.iter())
            .any(|v| !v.is_finite())
        {
            return Err(DrawingError(format!(
                "leader text {:?}: expected finite sheet coordinates",
                self.name
            )));
        }
        Ok(())
    }

    /// Free end of the leader polyline where the note text sits.
    pub fn text_anchor_mm(&self) -> [f64; 2] {
        self.points_mm.last().copied().unwrap_or([0.0, 0.0])
    }

    /// Arrowhead tip attached to the drawing-view edge or sheet point.
    pub fn arrow_tip_mm(&self) -> [f64; 2] {
        self.points_mm.first().copied().unwrap_or([0.0, 0.0])
    }

    /// Number of straight segments along the leader polyline.
    pub fn segment_count(&self) -> usize {
        self.points_mm.len().saturating_sub(1)
    }
}

impl DrawingDocument {
    /// List all leader text notes placed on the given sheet.
    pub fn leader_texts_on_sheet(&self, sheet: usize) -> Vec<&DrawingLeaderTextDefinition> {
        let Some(sheet_recipe) = self.sheets().get(sheet) else {
            return Vec::new();
        };
        sheet_recipe
            .annotations
            .iter()
            .filter_map(|ann| match ann {
                DrawingAnnotationDefinition::LeaderText(leader) => Some(leader.as_ref()),
                _ => None,
            })
            .collect()
    }

    /// Generate the next unique leader text annotation name on the given sheet.
    pub fn next_leader_text_name(&self, sheet: usize) -> String {
        let existing: Vec<&str> = self
            .sheets()
            .get(sheet)
            .map(|s| s.annotations.iter().map(|a| a.name()).collect())
            .unwrap_or_default();
        let mut n = 1usize;
        loop {
            let candidate = format!("LEADER:{n}");
            if !existing.contains(&candidate.as_str()) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Add a new leader text note to the specified sheet.
    pub fn add_leader_text(
        &mut self,
        sheet: usize,
        mut leader: DrawingLeaderTextDefinition,
    ) -> Result<String, DrawingError> {
        if leader.name.trim().is_empty() {
            leader.name = self.next_leader_text_name(sheet);
        }
        leader.validate()?;
        let name = leader.name.clone();
        self.add_annotation_definition(
            sheet,
            DrawingAnnotationDefinition::LeaderText(Box::new(leader)),
        )?;
        Ok(name)
    }

    /// Update an existing leader text note in place by name.
    pub fn update_leader_text(
        &mut self,
        sheet: usize,
        leader: DrawingLeaderTextDefinition,
    ) -> Result<(), DrawingError> {
        leader.validate()?;
        let target = leader.name.clone();
        let sheet_recipe = self.sheet_mut(sheet)?;
        let slot = sheet_recipe
            .annotations
            .iter_mut()
            .find(|ann| {
                matches!(ann, DrawingAnnotationDefinition::LeaderText(existing) if existing.name == target)
            })
            .ok_or_else(|| {
                DrawingError(format!(
                    "leader text {target:?}: expected existing leader text annotation"
                ))
            })?;
        *slot = DrawingAnnotationDefinition::LeaderText(Box::new(leader));
        Ok(())
    }

    /// Delete a leader text note by name from the specified sheet.
    pub fn delete_leader_text(&mut self, sheet: usize, name: &str) -> Result<bool, DrawingError> {
        let sheet_recipe = self.sheet_mut(sheet)?;
        let before = sheet_recipe.annotations.len();
        sheet_recipe.annotations.retain(|ann| {
            !matches!(ann, DrawingAnnotationDefinition::LeaderText(existing) if existing.name == name)
        });
        Ok(sheet_recipe.annotations.len() < before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leader_text_crud_and_terminator_update() {
        let mut doc = DrawingDocument::new();
        let sheet = doc.active_sheet();
        let leader = DrawingLeaderTextDefinition::new(
            "",
            Some("VIEW1".into()),
            vec![[100.0, 120.0], [130.0, 145.0], [160.0, 145.0]],
            "Inspect tip",
        );
        let name = doc.add_leader_text(sheet, leader).expect("add leader");
        assert_eq!(name, "LEADER:1");
        let list = doc.leader_texts_on_sheet(sheet);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].segment_count(), 2);
        assert_eq!(list[0].arrowhead_style, DrawingArrowheadStyle::ByStyle);
        assert!(list[0].unit_attributes.use_standards_notation);

        let mut updated = list[0].clone();
        updated.arrowhead_style = DrawingArrowheadStyle::Circle;
        updated.text = "Inspect edge updated".into();
        doc.update_leader_text(sheet, updated).expect("update");
        let stored = doc.leader_texts_on_sheet(sheet)[0];
        assert_eq!(stored.arrowhead_style, DrawingArrowheadStyle::Circle);
        assert_eq!(stored.text, "Inspect edge updated");

        assert!(doc.delete_leader_text(sheet, &name).expect("delete"));
        assert!(doc.leader_texts_on_sheet(sheet).is_empty());
    }
}
