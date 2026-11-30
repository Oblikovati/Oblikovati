// SPDX-License-Identifier: GPL-2.0-only
use crate::HeadSketchEdit;
use oblikovati_gui::GuiSketchConstraint;
use oblikovati_model::sketch::SketchEntityId;
use std::collections::BTreeSet;

pub(crate) struct SketchGeometricState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub choice: GuiSketchConstraint,
    pub midpoint_lines: BTreeSet<SketchEntityId>,
    pub shift_held: bool,
    pub hovered_ellipse: Option<SketchEntityId>,
}

use crate::sketch_operands as operands;
use oblikovati_api::{types::*, wire::AddConstraintArgs};
use oblikovati_model::sketch::Sketch2D;
use oblikovati_session::selection::SketchPick;
use operands::OperandCategory::{Circular, Elliptical, Line, Point, Spline};

pub(crate) fn accepts(choice: GuiSketchConstraint, kind: &SketchEntityKind) -> bool {
    match choice {
        GuiSketchConstraint::Parallel
        | GuiSketchConstraint::Perpendicular
        | GuiSketchConstraint::Collinear => {
            matches!(operands::category(kind), Some(Line | Elliptical))
        }
        GuiSketchConstraint::Concentric => {
            matches!(operands::category(kind), Some(Circular | Elliptical))
        }
        GuiSketchConstraint::Equal => matches!(operands::category(kind), Some(Line | Circular)),
        GuiSketchConstraint::Tangent => {
            matches!(operands::category(kind), Some(Line | Circular | Elliptical))
        }
        GuiSketchConstraint::Smooth => {
            matches!(operands::category(kind), Some(Line | Circular | Spline))
        }
        GuiSketchConstraint::Symmetric => {
            matches!(operands::category(kind), Some(Point | Line | Circular))
        }
        GuiSketchConstraint::Horizontal | GuiSketchConstraint::Vertical => {
            matches!(operands::category(kind), Some(Point | Line | Elliptical))
        }
        _ => matches!(
            (choice, operands::category(kind)),
            (_, Some(Point | Line))
                | (GuiSketchConstraint::Coincident, Some(Circular))
                | (GuiSketchConstraint::Fix, Some(Circular | Spline))
        ),
    }
}
pub(crate) fn prompt_for(choice: GuiSketchConstraint, pick_count: usize) -> &'static str {
    let has_pick = pick_count > 0;
    match choice {
        GuiSketchConstraint::Horizontal | GuiSketchConstraint::Vertical if has_pick => {
            "Select second point. Escape cancels."
        }
        GuiSketchConstraint::Horizontal | GuiSketchConstraint::Vertical => {
            "Select a line or two points (hold Shift to switch modes). Escape cancels."
        }
        GuiSketchConstraint::Parallel
        | GuiSketchConstraint::Perpendicular
        | GuiSketchConstraint::Collinear
            if has_pick =>
        {
            "Select second line or ellipse axis. Escape cancels."
        }
        GuiSketchConstraint::Parallel
        | GuiSketchConstraint::Perpendicular
        | GuiSketchConstraint::Collinear => "Select first line or ellipse axis. Escape cancels.",
        GuiSketchConstraint::Equal if has_pick => {
            "Select second line, circle or arc. Escape cancels."
        }
        GuiSketchConstraint::Equal => "Select first line, circle or arc. Escape cancels.",
        GuiSketchConstraint::Concentric if has_pick => {
            "Select second arc, circle, or ellipse. Escape cancels."
        }
        GuiSketchConstraint::Concentric => "Select first arc, circle, or ellipse. Escape cancels.",
        GuiSketchConstraint::Tangent | GuiSketchConstraint::Smooth if has_pick => {
            "Select second curve. Escape cancels."
        }
        GuiSketchConstraint::Tangent | GuiSketchConstraint::Smooth => {
            "Select first curve. Escape cancels."
        }
        GuiSketchConstraint::Symmetric => match pick_count {
            0 => "Select first sketch element. Escape cancels.",
            1 => "Select second sketch element. Escape cancels.",
            _ => "Select symmetry line. Escape cancels.",
        },
        GuiSketchConstraint::Fix => "Select a curve or point to fix. Escape cancels.",
        GuiSketchConstraint::Coincident if has_pick => {
            "Select second curve or point. Escape cancels."
        }
        GuiSketchConstraint::Coincident => "Select first curve or point. Escape cancels.",
    }
}
impl SketchGeometricState {
    pub(crate) fn prompt(&self, pick_count: usize) -> &'static str {
        prompt_for(self.choice, pick_count)
    }
    pub(crate) fn request(
        &self,
        sketch: &Sketch2D,
        picks: &[SketchPick],
        index: i64,
    ) -> Result<Vec<AddConstraintArgs>, String> {
        let operands = operands::resolve(sketch, picks)?;
        let points = operands::ids(&operands, Point);
        let lines = operands::ids(&operands, Line);
        let circular = operands::ids(&operands, Circular);
        let elliptical = operands::ids(&operands, Elliptical);
        let splines = operands::ids(&operands, Spline);
        if self.choice == GuiSketchConstraint::Fix {
            return fixed_point_requests(sketch, &points, &lines, &circular, &splines, index);
        }
        if matches!(
            self.choice,
            GuiSketchConstraint::Horizontal | GuiSketchConstraint::Vertical
        ) && let Some(ellipse) = elliptical.first()
        {
            let kind = if self.choice == GuiSketchConstraint::Horizontal {
                GEO_CONSTRAINT_HORIZONTAL
            } else {
                GEO_CONSTRAINT_VERTICAL
            };
            return Ok(vec![AddConstraintArgs {
                sketch_index: index,
                kind: kind.0.to_string(),
                entities: Some(vec![ellipse.0]),
                use_ellipse_major_axis: Some(std::boxed::Box::new(true)),
                ..Default::default()
            }]);
        }
        if self.choice == GuiSketchConstraint::Parallel {
            return Ok(axis_relation_requests(
                GEO_CONSTRAINT_PARALLEL,
                &operands,
                index,
            ));
        }
        if self.choice == GuiSketchConstraint::Perpendicular {
            return Ok(axis_relation_requests(
                GEO_CONSTRAINT_PERPENDICULAR,
                &operands,
                index,
            ));
        }
        if self.choice == GuiSketchConstraint::Collinear {
            return Ok(axis_relation_requests(
                GEO_CONSTRAINT_COLLINEAR,
                &operands,
                index,
            ));
        }
        let centered: Vec<SketchEntityId> = operands
            .iter()
            .filter(|operand| matches!(operand.category, Circular | Elliptical))
            .map(|operand| operand.id)
            .collect();
        let recipe = match self.choice {
            GuiSketchConstraint::Horizontal | GuiSketchConstraint::Vertical => {
                self.alignment_recipe(&points, &lines)
            }
            GuiSketchConstraint::Coincident => self.coincident_recipe(&points, &lines, &circular),
            GuiSketchConstraint::Perpendicular | GuiSketchConstraint::Collinear => {
                self.line_pair_recipe(&lines)
            }
            GuiSketchConstraint::Concentric => pair_recipe(GEO_CONSTRAINT_CONCENTRIC, &centered),
            GuiSketchConstraint::Equal | GuiSketchConstraint::Tangent => {
                curve_relation_recipe(self.choice, &lines, &circular, &elliptical)
            }
            GuiSketchConstraint::Smooth => smooth_recipe(&operands),
            GuiSketchConstraint::Symmetric => symmetric_recipe(&operands),
            GuiSketchConstraint::Fix | GuiSketchConstraint::Parallel => None,
        };
        Ok(recipe
            .into_iter()
            .map(|(kind, entities)| AddConstraintArgs {
                sketch_index: index,
                kind: kind.0.to_string(),
                entities: Some(entities),
                ..Default::default()
            })
            .collect())
    }
    fn alignment_recipe(
        &self,
        points: &[SketchEntityId],
        lines: &[SketchEntityId],
    ) -> Option<(GeometricConstraintKind, Vec<u64>)> {
        let kind = match self.choice {
            GuiSketchConstraint::Horizontal => GEO_CONSTRAINT_HORIZONTAL,
            GuiSketchConstraint::Vertical => GEO_CONSTRAINT_VERTICAL,
            _ => return None,
        };
        if let Some(line) = lines
            .iter()
            .find(|line| !self.midpoint_lines.contains(line))
        {
            return Some((kind, vec![line.0]));
        }
        let [first, second, ..] = points else {
            return None;
        };
        Some((kind, vec![first.0, second.0]))
    }
    fn line_pair_recipe(
        &self,
        lines: &[SketchEntityId],
    ) -> Option<(GeometricConstraintKind, Vec<u64>)> {
        let kind = match self.choice {
            GuiSketchConstraint::Parallel => GEO_CONSTRAINT_PARALLEL,
            GuiSketchConstraint::Perpendicular => GEO_CONSTRAINT_PERPENDICULAR,
            GuiSketchConstraint::Collinear => GEO_CONSTRAINT_COLLINEAR,
            _ => return None,
        };
        pair_recipe(kind, lines)
    }
    fn coincident_recipe(
        &self,
        points: &[SketchEntityId],
        lines: &[SketchEntityId],
        circular: &[SketchEntityId],
    ) -> Option<(GeometricConstraintKind, Vec<u64>)> {
        if let [first, second, ..] = points {
            return Some((GEO_CONSTRAINT_COINCIDENT, vec![first.0, second.0]));
        }
        let point = points.first()?;
        // Go applyCoincident gives a selected line priority over another circular operand.
        if let Some(line) = lines.first() {
            let kind = if self.midpoint_lines.contains(line) {
                GEO_CONSTRAINT_MIDPOINT
            } else {
                GEO_CONSTRAINT_POINT_ON_LINE
            };
            return Some((kind, vec![point.0, line.0]));
        }
        let circle = circular.first()?;
        Some((GEO_CONSTRAINT_POINT_ON_CIRCLE, vec![point.0, circle.0]))
    }
}

