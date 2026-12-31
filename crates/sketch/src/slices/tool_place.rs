// SPDX-License-Identifier: GPL-2.0-only
//! Shape of each 2D drawing tool, built from the picked points and the typed values.

use super::{
    SketchToolKind,
    polygon_shape::{SIDE_RANGE, SIDES},
    tool_arc::{distance, middle_at_radius, polar},
    tool_direction::typed_end,
    tool_fields::CENTER_ARC_SIZE,
    tool_measures::{side_of, width_at},
    tool_recipe::{SketchToolRecipe, ToolPoint},
};
use crate::{
    kernel::planar_curve::MartensiteSketchConstruction,
    sketch::{
        SketchCircleConstruction, SketchConstructionPolicy, SketchError, SketchPlacementGeometry,
        SketchPlacementRecipe, SketchPolygonSeed,
    },
    tolerances::DIRECTION_TOL,
};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use std::f64::consts::PI;

/// The inputs of one drawing tool, with all expressions evaluated.
struct Drawing<'a> {
    recipe: &'a SketchToolRecipe,
    points: Vec<ToolPoint>,
    primary: Option<f64>,
    secondary: Option<f64>,
    angle: Option<f64>,
    /// The sweep of a center-point arc or of the center arc of its slot.
    sweep: Option<f64>,
}

/// Build the shape of a drawing tool, connected to the sketch points that the user selected.
pub(super) fn placement(
    recipe: &SketchToolRecipe,
    points: Vec<ToolPoint>,
    sheet: &ParameterSheet,
) -> Result<SketchPlacementRecipe, DomainError> {
    let picked = points.clone();
    let drawing = Drawing {
        recipe,
        points,
        primary: recipe.optional("primary", sheet)?,
        secondary: recipe.optional("secondary", sheet)?,
        angle: recipe.optional("angle", sheet)?,
        sweep: recipe.optional(sweep_field(recipe.kind), sheet)?,
    };
    let mut shape = drawing.shape()?;
    connect(&mut shape, &picked);
    apply_construction(&mut shape, recipe.construction);
    Ok(shape)
}

fn sweep_field(kind: SketchToolKind) -> &'static str {
    match kind {
        SketchToolKind::SlotCenterPointArc => CENTER_ARC_SIZE,
        _ => "secondary",
    }
}

fn apply_construction(shape: &mut SketchPlacementRecipe, construction: bool) {
    for member in &mut shape.members {
        let is_point = matches!(member.geometry, SketchPlacementGeometry::Point(_));
        member.construction |= construction && !is_point;
    }
}

/// Use the selected sketch point instead of a new point at the same position.
fn connect(shape: &mut SketchPlacementRecipe, picked: &[ToolPoint]) {
    for point in picked {
        let Some(owned) = point.owned else { continue };
        for (index, position) in shape.points.iter().enumerate() {
            if *position == point.at {
                shape.picked_points.insert(index, owned);
            }
        }
    }
}

/// The center, the two ends, and the counter-clockwise direction of an arc.
type PlacedArc = ([f64; 2], [[f64; 2]; 2], bool);

