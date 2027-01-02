// SPDX-License-Identifier: GPL-2.0-only
//! The 2D sketch tools that change or continue the geometry of the sketch.

use super::{
    SketchToolKind,
    chamfer_shape::{corner_size, lines_at_corner},
    fillet_memory::{FilletAnchor, equal_fillet, has_own_radius},
    tool_recipe::{SketchToolRecipe, ToolEntity, ToolPoint},
};
use crate::{
    kernel::planar_curve::{
        MartensiteSketchConstruction,
        sketch::{
            default_extend_options, default_split_options, default_trim_options,
            plan_sketch_extend, plan_sketch_split, plan_sketch_trim,
        },
    },
    sketch::{
        PlanarConstraint, Sketch2D, SketchArcLineFillet, SketchConstraintId,
        SketchConstructionPolicy, SketchCornerEdit, SketchCornerSize, SketchCurveFormat,
        SketchEntityId, SketchError, SketchLineEnd, SketchPointInput, SketchPrimitiveCreation,
        SketchSelectionTransform, SketchSplineKind, SketchTFillet, SketchTangentArc,
        SketchTangentCircle, append_primitive, entity_id,
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_api::types::{
    SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET, SplineFitMethod,
};
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use oblikovati_parameters::ParameterSheet;

/// One edit of the sketch, with evaluated picks.
pub(super) struct SketchModification<'a> {
    pub recipe: &'a SketchToolRecipe,
    pub points: Vec<ToolPoint>,
    pub entities: Vec<ToolEntity>,
    pub sheet: &'a ParameterSheet,
    pub fillet_anchor: Option<FilletAnchor>,
    pub sketch: &'a mut Sketch2D,
    pub ids: &'a mut RecipeIdAllocator,
}

fn invalid(cause: SketchError) -> DomainError {
    cause.into_domain_error()
}

impl SketchModification<'_> {
    /// Apply the edit; returns the entities that it made or changed.
    pub(super) fn apply(mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        use SketchToolKind as K;
        match self.recipe.kind {
            K::Trim => self.trim(),
            K::Extend => self.extend(),
            K::Split => self.split(),
            K::SplineInsertPoint => self.insert_spline_point(),
            K::Fillet => self.fillet(),
            K::Chamfer => self.chamfer(),
            K::Rotate | K::Scale | K::Stretch => self.change_places(),
            K::Spline | K::SplineControlVertex => self.spline(),
            K::TangentArc => self.tangent_arc(),
            K::TangentCircle => self.tangent_circle(),
            K::Construction => self.toggle(SketchCurveFormat::Construction),
            K::Centerline => self.toggle(SketchCurveFormat::Centerline),
            K::Format => self.format(),
            K::CloseLoop => self.close_loop(),
            other => Err(self.changes_nothing(other)),
        }
    }

    fn change_places(mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        match self.recipe.kind {
            SketchToolKind::Rotate => self.rotate(),
            SketchToolKind::Scale => self.scale(),
            _ => self.stretch(),
        }
    }

    fn changes_nothing(&self, kind: SketchToolKind) -> DomainError {
        let expected = format!("a tool that changes the sketch, got {kind:?}");
        self.recipe.refused(&expected)
    }

    pub(super) fn ids(&self) -> Vec<SketchEntityId> {
        self.entities.iter().map(|entity| entity.id).collect()
    }

    pub(super) fn entity(&self, index: usize) -> Result<ToolEntity, DomainError> {
        self.entities.get(index).copied().ok_or_else(|| {
            self.recipe.refused(&format!(
                "at least {} selected entities, got {}",
                index + 1,
                self.entities.len()
            ))
        })
    }

    /// The picked position tells which part of the curve the user wants.
    pub(super) fn picked(&self, index: usize) -> Result<(SketchEntityId, [f64; 2]), DomainError> {
        let entity = self.entity(index)?;
        let expected = "an entity with its picked position \"id@x,y\"";
        let at = entity.at.ok_or_else(|| self.recipe.refused(expected))?;
        Ok((entity.id, at))
    }

    fn trim(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let (curve, at) = self.picked(0)?;
        let plan = plan_sketch_trim(self.sketch, curve, at, default_trim_options())
            .map_err(|cause| self.recipe.refused(&cause.to_string()))?
            .ok_or_else(|| self.recipe.refused("a curve that another curve crosses"))?;
        let ids = &mut *self.ids;
        self.sketch
            .apply_trim_edit(&plan, &mut || entity_id(ids))
            .map(|report| report.created_curves)
            .map_err(|cause| self.recipe.refused(&cause.to_string()))
    }

    fn extend(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let (curve, at) = self.picked(0)?;
        let plan = plan_sketch_extend(self.sketch, curve, at, default_extend_options())
            .map_err(|cause| self.recipe.refused(&cause.to_string()))?
            .ok_or_else(|| self.recipe.refused("a curve that can reach another curve"))?;
        let ids = &mut *self.ids;
        self.sketch
            .apply_extend_edit(&plan, &mut || entity_id(ids))
            .map(|()| vec![curve])
            .map_err(|cause| self.recipe.refused(&cause.to_string()))
    }

    fn split(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let (curve, at) = self.picked(0)?;
        let plan = plan_sketch_split(self.sketch, curve, at, default_split_options())
            .map_err(|cause| self.recipe.refused(&cause.to_string()))?
            .ok_or_else(|| self.recipe.refused("a curve that another curve crosses"))?;
        let ids = &mut *self.ids;
        self.sketch
            .apply_split_edit(&plan.edit, &mut || entity_id(ids))
            .map(|report| report.created_curves)
            .map_err(|cause| self.recipe.refused(&cause.to_string()))
    }

    fn residual_bound(&self) -> Result<f64, DomainError> {
        SketchConstructionPolicy::default()
            .in_working_units(1.0)
            .map(|options| options.maximum_point_residual)
            .map_err(invalid)
    }

    fn chamfer(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let size = corner_size(self.recipe, self.sheet)?;
        let lines = self.corner_curves()?.map(|line| line.id);
        let ends = shared_line_ends(self.sketch, lines)
            .map_err(invalid)?
            .ok_or_else(|| self.recipe.refused("two lines that meet at a corner"))?;
        self.corner(lines, ends, size)
    }

    /// The two picked curves. A pick on the corner point gives this point two times, and the lines
    /// that end there are then the curves.
    fn corner_curves(&self) -> Result<[ToolEntity; 2], DomainError> {
        let [first, second] = [self.entity(0)?, self.entity(1)?];
        if first.id != second.id {
            return Ok([first, second]);
        }
        let lines = lines_at_corner(self.sketch, first.id)
            .ok_or_else(|| self.recipe.refused("a point where only two lines end"))?;
        Ok(lines.map(|id| ToolEntity { id, at: None }))
    }

    fn corner(
        &mut self,
        lines: [SketchEntityId; 2],
        ends: [SketchLineEnd; 2],
        size: SketchCornerSize,
    ) -> Result<Vec<SketchEntityId>, DomainError> {
        let bound = self.residual_bound()?;
        SketchCornerEdit {
            lines,
            ends,
            size,
            construction: self.recipe.construction,
        }
        .commit(self.sketch, &MartensiteSketchConstruction, bound, self.ids)
        .map(|blend| vec![blend])
        .map_err(invalid)
    }

    fn fillet(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let radius = self.recipe.value("primary", self.sheet)?;
        let [first, second] = self.corner_curves()?;
        let made = match (
            self.sketch.arc(first.id).is_ok(),
            self.sketch.arc(second.id).is_ok(),
        ) {
            (true, false) => self.arc_line_fillet(first.id, second.id, radius)?,
            (false, true) => self.arc_line_fillet(second.id, first.id, radius)?,
            (true, true) => return Err(self.recipe.refused("two lines, or an arc and a line")),
            (false, false) => self.line_fillet([first, second], radius)?,
        };
        self.link_session_fillet(&made, radius)?;
        Ok(made)
    }

    fn link_session_fillet(&mut self, made: &[SketchEntityId], r: f64) -> Result<(), DomainError> {
        let Some(&arc) = made.first().filter(|_| !has_own_radius(self.recipe)) else {
            return Ok(());
        };
        let Some(prev) = equal_fillet(self.fillet_anchor, self.sketch, (arc, r)) else {
            return Ok(());
        };
        let cid = SketchConstraintId(self.ids.allocate()?);
        let rel = PlanarConstraint::EqualRadius {
            curves: [prev, arc],
        };
        self.sketch.add_constraint(cid, rel).map_err(invalid)
    }

    fn line_fillet(
        &mut self,
        [first, second]: [ToolEntity; 2],
        radius: f64,
    ) -> Result<Vec<SketchEntityId>, DomainError> {
        let lines = [first.id, second.id];
        if let Some(ends) = shared_line_ends(self.sketch, lines).map_err(invalid)? {
            return self.corner(lines, ends, SketchCornerSize::Fillet(radius));
        }
        for (through, stem) in [(first, second), (second, first)] {
            let end = end_inside_line(self.sketch, stem.id, through.id).map_err(invalid)?;
            if let Some(stem_end) = end {
                return self.t_fillet(through, stem.id, stem_end, radius);
            }
        }
        Err(self
            .recipe
            .refused("two lines that meet at a corner or at a T junction"))
    }

    fn t_fillet(
        &mut self,
        through: ToolEntity,
        stem: SketchEntityId,
        stem_end: SketchLineEnd,
        radius: f64,
    ) -> Result<Vec<SketchEntityId>, DomainError> {
        let side = through.at.ok_or_else(|| {
            self.recipe
                .refused("the picked position on the through line")
        })?;
        let bound = self.residual_bound()?;
        let c = self.recipe.construction;
        let fillet = build_t_fillet(through.id, (stem, stem_end), side, radius, c);
        let arc = fillet.commit(self.sketch, &MartensiteSketchConstruction, bound, self.ids);
        arc.map(|id| vec![id]).map_err(invalid)
    }

    fn arc_line_fillet(
        &mut self,
        arc: SketchEntityId,
        line: SketchEntityId,
        radius: f64,
    ) -> Result<Vec<SketchEntityId>, DomainError> {
        let ends = shared_arc_line_ends(self.sketch, arc, line).map_err(invalid)?;
        let (ae, le) = ends.ok_or_else(|| {
            self.recipe
                .refused("an arc and a line that meet at one point")
        })?;
        let fillet = build_arc_line_fillet((arc, ae), (line, le), radius, self.recipe.construction);
        fillet
            .commit(self.sketch, self.ids)
            .map(|b| vec![b])
            .map_err(invalid)
    }

    pub(super) fn transform(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let transform = self.selection_transform()?;
        self.transform_by(transform)
    }

    pub(super) fn transform_by(
        &mut self,
        transform: SketchSelectionTransform,
    ) -> Result<Vec<SketchEntityId>, DomainError> {
        self.entity(0)?;
        let mut candidate = self.sketch.clone();
        let mut entities = self.ids();
        if self.recipe.copy {
            let ids = &mut *self.ids;
            let copied = candidate.copy_entities(&entities, [0.0; 2], &mut || entity_id(ids));
            let copied = copied.map_err(|cause| self.recipe.refused(&cause.to_string()))?;
            entities = copied.copies;
        }
        candidate
            .transform_entities(&entities, transform)
            .map_err(invalid)?;
        *self.sketch = candidate;
        Ok(entities)
    }

    fn selection_transform(&self) -> Result<SketchSelectionTransform, DomainError> {
        let base = self.point(0)?;
        Ok(match self.recipe.kind {
            SketchToolKind::Rotate => SketchSelectionTransform::Rotate {
                center: base,
                radians: self.recipe.value("primary", self.sheet)?,
            },
            _ => {
                let target = self.point(1)?;
                SketchSelectionTransform::Move([target[0] - base[0], target[1] - base[1]])
            }
        })
    }

    pub(super) fn point(&self, index: usize) -> Result<[f64; 2], DomainError> {
        self.points.get(index).map(|point| point.at).ok_or_else(|| {
            self.recipe.refused(&format!(
                "at least {} points, got {}",
                index + 1,
                self.points.len()
            ))
        })
    }

    fn spline(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let kind = if self.recipe.kind == SketchToolKind::SplineControlVertex {
            SketchSplineKind::Control
        } else {
            SketchSplineKind::Fit {
                method: spline_fit_method(self.recipe)?,
            }
        };
        let points = self.points.iter().map(|p| point_input(*p)).collect();
        let input = SketchPrimitiveCreation::Spline {
            points,
            kind,
            closed: self.recipe.closed,
            construction: self.recipe.construction,
        };
        let mut candidate = self.sketch.clone();
        let spline = append_primitive(&mut candidate, &input, self.ids).map_err(invalid)?;
        *self.sketch = candidate;
        Ok(vec![spline])
    }

    fn tangent_arc(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        self.point(1)?;
        let expected = "the end point of a line or an arc as the first point";
        let start = self.points[0]
            .owned
            .ok_or_else(|| self.recipe.refused(expected))?;
        SketchTangentArc {
            start,
            end: point_input(self.points[1]),
            construction: self.recipe.construction,
        }
        .commit(self.sketch, self.ids)
        .map(|arc| vec![arc])
        .map_err(invalid)
    }

    fn tangent_circle(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let (first, near_first) = self.picked(0)?;
        let (second, near_second) = self.picked(1)?;
        let (third, near_third) = self.picked(2)?;
        SketchTangentCircle {
            lines: [first, second, third],
            near: [near_first, near_second, near_third],
            construction: self.recipe.construction,
        }
        .commit(self.sketch, self.ids)
        .map(|circle| vec![circle])
        .map_err(invalid)
    }

    fn toggle(&mut self, format: SketchCurveFormat) -> Result<Vec<SketchEntityId>, DomainError> {
        self.entity(0)?;
        let curves = self.ids();
        self.sketch
            .toggle_curve_format(&curves, format)
            .map(|_| curves)
            .map_err(invalid)
    }
}