pub(crate) fn line_midpoint(
    sketch: &Sketch2D,
    entity: SketchEntityId,
) -> Result<Option<[f64; 2]>, String> {
    if sketch
        .entity_kind(entity)
        .map_err(|cause| cause.to_string())?
        != SKETCH_ENTITY_LINE
    {
        return Ok(None);
    }
    let line = sketch.line(entity).map_err(|cause| cause.to_string())?;
    let first = sketch
        .point(line.endpoints[0])
        .map_err(|cause| cause.to_string())?
        .position;
    let last = sketch
        .point(line.endpoints[1])
        .map_err(|cause| cause.to_string())?
        .position;
    Ok(Some(std::array::from_fn(|axis| {
        first[axis].midpoint(last[axis])
    })))
}
pub(crate) fn wire_sketch_index(
    sketches: &oblikovati_model::document_sketch::DocumentSketches,
    sketch: oblikovati_model::document_sketch::DocumentSketchId,
) -> Result<i64, String> {
    let index = sketches
        .sketches()
        .iter()
        .position(|placed| placed.id() == sketch)
        .ok_or_else(|| format!("constraint sketch {sketch:?}: expected a current sketch index"))?;
    i64::try_from(index).map_err(|_| format!("sketch index {index}: expected an i64 index"))
}