impl Drawing<'_> {
    fn shape(&self) -> Result<SketchPlacementRecipe, DomainError> {
        use SketchToolKind as K;
        let shape = match self.recipe.kind {
            K::Point => SketchPlacementRecipe::point(self.at(0)?),
            K::Line => return self.line_chain(),
            K::Centerline => return self.centerline(),
            K::MidpointLine => SketchPlacementRecipe::midpoint_line(self.at(0)?, self.at(1)?),
            K::Circle => {
                let center = self.at(0)?;
                // The typed size of a circle is its diameter (#4430).
                let radius = self.primary.map(|diameter| Ok(0.5 * diameter));
                let radius = radius.unwrap_or_else(|| self.radius(center, 1))?;
                SketchPlacementRecipe::circle(center, radius)
            }
            K::Ellipse => return self.ellipse(),
            K::Polygon => return self.polygon(),
            _ => return self.rectangle_or_curve(),
        };
        shape.map_err(SketchError::into_domain_error)
    }

    fn rectangle_or_curve(&self) -> Result<SketchPlacementRecipe, DomainError> {
        use SketchToolKind as K;
        let shape = match self.recipe.kind {
            K::Rectangle => SketchPlacementRecipe::rectangle([self.at(0)?, self.corner(1.0)?]),
            K::CenterRectangle => {
                SketchPlacementRecipe::center_rectangle(self.at(0)?, self.corner(0.5)?)
            }
            K::ThreePointRectangle => {
                let edge = [self.at(0)?, self.at(1)?];
                SketchPlacementRecipe::three_point_rectangle(edge, self.beside(edge)?)
            }
            K::ThreePointCenterRectangle => {
                let axis = [self.at(0)?, self.at(1)?];
                SketchPlacementRecipe::three_point_center_rectangle(axis, self.beside(axis)?)
            }
            _ => return self.curve_or_slot(),
        };
        shape.map_err(SketchError::into_domain_error)
    }

    fn curve_or_slot(&self) -> Result<SketchPlacementRecipe, DomainError> {
        use SketchToolKind as K;
        let shape = match self.recipe.kind {
            K::ThreePointCircle => {
                let (center, radius) = self.circle_through(self.three_points()?)?;
                SketchPlacementRecipe::circle(center, radius)
            }
            K::ThreePointArc => {
                let (center, ends, ccw) = self.arc_through_points()?;
                SketchPlacementRecipe::arc(center, ends, ccw)
            }
            K::CenterPointArc => {
                let (center, ends, ccw) = self.arc_from_center()?;
                SketchPlacementRecipe::arc(center, ends, ccw)
            }
            _ => return self.slot(),
        };
        shape.map_err(SketchError::into_domain_error)
    }

    fn slot(&self) -> Result<SketchPlacementRecipe, DomainError> {
        use SketchToolKind as K;
        let shape = match self.recipe.kind {
            K::StraightSlot => {
                let ends = [self.at(0)?, self.at(1)?];
                SketchPlacementRecipe::center_to_center_slot(ends, self.beside(ends)?)
            }
            K::SlotOverall => {
                let ends = [self.at(0)?, self.at(1)?];
                SketchPlacementRecipe::overall_slot(ends, self.beside(ends)?)
            }
            K::SlotCenterPoint => {
                let (center, end) = (self.at(0)?, self.at(1)?);
                let side = self.beside([mirrored(end, center), end])?;
                SketchPlacementRecipe::center_point_slot(center, end, side)
            }
            _ => return self.arc_slot(),
        };
        shape.map_err(SketchError::into_domain_error)
    }

    fn arc_slot(&self) -> Result<SketchPlacementRecipe, DomainError> {
        use SketchToolKind as K;
        let shape = match self.recipe.kind {
            K::ArcSlot => {
                let (center, ends, ccw) = self.arc_through_points()?;
                let width = self.width_about(center, ends[0])?;
                SketchPlacementRecipe::three_point_arc_slot(center, ends, width, ccw)
            }
            K::SlotCenterPointArc => self.center_point_arc_slot()?,
            other => {
                return Err(self
                    .recipe
                    .refused(&format!("a drawing tool, got {other:?}")));
            }
        };
        shape.map_err(SketchError::into_domain_error)
    }

    fn center_point_arc_slot(
        &self,
    ) -> Result<Result<SketchPlacementRecipe, SketchError>, DomainError> {
        let (center, ends, ccw) = self.arc_from_center()?;
        let outer = 1.0 + self.width_about(center, ends[0])? / 2.0 / distance(center, ends[0]);
        let side = toward(center, ends[0], outer);
        Ok(SketchPlacementRecipe::center_point_arc_slot(
            center, ends, side, ccw,
        ))
    }

    fn at(&self, index: usize) -> Result<[f64; 2], DomainError> {
        let count = self.points.len();
        let point = self.points.get(index).map(|point| point.at);
        point.ok_or_else(|| {
            let expected = format!("at least {} points, got {count}", index + 1);
            self.recipe.refused(&expected)
        })
    }

    fn three_points(&self) -> Result<[[f64; 2]; 3], DomainError> {
        Ok([self.at(0)?, self.at(1)?, self.at(2)?])
    }

    /// A chain ends where it starts when the user selects the first point again, or says Close.
    fn line_chain(&self) -> Result<SketchPlacementRecipe, DomainError> {
        self.at(1)?;
        let mut points: Vec<[f64; 2]> = self.points.iter().map(|point| point.at).collect();
        let returns = points.len() > 3 && points.first() == points.last();
        if returns {
            points.pop();
        } else {
            self.apply_typed_last_end(&mut points)?;
        }
        let arcs: Vec<bool> = self.points[1..].iter().map(|end| end.ends_arc).collect();
        let err = SketchError::into_domain_error;
        let chain = SketchPlacementRecipe::line_chain(&points, returns || self.recipe.closed)
            .map_err(err)?;
        if !arcs.contains(&true) {
            return Ok(chain);
        }
        chain.with_tangent_arcs(&arcs).map_err(err)
    }

    fn apply_typed_last_end(&self, points: &mut [[f64; 2]]) -> Result<(), DomainError> {
        let typed = [self.primary, self.angle];
        if typed == [None, None] {
            return Ok(());
        }
        let last = points.len() - 1;
        if self.points[last].ends_arc {
            return Err(self.recipe.refused("no typed size for a tangent arc"));
        }
        points[last] = typed_end(self.recipe, [points[last - 1], points[last]], typed)?;
        Ok(())
    }

    fn centerline(&self) -> Result<SketchPlacementRecipe, DomainError> {
        let mut line = SketchPlacementRecipe::line_chain(&[self.at(0)?, self.at(1)?], false)
            .map_err(SketchError::into_domain_error)?;
        line.members
            .iter_mut()
            .for_each(|member| member.centerline = true);
        Ok(line)
    }

    /// The picked end, or the point at the typed length in the direction of the pick.
    fn end_of_line(
        &self,
        start: [f64; 2],
        index: usize,
        length: Option<f64>,
    ) -> Result<[f64; 2], DomainError> {
        let end = self.at(index)?;
        let Some(length) = length else { return Ok(end) };
        self.recipe.at_length(start, end, length)
    }

    fn radius(&self, center: [f64; 2], index: usize) -> Result<f64, DomainError> {
        match self.primary {
            Some(radius) => Ok(radius),
            None => Ok(distance(center, self.at(index)?)),
        }
    }

    /// The second rectangle corner; a typed width or height keeps the side that the user picked.
    fn corner(&self, share: f64) -> Result<[f64; 2], DomainError> {
        let start = self.at(0)?;
        let picked = match (self.primary, self.secondary) {
            (Some(_), Some(_)) => self.at(1).unwrap_or([start[0] + 1.0, start[1] + 1.0]),
            _ => self.at(1)?,
        };
        let side = |axis: usize, typed: Option<f64>| {
            let offset = picked[axis] - start[axis];
            typed.map_or(picked[axis], |size| {
                start[axis] + (size * share).copysign(offset)
            })
        };
        Ok([side(0, self.primary), side(1, self.secondary)])
    }

    fn ellipse(&self) -> Result<SketchPlacementRecipe, DomainError> {
        let center = self.at(0)?;
        let axis = match self.at(1) {
            Ok(end) => [end[0] - center[0], end[1] - center[1]],
            Err(missing) => self.primary.map(|_| [1.0, 0.0]).ok_or(missing)?,
        };
        let major = self.primary.unwrap_or_else(|| axis[0].hypot(axis[1]));
        let minor = match self.secondary {
            Some(minor) => minor,
            None => self.distance_to_axis(center, axis, self.at(2)?)?,
        };
        SketchPlacementRecipe::ellipse(center, axis, [major, minor])
            .map_err(SketchError::into_domain_error)
    }

    fn distance_to_axis(
        &self,
        center: [f64; 2],
        axis: [f64; 2],
        point: [f64; 2],
    ) -> Result<f64, DomainError> {
        let length = axis[0].hypot(axis[1]);
        if length <= DIRECTION_TOL {
            return Err(self.recipe.refused("a major axis longer than zero"));
        }
        let offset = [point[0] - center[0], point[1] - center[1]];
        Ok((axis[0] * offset[1] - axis[1] * offset[0]).abs() / length)
    }

    fn polygon(&self) -> Result<SketchPlacementRecipe, DomainError> {
        let center = self.at(0)?;
        let sides = self.recipe.count(SIDES, SIDE_RANGE)?;
        let through = match (self.primary, self.at(1)) {
            (None, picked) => picked?,
            (Some(radius), Err(_)) => [center[0] + radius, center[1]],
            (Some(radius), Ok(_)) => self.end_of_line(center, 1, Some(radius))?,
        };
        SketchPlacementRecipe::polygon(SketchPolygonSeed {
            center,
            through,
            sides: usize::try_from(sides).unwrap_or_default(),
            inscribed: !self.recipe.circumscribed,
        })
        .map_err(SketchError::into_domain_error)
    }

    fn circle_through(&self, points: [[f64; 2]; 3]) -> Result<([f64; 2], f64), DomainError> {
        let options = SketchConstructionPolicy::default()
            .in_working_units(1.0)
            .map_err(SketchError::into_domain_error)?;
        MartensiteSketchConstruction
            .circumcircle(points, options)
            .map(|circle| (circle.center, circle.radius))
            .map_err(|cause| {
                self.recipe
                    .refused(&format!("three points on one circle: {cause}"))
            })
    }

    /// The picks are the start, the end, and a point on the arc.
    fn arc_through_points(&self) -> Result<PlacedArc, DomainError> {
        let [start, end, picked] = self.three_points()?;
        // The typed size of an arc slot is its width.
        let radius = self.secondary;
        let radius = radius.filter(|_| self.recipe.kind == SketchToolKind::ThreePointArc);
        let middle = match radius {
            Some(typed) => middle_at_radius(self.recipe, [start, end], (picked, typed))?,
            None => picked,
        };
        let (center, _) = self.circle_through([start, middle, end])?;
        let ccw = MartensiteSketchConstruction
            .arc_direction([start, middle, end])
            .map_err(|cause| {
                self.recipe
                    .refused(&format!("three points on one arc: {cause}"))
            })?;
        Ok((center, [start, end], ccw))
    }

    /// The picks are the center, the start, and the direction of the end. Typed radius, start
    /// angle, and sweep override the corresponding pick distances/angles.
    fn arc_from_center(&self) -> Result<PlacedArc, DomainError> {
        let [center, start_pick, end_pick] = self.three_points()?;
        let start = self.arc_start_from_center(center, start_pick)?;
        let (radius, reach) = (distance(center, start), distance(center, end_pick));
        // A typed sweep needs no direction of the end pick.
        let has_end = self.sweep.is_some() || reach > DIRECTION_TOL;
        if radius <= DIRECTION_TOL || !has_end {
            return Err(self
                .recipe
                .refused("a start and an end that are not at the arc center"));
        }
        let (end, ccw) = match self.sweep {
            Some(s) => self.arc_end_with_sweep(center, start, end_pick, radius, s)?,
            None => arc_end_free(center, start, end_pick, radius, reach),
        };
        Ok((center, [start, end], ccw))
    }

    fn arc_end_with_sweep(
        &self,
        center: [f64; 2],
        start: [f64; 2],
        end_pick: [f64; 2],
        radius: f64,
        sweep: f64,
    ) -> Result<([f64; 2], bool), DomainError> {
        if sweep <= DIRECTION_TOL {
            return Err(self.recipe.refused("a positive arc sweep angle"));
        }
        let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
        let ccw = side_of([center, start], end_pick) >= 0.0;
        let end_angle = if ccw {
            start_angle + sweep
        } else {
            start_angle - sweep
        };
        Ok((polar(center, radius, end_angle), ccw))
    }

    fn arc_start_from_center(
        &self,
        center: [f64; 2],
        start_pick: [f64; 2],
    ) -> Result<[f64; 2], DomainError> {
        let d = distance(center, start_pick);
        match (self.primary, self.angle) {
            (Some(r), Some(a)) => Ok(polar(center, r, a)),
            (Some(r), None) if d > DIRECTION_TOL => Ok(toward(center, start_pick, r / d)),
            (None, Some(a)) if d > DIRECTION_TOL => Ok(polar(center, d, a)),
            (None, None) => Ok(start_pick),
            _ => Err(self
                .recipe
                .refused("a start direction away from the center")),
        }
    }

    /// The point on the side of the shape. A typed width keeps the side that the user picked.
    fn beside(&self, line: [[f64; 2]; 2]) -> Result<[f64; 2], DomainError> {
        let kind = self.recipe.kind;
        let picked = self.at(2);
        let left = picked.as_ref().map_or(1.0, |side| side_of(line, *side));
        let width = match self.secondary {
            Some(typed) => self.positive_width(typed)?,
            None => self.positive_width(width_at(kind, line, picked?))?,
        };
        let is_edge = kind == SketchToolKind::ThreePointRectangle;
        let offset = if is_edge { width } else { width / 2.0 };
        self.beside_line(line, offset.copysign(left))
    }

    /// The width of an arc slot: typed, or from the pick at its side.
    fn width_about(&self, center: [f64; 2], on_arc: [f64; 2]) -> Result<f64, DomainError> {
        if let Some(typed) = self.secondary {
            return self.positive_width(typed);
        }
        let side = distance(center, self.at(3)?);
        self.positive_width(2.0 * (side - distance(center, on_arc)).abs())
    }

    fn positive_width(&self, width: f64) -> Result<f64, DomainError> {
        if width > DIRECTION_TOL {
            return Ok(width);
        }
        let expected = format!("a width more than zero, got {width}");
        Err(self.recipe.refused(&expected))
    }

    /// A point at `offset` from the middle of a line.
    fn beside_line(&self, [a, b]: [[f64; 2]; 2], offset: f64) -> Result<[f64; 2], DomainError> {
        let length = distance(a, b);
        if length <= DIRECTION_TOL {
            return Err(self.recipe.refused("two different points for the axis"));
        }
        let normal = [(a[1] - b[1]) / length, (b[0] - a[0]) / length];
        let middle = toward(a, b, 0.5);
        Ok([
            middle[0] + normal[0] * offset,
            middle[1] + normal[1] * offset,
        ])
    }
}

fn arc_end_free(
    center: [f64; 2],
    start: [f64; 2],
    end_pick: [f64; 2],
    radius: f64,
    reach: f64,
) -> ([f64; 2], bool) {
    let on_circle = (reach - radius).abs() <= DIRECTION_TOL;
    let end = if on_circle {
        end_pick
    } else {
        toward(center, end_pick, radius / reach)
    };
    let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
    let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
    (end, (a1 - a0).rem_euclid(2.0 * PI) <= PI)
}

/// The point at `share` of the way from `start` to `end`.
fn toward(start: [f64; 2], end: [f64; 2], share: f64) -> [f64; 2] {
    [
        start[0] + (end[0] - start[0]) * share,
        start[1] + (end[1] - start[1]) * share,
    ]
}

fn mirrored(point: [f64; 2], center: [f64; 2]) -> [f64; 2] {
    [2.0 * center[0] - point[0], 2.0 * center[1] - point[1]]
}