fn point_input(point: ToolPoint) -> SketchPointInput {
    point
        .owned
        .map_or(SketchPointInput::New(point.at), SketchPointInput::Owned)
}

fn spline_fit_method(recipe: &SketchToolRecipe) -> Result<SplineFitMethod, DomainError> {
    match recipe.text("fitMethod") {
        "" | "smooth" | "standard" | "auto" => Ok(SPLINE_FIT_SMOOTH),
        "chord" => Ok(SPLINE_FIT_CHORD),
        "sweet" | "minimum_energy" => Ok(SPLINE_FIT_SWEET),
        other => Err(recipe.refused(&format!("fitMethod smooth, chord, or sweet, got {other:?}"))),
    }
}

const ENDS: [SketchLineEnd; 2] = [SketchLineEnd::First, SketchLineEnd::Last];

/// The ends where two lines meet, or `None` when they do not meet at an end.
fn shared_line_ends(
    sketch: &Sketch2D,
    lines: [SketchEntityId; 2],
) -> Result<Option<[SketchLineEnd; 2]>, SketchError> {
    let first = sketch.line(lines[0])?.endpoints;
    let second = sketch.line(lines[1])?.endpoints;
    Ok(shared_ends(sketch, first, second)?.map(|(a, b)| [a, b]))
}

