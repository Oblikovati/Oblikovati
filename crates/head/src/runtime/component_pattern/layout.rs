// SPDX-License-Identifier: GPL-2.0-only
//! The inputs of the pattern window as a layout, and a saved layout as inputs (#4433).

use super::PatternWindow;
use crate::runtime::{DesktopRuntime, relationships::value_text};
use oblikovati_api::{types::Matrix, wire::ConstraintGeomRef};
use oblikovati_gui::{GuiPatternMode, GuiRelationshipSide};
use oblikovati_workspace::{DocumentFiles, PatternLayout};

/// The layout and the places of its copies, or why there are none yet. An empty reason tells that
/// a selection is missing.
pub(super) type Solved = Result<(PatternLayout, Vec<Matrix>), String>;

/// More copies than this make the program stop for a long time.
const MOST_ELEMENTS: f64 = 1000.0;

fn apply_circle_draft(
    draft: &mut oblikovati_gui::GuiPatternDraft,
    reversed: bool,
    count: i64,
    angle: f64,
    fitted: bool,
    keeps_orientation: bool,
) {
    (draft.mode, draft.reversed[2], draft.counts[2]) =
        (GuiPatternMode::Circular, reversed, count.to_string());
    (draft.angle, draft.fitted, draft.keeps_orientation) =
        (value_text(angle, "deg"), fitted, keeps_orientation);
}