fn fixed_point_requests(
    sketch: &Sketch2D,
    points: &[SketchEntityId],
    lines: &[SketchEntityId],
    circular: &[SketchEntityId],
    splines: &[SketchEntityId],
    index: i64,
) -> Result<Vec<AddConstraintArgs>, String> {
    let mut fixed = points.to_vec();
    for line in lines {
        fixed.extend(
            sketch
                .line(*line)
                .map_err(|cause| cause.to_string())?
                .endpoints,
        );
    }
    for spline in splines {
        fixed.extend(
            sketch
                .spline(*spline)
                .map_err(|cause| cause.to_string())?
                .points()
                .iter()
                .copied(),
        );
    }
    let mut seen = BTreeSet::new();
    let unique: Vec<_> = fixed
        .into_iter()
        .filter(|point| seen.insert(*point))
        .collect();
    let unfixed: Vec<_> = unique
        .iter()
        .copied()
        .filter(|point| !point_already_fixed(sketch, *point))
        .collect();
    let chosen = if unfixed.is_empty() { unique } else { unfixed };
    let mut requests: Vec<_> = chosen
        .into_iter()
        .map(|point| AddConstraintArgs {
            sketch_index: index,
            kind: GEO_CONSTRAINT_FIX.0.to_string(),
            entities: Some(vec![point.0]),
            ..Default::default()
        })
        .collect();
    for curve in circular {
        if sketch.circle(*curve).is_ok() && seen.insert(*curve) {
            requests.push(AddConstraintArgs {
                sketch_index: index,
                kind: GEO_CONSTRAINT_FIX.0.to_string(),
                entities: Some(vec![curve.0]),
                ..Default::default()
            });
        }
    }
    Ok(requests)
}