fn shared_arc_line_ends(
    sketch: &Sketch2D,
    arc: SketchEntityId,
    line: SketchEntityId,
) -> Result<Option<(SketchLineEnd, SketchLineEnd)>, SketchError> {
    let arc = sketch.arc(arc)?;
    let ends = [arc.start, arc.end];
    shared_ends(sketch, ends, sketch.line(line)?.endpoints)
}

fn shared_ends(
    sketch: &Sketch2D,
    first: [SketchEntityId; 2],
    second: [SketchEntityId; 2],
) -> Result<Option<(SketchLineEnd, SketchLineEnd)>, SketchError> {
    for (a, end_a) in first.into_iter().zip(ENDS) {
        for (b, end_b) in second.into_iter().zip(ENDS) {
            if sketch.points_coincident(a, b)? {
                return Ok(Some((end_a, end_b)));
            }
        }
    }
    Ok(None)
}

/// The end of `stem` that lies on `through`, but not at an end of `through`.
fn end_inside_line(
    sketch: &Sketch2D,
    stem: SketchEntityId,
    through: SketchEntityId,
) -> Result<Option<SketchLineEnd>, SketchError> {
    let [a, b] = sketch.line(through)?.endpoints;
    let (a, b) = (sketch.point(a)?.position, sketch.point(b)?.position);
    let dir = [b[0] - a[0], b[1] - a[1]];
    let len = dir[0].hypot(dir[1]);
    for (point, end) in sketch.line(stem)?.endpoints.into_iter().zip(ENDS) {
        if point_inside_segment(sketch.point(point)?.position, a, dir, len) {
            return Ok(Some(end));
        }
    }
    Ok(None)
}

fn build_t_fillet(
    through: SketchEntityId,
    (stem, stem_end): (SketchEntityId, SketchLineEnd),
    side_point: [f64; 2],
    radius: f64,
    construction: bool,
) -> SketchTFillet {
    SketchTFillet {
        through,
        stem,
        stem_end,
        side_point,
        radius,
        construction,
    }
}

fn build_arc_line_fillet(
    (arc, arc_end): (SketchEntityId, SketchLineEnd),
    (line, line_end): (SketchEntityId, SketchLineEnd),
    radius: f64,
    construction: bool,
) -> SketchArcLineFillet {
    SketchArcLineFillet {
        arc,
        arc_end,
        line,
        line_end,
        radius,
        construction,
    }
}

fn point_inside_segment(pt: [f64; 2], a: [f64; 2], dir: [f64; 2], len: f64) -> bool {
    let offset = [pt[0] - a[0], pt[1] - a[1]];
    let along = (offset[0] * dir[0] + offset[1] * dir[1]) / len;
    let beside = (offset[0] * dir[1] - offset[1] * dir[0]).abs() / len;
    let tol = GEOMETRIC_COINCIDENCE_TOL;
    along > tol && along < len - tol && beside <= tol
}
