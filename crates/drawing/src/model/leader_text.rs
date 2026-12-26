// SPDX-License-Identifier: GPL-2.0-only
//! Persisted drawing leader text notes and document operations.
use super::{
    DrawingAnnotationDefinition, DrawingArrowheadStyle, DrawingDocument, DrawingError,
    DrawingLeaderUnitAttributes, DrawingTextStyleRun, text_note::resolved_runs,
    validation::require_label,
};
use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<DrawingTextStyleRun>,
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
            runs: Vec::new(),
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

    /// The pieces of the text with the values of the sheet properties.
    /// Example: a run `"Sheet <Sheet Number>"` on the first sheet gives a run `"Sheet 1"`.
    pub fn resolved_runs(
        &self,
        drawing: &DrawingDocument,
        sheet: usize,
    ) -> Vec<DrawingTextStyleRun> {
        resolved_runs((&self.runs, &self.text), drawing, sheet)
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
#[path = "leader_text_tests.rs"]
mod tests;

impl DrawingDocument {
    /// The name of the leader text of the active sheet whose line is nearest to a point.
    ///
    /// # Example
    /// ```
    /// let drawing = oblikovati_drawing::DrawingDocument::new();
    /// assert!(drawing.leader_text_at([10.0, 10.0], 2.0).is_none());
    /// ```
    pub fn leader_text_at(&self, at_mm: [f64; 2], reach_mm: f64) -> Option<&str> {
        let sheet = self.sheets().get(self.active_sheet())?;
        let leaders = sheet.annotations.iter().filter_map(|own| match own {
            DrawingAnnotationDefinition::LeaderText(leader) => Some(leader),
            _ => None,
        });
        let gaps = leaders.map(|leader| {
            let lines = leader.points_mm.windows(2);
            let gap = lines.map(|ends| distance_to_line(at_mm, ends[0], ends[1]));
            (gap.fold(f64::INFINITY, f64::min), leader)
        });
        let nearest = gaps.min_by(|a, b| a.0.total_cmp(&b.0));
        let near = nearest.filter(|(gap, _)| *gap <= reach_mm)?;
        Some(&near.1.name)
    }
}

/// The distance between a point and the nearest point of a line with two ends.
pub(super) fn distance_to_line(at: [f64; 2], from: [f64; 2], to: [f64; 2]) -> f64 {
    let along = [0, 1].map(|k| to[k] - from[k]);
    let square = along[0] * along[0] + along[1] * along[1];
    let share = if square > 0.0 {
        let dot = (at[0] - from[0]) * along[0] + (at[1] - from[1]) * along[1];
        (dot / square).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let gap = [0, 1].map(|k| from[k] + share * along[k] - at[k]);
    gap[0].hypot(gap[1])
}