fn axis_relation_requests(
    kind: GeometricConstraintKind,
    operands: &[operands::SketchOperand],
    index: i64,
) -> Vec<AddConstraintArgs> {
    let axes: Vec<_> = operands
        .iter()
        .filter(|op| matches!(op.category, Line | Elliptical))
        .take(2)
        .collect();
    let [first, second] = axes.as_slice() else {
        return Vec::new();
    };
    let has_ellipse = first.category == Elliptical || second.category == Elliptical;
    vec![AddConstraintArgs {
        sketch_index: index,
        kind: kind.0.to_string(),
        entities: Some(vec![first.id.0, second.id.0]),
        use_ellipse_one_major_axis: has_ellipse.then(|| std::boxed::Box::new(true)),
        use_ellipse_two_major_axis: has_ellipse.then(|| std::boxed::Box::new(true)),
        ..Default::default()
    }]
}

fn pair_recipe(
    kind: GeometricConstraintKind,
    entities: &[SketchEntityId],
) -> Option<(GeometricConstraintKind, Vec<u64>)> {
    let [first, second, ..] = entities else {
        return None;
    };
    Some((kind, vec![first.0, second.0]))
}
fn curve_relation_recipe(
    choice: GuiSketchConstraint,
    lines: &[SketchEntityId],
    circular: &[SketchEntityId],
    elliptical: &[SketchEntityId],
) -> Option<(GeometricConstraintKind, Vec<u64>)> {
    match choice {
        GuiSketchConstraint::Equal if lines.len() >= 2 => {
            pair_recipe(GEO_CONSTRAINT_EQUAL_LENGTH, lines)
        }
        GuiSketchConstraint::Equal => pair_recipe(GEO_CONSTRAINT_EQUAL_RADIUS, circular),
        GuiSketchConstraint::Concentric => pair_recipe(GEO_CONSTRAINT_CONCENTRIC, circular),
        GuiSketchConstraint::Tangent if !lines.is_empty() && !circular.is_empty() => {
            Some((GEO_CONSTRAINT_TANGENT, vec![lines[0].0, circular[0].0]))
        }
        GuiSketchConstraint::Tangent if !lines.is_empty() && !elliptical.is_empty() => {
            Some((GEO_CONSTRAINT_TANGENT, vec![lines[0].0, elliptical[0].0]))
        }
        GuiSketchConstraint::Tangent => pair_recipe(GEO_CONSTRAINT_TANGENT, circular),
        _ => None,
    }
}
fn point_already_fixed(sketch: &Sketch2D, point: SketchEntityId) -> bool {
    sketch.constraints().iter().any(|c| match &c.relation {
        oblikovati_model::sketch::PlanarConstraint::Fix { point: id, .. } => *id == point,
        oblikovati_model::sketch::PlanarConstraint::Ground { points } => {
            points.iter().any(|p| p.id == point)
        }
        _ => false,
    })
}

fn smooth_recipe(
    operands: &[operands::SketchOperand],
) -> Option<(GeometricConstraintKind, Vec<u64>)> {
    let [first, second, ..] = operands else {
        return None;
    };
    let has_spline = first.category == Spline || second.category == Spline;
    has_spline.then(|| (GEO_CONSTRAINT_SMOOTH, vec![first.id.0, second.id.0]))
}

fn symmetric_recipe(
    operands: &[operands::SketchOperand],
) -> Option<(GeometricConstraintKind, Vec<u64>)> {
    let [first, second, axis, ..] = operands else {
        return None;
    };
    if axis.category != Line {
        return None;
    }
    let valid = matches!(
        (first.category, second.category),
        (Point, Point) | (Line, Line) | (Circular, Circular) | (Point, Line) | (Line, Point)
    );
    valid.then(|| {
        (
            GEO_CONSTRAINT_SYMMETRY,
            vec![first.id.0, second.id.0, axis.id.0],
        )
    })
}