fn reference(side: &GuiRelationshipSide) -> ConstraintGeomRef {
    ConstraintGeomRef {
        occurrence: side.component,
        entity: side.entity.clone(),
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn read_layout(
        &mut self,
        window: &mut PatternWindow,
        layout: &PatternLayout,
    ) -> Result<(), String> {
        match layout {
            PatternLayout::Rectangular { .. } => self.read_rectangle(window, layout),
            PatternLayout::Circular { .. } => self.read_circle(window, layout),
            PatternLayout::Associative { component, feature } => {
                window.draft.mode = GuiPatternMode::Associative;
                let key = (*component, *feature);
                let name = self.workspace.part_pattern_name(window.assembly, key);
                // The user can select another pattern when this one is lost.
                window.followed = name.ok().map(|name| (key, name));
                Ok(())
            }
        }
    }

    fn read_rectangle(
        &mut self,
        window: &mut PatternWindow,
        layout: &PatternLayout,
    ) -> Result<(), String> {
        let PatternLayout::Rectangular {
            along,
            reversed,
            counts,
            spacings,
        } = layout
        else {
            return Err(format!("{layout:?}: expected a rectangular pattern"));
        };
        for i in 0..2 {
            let params = (reversed[i], counts[i], spacings[i]);
            self.read_rectangle_axis(window, i, along[i].as_ref(), params)?;
        }
        Ok(())
    }

    fn read_rectangle_axis(
        &mut self,
        window: &mut PatternWindow,
        index: usize,
        along: Option<&ConstraintGeomRef>,
        (reversed, count, spacing): (bool, i64, f64),
    ) -> Result<(), String> {
        window.directions[index] = self.saved_opt_side(along)?;
        window.draft.reversed[index] = reversed;
        window.draft.counts[index] = count.to_string();
        window.draft.spacings[index] = value_text(spacing, "mm");
        Ok(())
    }

    fn read_circle(
        &mut self,
        window: &mut PatternWindow,
        layout: &PatternLayout,
    ) -> Result<(), String> {
        let PatternLayout::Circular {
            axis,
            reversed,
            count,
            angle,
            fitted,
            radius_point,
        } = layout
        else {
            return Err(format!("{layout:?}: expected a circular pattern"));
        };
        let params = (*reversed, *count, *angle, *fitted, radius_point.is_some());
        self.apply_circle_layout(window, axis, radius_point.as_ref(), params)
    }

    fn apply_circle_layout(
        &mut self,
        window: &mut PatternWindow,
        axis: &ConstraintGeomRef,
        radius_point: Option<&ConstraintGeomRef>,
        (reversed, count, angle, fitted, has_radius): (bool, i64, f64, bool, bool),
    ) -> Result<(), String> {
        apply_circle_draft(
            &mut window.draft,
            reversed,
            count,
            angle,
            fitted,
            has_radius,
        );
        window.directions[2] = Some(self.saved_side(axis)?);
        window.radius_point = self.saved_opt_side(radius_point)?;
        Ok(())
    }

    fn saved_opt_side(
        &mut self,
        side: Option<&ConstraintGeomRef>,
    ) -> Result<Option<GuiRelationshipSide>, String> {
        side.map(|s| self.saved_side(s)).transpose()
    }

    pub(super) fn solve_pattern(&mut self) {
        let Some(window) = self.frame.pattern.clone() else {
            return;
        };
        let solved = self.solved_pattern(&window);
        if let Some(window) = &mut self.frame.pattern {
            window.solved = solved;
        }
    }

    fn solved_pattern(&mut self, window: &PatternWindow) -> Solved {
        if window.seeds.is_empty() {
            return Err(String::new());
        }
        let layout = match window.draft.mode {
            GuiPatternMode::Associative => {
                let ((component, feature), _) = window.followed.clone().ok_or_else(String::new)?;
                PatternLayout::Associative { component, feature }
            }
            GuiPatternMode::Rectangular => self.rectangular_layout(window)?,
            GuiPatternMode::Circular => self.circular_layout(window)?,
        };
        let assembly = window.assembly;
        let seeds = window.seed_ids();
        let places = self.workspace.pattern_places(assembly, &seeds, &layout);
        let places = places.map_err(|cause| cause.to_string())?;
        // The arrows start at the first component.
        Ok((layout, places.into_iter().next().unwrap_or_default()))
    }

    fn rectangular_layout(&self, window: &PatternWindow) -> Result<PatternLayout, String> {
        let draft = &window.draft;
        let along = [0, 1].map(|i| window.directions[i].as_ref().map(reference));
        if along[0].is_none() {
            return Err(String::new());
        }
        let (row_count, row_spacing) = self.rectangular_row_step(window, along[1].is_some())?;
        Ok(PatternLayout::Rectangular {
            along,
            reversed: [draft.reversed[0], draft.reversed[1]],
            counts: [self.pattern_count(window, 0)?, row_count],
            spacings: [
                self.pattern_value(window, &draft.spacings[0], "mm")?,
                row_spacing,
            ],
        })
    }

    fn rectangular_row_step(
        &self,
        window: &PatternWindow,
        has_rows: bool,
    ) -> Result<(i64, f64), String> {
        if !has_rows {
            return Ok((1, 0.0));
        }
        let count = self.pattern_count(window, 1)?;
        let spacing = self.pattern_value(window, &window.draft.spacings[1], "mm")?;
        Ok((count, spacing))
    }

    fn circular_layout(&self, window: &PatternWindow) -> Result<PatternLayout, String> {
        let draft = &window.draft;
        let axis = window.directions[2].as_ref();
        let radius_point = match (draft.keeps_orientation, &window.radius_point) {
            (true, None) => return Err(String::new()),
            (true, Some(point)) => Some(reference(point)),
            (false, _) => None,
        };
        Ok(PatternLayout::Circular {
            axis: reference(axis.ok_or_else(String::new)?),
            reversed: draft.reversed[2],
            count: self.pattern_count(window, 2)?,
            angle: self.pattern_value(window, &draft.angle, "deg")?,
            fitted: draft.fitted,
            radius_point,
        })
    }

    fn pattern_value(&self, window: &PatternWindow, text: &str, unit: &str) -> Result<f64, String> {
        let value = self
            .workspace
            .assembly_quantity(window.assembly, text, unit);
        value.map_err(|cause| cause.to_string())
    }

    fn pattern_count(&self, window: &PatternWindow, index: usize) -> Result<i64, String> {
        let text = &window.draft.counts[index];
        let count = self.pattern_value(window, text, "ul")?;
        if count < 1.0 || count.fract() != 0.0 || count > MOST_ELEMENTS {
            return Err(format!(
                "count {text:?}: expected a whole number in 1..={MOST_ELEMENTS}"
            ));
        }
        Ok(count as i64)
    }
}
