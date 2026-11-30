// SPDX-License-Identifier: GPL-2.0-only
//! Atomic 2D sketch curve extend mutations validated through the sketch recipe.
use super::{Sketch2D, SketchEntityEditError, SketchEntityId, SketchLineEnd, require_position};
use crate::identity::RecipeIdError;

/// A planned curve extend operation expressed in sketch coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SketchExtendEdit {
    ExtendLine {
        line: SketchEntityId,
        end: SketchLineEnd,
        position: [f64; 2],
    },
    ExtendArc {
        arc: SketchEntityId,
        replace_start: bool,
        position: [f64; 2],
    },
}

impl Sketch2D {
    /// Apply a planned extend edit atomically and prune orphaned defining points.
    /// Example: `sketch.apply_extend_edit(&edit, &mut reserve)?;`.
    pub fn apply_extend_edit(
        &mut self,
        edit: &SketchExtendEdit,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<(), SketchEntityEditError> {
        let mut candidate = self.clone();
        match *edit {
            SketchExtendEdit::ExtendLine {
                line,
                end,
                position,
            } => {
                candidate.replace_line_endpoint(line, end, position, reserve)?;
            }
            SketchExtendEdit::ExtendArc {
                arc,
                replace_start,
                position,
            } => {
                candidate.arc(arc).map_err(SketchEntityEditError::Sketch)?;
                require_position(position).map_err(SketchEntityEditError::Sketch)?;
                let point_id = candidate.reserve_edit_identities(1, reserve)?[0];
                candidate
                    .add_defining_point(point_id, position)
                    .map_err(SketchEntityEditError::Sketch)?;
                candidate
                    .rewire_arc_endpoint(arc, replace_start, point_id)
                    .map_err(SketchEntityEditError::Sketch)?;
            }
        }
        candidate
            .prune_orphan_defining_points()
            .map_err(SketchEntityEditError::Sketch)?;
        let validated =
            Self::from_recipe(&candidate.recipe()).map_err(SketchEntityEditError::Sketch)?;
        *self = validated;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn next_id(counter: &mut u64) -> impl FnMut() -> Result<SketchEntityId, RecipeIdError> + '_ {
        move || {
            *counter += 1;
            Ok(SketchEntityId(*counter))
        }
    }

    #[test]
    fn extend_line_rewires_end_and_prunes_orphan_defining_point() {
        let mut sketch = Sketch2D::default();
        let start = SketchEntityId(1);
        let end = SketchEntityId(2);
        let line = SketchEntityId(3);
        sketch.add_defining_point(start, [0., 0.]).unwrap();
        sketch.add_defining_point(end, [0.8511, 0.]).unwrap();
        sketch.add_line(line, [start, end]).unwrap();
        let mut ids = 10;
        sketch
            .apply_extend_edit(
                &SketchExtendEdit::ExtendLine {
                    line,
                    end: SketchLineEnd::Last,
                    position: [1.2767, 0.],
                },
                &mut next_id(&mut ids),
            )
            .unwrap();
        assert_eq!(sketch.lines().len(), 1);
        assert!(sketch.point(end).is_err());
        let new_end = sketch.lines()[0].endpoints[1];
        assert_eq!(sketch.point(new_end).unwrap().position, [1.2767, 0.]);
    }

    #[test]
    fn extend_arc_advances_endpoint_and_keeps_center_and_radius() {
        let mut sketch = Sketch2D::default();
        let center = SketchEntityId(1);
        let start = SketchEntityId(2);
        let end = SketchEntityId(3);
        let arc = SketchEntityId(4);
        let r = 0.475055_f64;
        let a = (-188.83_f64).to_radians();
        let target = (-218.15_f64).to_radians();
        sketch.add_defining_point(center, [0., 0.]).unwrap();
        sketch.add_defining_point(start, [r, 0.]).unwrap();
        sketch
            .add_defining_point(end, [r * a.cos(), r * a.sin()])
            .unwrap();
        sketch.add_arc(arc, center, [start, end], false).unwrap();
        let mut ids = 10;
        let new_pos = [r * target.cos(), r * target.sin()];
        sketch
            .apply_extend_edit(
                &SketchExtendEdit::ExtendArc {
                    arc,
                    replace_start: false,
                    position: new_pos,
                },
                &mut next_id(&mut ids),
            )
            .unwrap();
        assert_eq!(sketch.arcs().len(), 1);
        assert_eq!(sketch.arcs()[0].center, center);
        assert!(sketch.point(end).is_err());
        let new_end = sketch.arcs()[0].end;
        let got = sketch.point(new_end).unwrap().position;
        assert!((got[0] - new_pos[0]).abs() < 1e-12);
        assert!((got[1] - new_pos[1]).abs() < 1e-12);
    }
}
