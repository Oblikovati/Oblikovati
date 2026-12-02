// SPDX-License-Identifier: GPL-2.0-only
//! What typed field values make of a stage's point: the point a typed length, angle or radius
//! reaches, whichever stage asked for it.
use super::*;
impl SketchPlacementState {
    /// Accept a point and move the fields on to the next stage's.
    pub(super) fn accept_stage_point(&mut self, point: [f64; 2]) -> Result<(), String> {
        self.accept_point(point)?;
        if matches!(self.tool, crate::SketchPlacementTool::ThreePointArc { .. })
            || (matches!(self.tool, crate::SketchPlacementTool::SlotArc { .. })
                && self.accepted.len() == 2)
        {
            // An arc keeps no dimension of its chord: those values are spent on the end point.
            self.fields = Default::default();
            return Ok(());
        }
        let next = self.tool.stage_fields(self.accepted.len()).start;
        self.fields.advance_to_field(next);
        Ok(())
    }
    /// Accept an intermediate placement click, ignoring collinear points on circular stages.
    pub(super) fn accept_intermediate_point(
        &mut self,
        point: [f64; 2],
        construction: &dyn oblikovati_model::sketch::SketchCircleConstruction,
    ) -> Result<(), String> {
        let point = self.typed_stage_point(self.arc_end_at_sweep(self.arc_start_at_radius(point)));
        if self
            .tool
            .has_no_curve_through(&self.accepted, point, construction)
        {
            return Ok(());
        }
        self.accept_stage_point(point)?;
        self.capture_anchor_vertex(point);
        Ok(())
    }
    /// Focus and select one visible HUD field by its 0-based position in the current stage.
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(crate) fn select_hud_field(&mut self, index: usize) {
        let range = self.tool.stage_fields(self.accepted.len());
        if let Some(field) = range.start.checked_add(index).filter(|&f| f < range.end) {
            self.fields.select_field(field, range.end);
        }
    }
    /// Typed values name a three-point rectangle's second point, whatever the pointer says.
    pub(super) fn typed_stage_point(&self, point: [f64; 2]) -> [f64; 2] {
        use crate::SketchPlacementTool::{
            SlotArc, SlotCenterPoint, SlotCenterToCenter, SlotOverall, ThreePointArc,
            ThreePointCenterRectangle, ThreePointRectangle,
        };
        if matches!(self.tool, SlotArc { .. }) && self.accepted.len() == 2 {
            return self.arc_point_at_radius(point);
        }
        let (
            [first],
            ThreePointRectangle
            | ThreePointCenterRectangle
            | SlotCenterToCenter
            | SlotOverall
            | SlotCenterPoint
            | SlotArc { .. }
            | ThreePointArc { .. },
        ) = (self.accepted.as_slice(), self.tool)
        else {
            return point;
        };
        let delta = [point[0] - first[0], point[1] - first[1]];
        let [length, angle, ..] = self.fields.typed_values();
        let direction = angle.unwrap_or_else(|| delta[1].atan2(delta[0]));
        let reach = length
            .map(|length| length / self.first_axis_scale())
            .unwrap_or_else(|| delta[0].hypot(delta[1]));
        [
            first[0] + reach * direction.cos(),
            first[1] + reach * direction.sin(),
        ]
    }
    /// Enter finishes the shape from here; example: not at an arc's point, which needs a side.
    pub(crate) fn enter_finishes_shape(&self) -> bool {
        self.at_finishing_stage()
            && !matches!(self.tool, crate::SketchPlacementTool::ThreePointArc { .. })
    }
    /// Enter at a stage short of the end: its values name that stage's point.
    pub(crate) fn accept_typed_stage(&mut self) -> Result<bool, String> {
        use crate::SketchPlacementTool::{
            SlotArc, SlotCenterPoint, SlotCenterToCenter, SlotOverall, ThreePointArc,
            ThreePointCenterRectangle, ThreePointRectangle,
        };
        if matches!(self.tool, ThreePointArc { .. }) && self.accepted.len() == 2 {
            // A radius alone cannot say which side the arc bows to: ask for the end again.
            self.accepted.pop();
            self.fields = Default::default();
            self.cursor_point = None;
            return Ok(true);
        }
        if self.tool == crate::SketchPlacementTool::SlotCenterPointArc
            && matches!(self.accepted.len(), 1 | 2)
        {
            self.fields.lock_typed();
            let cursor = self.cursor_point.unwrap_or(self.accepted[0]);
            let point = if self.accepted.len() == 1 {
                self.arc_start_at_radius(cursor)
            } else {
                self.arc_end_at_sweep(cursor)
            };
            self.accept_stage_point(point)?;
            return Ok(true);
        }
        if matches!(self.tool, SlotArc { .. }) && self.accepted.len() == 2 {
            self.fields.lock_typed();
            let cursor = self.cursor_point.unwrap_or(self.accepted[0]);
            let point = self.arc_point_at_radius(cursor);
            self.accept_stage_point(point)?;
            return Ok(true);
        }
        if !matches!(
            self.tool,
            ThreePointRectangle
                | ThreePointCenterRectangle
                | SlotCenterToCenter
                | SlotOverall
                | SlotCenterPoint
                | SlotArc { .. }
                | ThreePointArc { .. }
        ) || self.accepted.len() != 1
        {
            return Ok(false);
        }
        self.fields.lock_typed();
        let cursor = self.cursor_point.unwrap_or(self.accepted[0]);
        let point = self.typed_stage_point(cursor);
        self.accept_stage_point(point)?;
        Ok(true)
    }
    /// A typed width sets the third point square off the first edge, on the pointer's side.
    pub(super) fn typed_third_point(&self) -> Option<[f64; 2]> {
        use crate::SketchPlacementTool::{
            SlotCenterPoint, SlotCenterToCenter, SlotOverall, ThreePointCenterRectangle,
            ThreePointRectangle,
        };
        let [first, second] = self.accepted.as_slice() else {
            return None;
        };
        let scale = match self.tool {
            ThreePointRectangle => 1.,
            ThreePointCenterRectangle | SlotCenterToCenter | SlotOverall | SlotCenterPoint => 0.5,
            _ => return None,
        };
        let width = self.fields.typed_values()[2]? * scale;
        let along = [second[0] - first[0], second[1] - first[1]];
        let length = along[0].hypot(along[1]);
        let normal = [-along[1] / length, along[0] / length];
        let cursor = self.cursor_point.unwrap_or(*second);
        let offset = [cursor[0] - second[0], cursor[1] - second[1]];
        let side = if offset[0] * normal[0] + offset[1] * normal[1] < 0. {
            -1.
        } else {
            1.
        };
        Some([
            second[0] + normal[0] * width * side,
            second[1] + normal[1] * width * side,
        ])
    }
    /// Typed radius and direction set the start; an untyped field follows the pointer.
    pub(super) fn arc_start_at_radius(&self, point: [f64; 2]) -> [f64; 2] {
        let (
            crate::SketchPlacementTool::CenterPointArc
            | crate::SketchPlacementTool::SlotCenterPointArc,
            [center],
        ) = (self.tool, self.accepted.as_slice())
        else {
            return point;
        };
        let [radius, angle, _, _] = self.fields.typed_values();
        let delta = [point[0] - center[0], point[1] - center[1]];
        let length = delta[0].hypot(delta[1]);
        if let Some(angle) = angle {
            let radius = radius.unwrap_or(length);
            return [
                center[0] + radius * angle.cos(),
                center[1] + radius * angle.sin(),
            ];
        }
        let Some(radius) = radius else {
            return point;
        };
        if length > 0. {
            return [
                center[0] + delta[0] / length * radius,
                center[1] + delta[1] / length * radius,
            ];
        }
        if self.tool == crate::SketchPlacementTool::SlotCenterPointArc {
            return [center[0] + radius, center[1]];
        }
        point
    }
    /// A typed sweep turns the start about the center, toward the pointer's side.
    pub(super) fn arc_end_at_sweep(&self, point: [f64; 2]) -> [f64; 2] {
        let sweep = self.fields.typed_values()[2];
        let (
            crate::SketchPlacementTool::CenterPointArc
            | crate::SketchPlacementTool::SlotCenterPointArc,
            [center, start],
            Some(sweep),
        ) = (self.tool, self.accepted.as_slice(), sweep)
        else {
            return point;
        };
        let radial = [start[0] - center[0], start[1] - center[1]];
        let toward = [point[0] - center[0], point[1] - center[1]];
        let side = if radial[0] * toward[1] - radial[1] * toward[0] < 0. {
            -1.
        } else {
            1.
        };
        let (sin, cos) = (side * sweep).sin_cos();
        [
            center[0] + radial[0] * cos - radial[1] * sin,
            center[1] + radial[0] * sin + radial[1] * cos,
        ]
    }
    /// A typed width places the finishing point radially off an arc slot's center arc.
    pub(super) fn typed_arc_slot_width_point(&self) -> Option<[f64; 2]> {
        let (center, anchor, width) = match (self.tool, self.accepted.as_slice()) {
            (crate::SketchPlacementTool::SlotCenterPointArc, [center, start, _]) => {
                (*center, *start, self.fields.typed_values()[3]?)
            }
            (crate::SketchPlacementTool::SlotArc { .. }, [start, end, through]) => (
                circumcenter_2d(*start, *through, *end)?,
                *through,
                self.fields.typed_values()[2]?,
            ),
            _ => return None,
        };
        let radial = [anchor[0] - center[0], anchor[1] - center[1]];
        let radius = radial[0].hypot(radial[1]);
        if !radius.is_finite() || radius <= 0. {
            return None;
        }
        let half = width * 0.5;
        Some([
            anchor[0] + radial[0] / radius * half,
            anchor[1] + radial[1] / radius * half,
        ])
    }
    /// Pointer-derived sweep (stage 2) or width (stage 3) for a center-point arc slot.
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(super) fn arc_slot_stage_field_value(&self, index: usize) -> Option<f64> {
        if self.tool != crate::SketchPlacementTool::SlotCenterPointArc {
            return None;
        }
        let cursor = self.cursor_point?;
        match (self.accepted.as_slice(), index) {
            ([center, start], 2) => {
                let from = (start[1] - center[1]).atan2(start[0] - center[0]);
                let to = (cursor[1] - center[1]).atan2(cursor[0] - center[0]);
                Some((to - from).rem_euclid(std::f64::consts::TAU))
            }
            ([center, start, end], 3) => {
                let cross = (start[0] - center[0]) * (end[1] - center[1])
                    - (start[1] - center[1]) * (end[0] - center[0]);
                SketchPlacementRecipe::arc_slot_width_from_point(
                    *center,
                    [*start, *end],
                    cross >= 0.,
                    cursor,
                )
                .ok()
            }
            _ => None,
        }
    }
    /// A field's value before there is a shape to read it from, as the pointer gives it.
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(crate) fn stage_field_value(&self, index: usize) -> f64 {
        let typed = self.fields.typed_values().get(index).copied().flatten();
        let preview = self.preview.as_ref().and_then(|r| r.fields.get(index));
        if let Some(value) = typed
            .or_else(|| preview.map(|f| f.value))
            .or_else(|| self.arc_slot_stage_field_value(index))
        {
            return value;
        }
        if index == 0 && self.least_typed_radius() > 0. {
            return self.least_typed_radius();
        }
        let (Some(first), Some(cursor)) = (self.accepted.first(), self.cursor_point) else {
            return 0.;
        };
        let delta = [cursor[0] - first[0], cursor[1] - first[1]];
        if self.tool.typed_field_dimension(index) == oblikovati_model::quantity::Dimension::Angle {
            return delta[1].atan2(delta[0]);
        }
        delta[0].hypot(delta[1]) * self.first_axis_scale()
    }
    /// Clear steering-only field locks that steer seed geometry without creating a dimension.
    pub(super) fn filter_steering_locks(
        &self,
        locks: &mut [Option<oblikovati_model::history::SketchPlacementFieldLock>],
    ) {
        if self.tool == crate::SketchPlacementTool::SlotCenterPointArc
            && let Some(slot) = locks.get_mut(1)
        {
            *slot = None;
        }
    }
    /// The shortest radius that still reaches both ends of an arc; zero for anything else.
    pub(crate) fn least_typed_radius(&self) -> f64 {
        match (self.tool, self.accepted.as_slice()) {
            (
                crate::SketchPlacementTool::ThreePointArc { .. }
                | crate::SketchPlacementTool::SlotArc { .. },
                [start, end],
            ) => (end[0] - start[0]).hypot(end[1] - start[1]) / 2.,
            _ => 0.,
        }
    }
    /// A typed radius leaves two circles through the ends: take the one the pointer is nearer to.
    fn arc_point_at_radius(&self, pointer: [f64; 2]) -> [f64; 2] {
        let ([start, end], Some(radius)) =
            (self.accepted.as_slice(), self.fields.typed_values()[0])
        else {
            return pointer;
        };
        let middle = [(start[0] + end[0]) / 2., (start[1] + end[1]) / 2.];
        let chord = [end[0] - start[0], end[1] - start[1]];
        let length = chord[0].hypot(chord[1]);
        let normal = [-chord[1] / length, chord[0] / length];
        let rise = (radius * radius - length * length / 4.).max(0.).sqrt();
        let center_at = |side: f64| {
            [
                middle[0] + normal[0] * rise * side,
                middle[1] + normal[1] * rise * side,
            ]
        };
        let off_circle = |center: [f64; 2]| {
            ((pointer[0] - center[0]).hypot(pointer[1] - center[1]) - radius).abs()
        };
        let center = if off_circle(center_at(1.)) <= off_circle(center_at(-1.)) {
            center_at(1.)
        } else {
            center_at(-1.)
        };
        let bulge = (pointer[0] - middle[0]) * normal[0] + (pointer[1] - middle[1]) * normal[1];
        let side = if bulge < 0. { -1. } else { 1. };
        [
            center[0] + normal[0] * radius * side,
            center[1] + normal[1] * radius * side,
        ]
    }
    /// The point that finishes the shape once typed values have had their say over the pointer's.
    pub(super) fn typed_finishing_point(&self, pointer: [f64; 2]) -> [f64; 2] {
        if self.tool == crate::SketchPlacementTool::MidpointLine {
            return self.midpoint_line_end(pointer);
        }
        if matches!(self.tool, crate::SketchPlacementTool::ThreePointArc { .. }) {
            return self.arc_point_at_radius(pointer);
        }
        if let Some(point) = self.typed_arc_slot_width_point() {
            return point;
        }
        self.typed_third_point()
            .unwrap_or(self.arc_end_at_sweep(pointer))
    }
    pub(super) fn typed_end(&self, start: [f64; 2]) -> [f64; 2] {
        if self.tool == crate::SketchPlacementTool::MidpointLine {
            return self.midpoint_line_end(self.cursor_point.unwrap_or(start));
        }
        if self.tool == crate::SketchPlacementTool::CenterPointArc {
            return self.arc_end_at_sweep(self.cursor_point.unwrap_or(start));
        }
        if matches!(self.tool, crate::SketchPlacementTool::ThreePointArc { .. }) {
            return self.arc_point_at_radius(self.cursor_point.unwrap_or(start));
        }
        if let Some(point) = self.typed_arc_slot_width_point() {
            return point;
        }
        if let Some(third) = self.typed_third_point() {
            return third;
        }
        let cursor = self.cursor_point.unwrap_or(start);
        let delta = [cursor[0] - start[0], cursor[1] - start[1]];
        let reach = |typed: Option<f64>, axis: usize, fraction: f64| {
            let side = if delta[axis] < 0. { -1. } else { 1. };
            match typed {
                Some(size) => side * size * fraction,
                None if delta[axis] != 0. => delta[axis],
                None => TYPED_SEED_REACH,
            }
        };
        let [first, second, _, _] = self.fields.typed_values();
        let offset = match self.tool {
            crate::SketchPlacementTool::Circle => [reach(first, 0, 0.5), 0.],
            crate::SketchPlacementTool::CenterRectangle => {
                [reach(first, 0, 0.5), reach(second, 1, 0.5)]
            }
            _ => [reach(first, 0, 1.), reach(second, 1, 1.)],
        };
        [start[0] + offset[0], start[1] + offset[1]]
    }
}

fn circumcenter_2d(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<[f64; 2]> {
    let ax = a[0];
    let ay = a[1];
    let bx = b[0] - ax;
    let by = b[1] - ay;
    let cx = c[0] - ax;
    let cy = c[1] - ay;
    let denom = 2.0 * (bx * cy - by * cx);
    if !denom.is_finite() || denom.abs() < 1e-12 {
        return None;
    }
    let b2 = bx * bx + by * by;
    let c2 = cx * cx + cy * cy;
    let ux = (cy * b2 - by * c2) / denom;
    let uy = (bx * c2 - cx * b2) / denom;
    Some([ax + ux, ay + uy])
}
