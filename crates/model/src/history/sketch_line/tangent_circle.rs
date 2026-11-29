// SPDX-License-Identifier: GPL-2.0-only
//! A circle tangent to three distinct straight sketch lines.
use super::*;
use crate::sketch::{SketchEntityId, SketchError, SketchGeometricConstraintCreation};

/// Three distinct lines and the pointer picks near each line that guide solution choice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchTangentCircleCreation {
    pub lines: [SketchEntityId; 3],
    pub picks: [[f64; 2]; 3],
    pub construction: bool,
}

/// The created circle, its center point, and the three line-tangent constraints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchTangentCircleReport {
    pub sketch: DocumentSketchId,
    pub circle: SketchEntityId,
    pub center: SketchEntityId,
    pub constraints: [SketchConstraintId; 3],
}

#[derive(Clone, Copy)]
struct LineSupport {
    start: [f64; 2],
    end: [f64; 2],
    normal: [f64; 2],
    offset: f64,
}

impl LineSupport {
    fn from_endpoints(start: [f64; 2], end: [f64; 2]) -> Result<Self, SketchError> {
        let dx = end[0] - start[0];
        let dy = end[1] - start[1];
        let len = dx.hypot(dy);
        if !len.is_finite() || len <= 1e-12 {
            return Err(SketchError::Definition(
                "tangent circle support line has zero length: expected a non-degenerate line"
                    .into(),
            ));
        }
        let normal = [-dy / len, dx / len];
        let offset = start[0] * normal[0] + start[1] * normal[1];
        Ok(Self {
            start,
            end,
            normal,
            offset,
        })
    }

    fn foot(self, center: [f64; 2]) -> [f64; 2] {
        let signed = center[0] * self.normal[0] + center[1] * self.normal[1] - self.offset;
        [
            center[0] - signed * self.normal[0],
            center[1] - signed * self.normal[1],
        ]
    }

    fn squared_distance_to_segment(self, point: [f64; 2]) -> f64 {
        let vx = self.end[0] - self.start[0];
        let vy = self.end[1] - self.start[1];
        let denom = vx * vx + vy * vy;
        let t = (((point[0] - self.start[0]) * vx + (point[1] - self.start[1]) * vy) / denom)
            .clamp(0.0, 1.0);
        let closest = [self.start[0] + t * vx, self.start[1] + t * vy];
        let dx = point[0] - closest[0];
        let dy = point[1] - closest[1];
        dx * dx + dy * dy
    }
}

/// Solve a circle tangent to three distinct lines in `geometry`, preferring the solution
/// whose tangent points lie on the finite support segments and nearest to `picks`.
/// Example: `solve_tangent_circle(&geometry, [l1, l2, l3], [p1, p2, p3])?`.
pub fn solve_tangent_circle(
    geometry: &Sketch2D,
    lines: [SketchEntityId; 3],
    picks: [[f64; 2]; 3],
) -> Result<([f64; 2], f64), SketchError> {
    if lines[0] == lines[1] || lines[0] == lines[2] || lines[1] == lines[2] {
        return Err(SketchError::Definition(format!(
            "tangent circle supports {lines:?}: expected three distinct lines"
        )));
    }
    let supports = [
        line_support(geometry, lines[0])?,
        line_support(geometry, lines[1])?,
        line_support(geometry, lines[2])?,
    ];
    let sign_sets = [
        [1.0_f64, 1.0, 1.0],
        [1.0, 1.0, -1.0],
        [1.0, -1.0, 1.0],
        [1.0, -1.0, -1.0],
    ];
    struct CandidateCircle {
        score: [f64; 3],
        center: [f64; 2],
        radius: f64,
    }
    let mut best: Option<CandidateCircle> = None;
    for signs in sign_sets {
        let Some((center, signed_r)) = solve_linear_3x3(
            [
                [supports[0].normal[0], supports[0].normal[1], -signs[0]],
                [supports[1].normal[0], supports[1].normal[1], -signs[1]],
                [supports[2].normal[0], supports[2].normal[1], -signs[2]],
            ],
            [supports[0].offset, supports[1].offset, supports[2].offset],
        ) else {
            continue;
        };
        let radius = signed_r.abs();
        if !radius.is_finite() || radius <= 1e-9 || !center[0].is_finite() || !center[1].is_finite()
        {
            continue;
        }
        let mut segment_penalty = 0.0;
        let mut pick_penalty = 0.0;
        for (support, pick) in supports.iter().zip(picks.iter()) {
            let foot = support.foot(center);
            segment_penalty += support.squared_distance_to_segment(foot);
            let dx = foot[0] - pick[0];
            let dy = foot[1] - pick[1];
            pick_penalty += dx * dx + dy * dy;
        }
        let key = [segment_penalty, pick_penalty, radius];
        let replace = match &best {
            None => true,
            Some(current) => {
                let best_key = current.score;
                key[0] + 1e-12 < best_key[0]
                    || ((key[0] - best_key[0]).abs() <= 1e-12
                        && (key[1] + 1e-12 < best_key[1]
                            || ((key[1] - best_key[1]).abs() <= 1e-12 && key[2] < best_key[2])))
            }
        };
        if replace {
            best = Some(CandidateCircle {
                score: key,
                center,
                radius,
            });
        }
    }
    best.map(|candidate| (candidate.center, candidate.radius))
        .ok_or_else(|| {
            SketchError::Definition(format!(
                "tangent circle supports {lines:?}: no finite circle is tangent to all three lines"
            ))
        })
}

fn line_support(geometry: &Sketch2D, id: SketchEntityId) -> Result<LineSupport, SketchError> {
    let line = geometry.line(id)?;
    let start = geometry.point(line.endpoints[0])?.position;
    let end = geometry.point(line.endpoints[1])?.position;
    LineSupport::from_endpoints(start, end)
}

fn solve_linear_3x3(m: [[f64; 3]; 3], rhs: [f64; 3]) -> Option<([f64; 2], f64)> {
    let det = determinant_3x3(m);
    if !det.is_finite() || det.abs() <= 1e-12 {
        return None;
    }
    let dx = determinant_3x3([
        [rhs[0], m[0][1], m[0][2]],
        [rhs[1], m[1][1], m[1][2]],
        [rhs[2], m[2][1], m[2][2]],
    ]);
    let dy = determinant_3x3([
        [m[0][0], rhs[0], m[0][2]],
        [m[1][0], rhs[1], m[1][2]],
        [m[2][0], rhs[2], m[2][2]],
    ]);
    let dr = determinant_3x3([
        [m[0][0], m[0][1], rhs[0]],
        [m[1][0], m[1][1], rhs[1]],
        [m[2][0], m[2][1], rhs[2]],
    ]);
    Some(([dx / det, dy / det], dr / det))
}

fn determinant_3x3(m: [[f64; 3]; 3]) -> f64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

impl DocumentSnapshot {
    /// Author one circle tangent to three distinct lines with three line-tangent relations.
    /// Example: `snapshot.create_tangent_circle(sketch, &input, options, ids)?;`.
    pub fn create_tangent_circle(
        &mut self,
        sketch: DocumentSketchId,
        input: &SketchTangentCircleCreation,
        solve_options: SolveOptions,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<SketchTangentCircleReport, SketchLineCreationError> {
        let mut geometry = self
            .current_sketch_authoring_geometry(sketch, solve_options)
            .map_err(SketchLineCreationError::Sketch)?;
        let (center, radius) = solve_tangent_circle(&geometry, input.lines, input.picks)
            .map_err(SketchLineCreationError::Sketch)?;
        let primitive = SketchPrimitiveCreation::Circle {
            center: SketchPointInput::New(center),
            radius,
            construction: input.construction,
        };
        let report = append_primitive(&mut geometry, sketch, &primitive, ids)
            .map_err(SketchLineCreationError::Primitive)?;
        let mut constraints = [SketchConstraintId(0); 3];
        for (slot, line) in constraints.iter_mut().zip(input.lines) {
            let constraint = ids
                .allocate_sketch_constraint(sketch)
                .map_err(SketchLineCreationError::Constraint)?;
            SketchGeometricConstraintCreation::LineTangent {
                line,
                curve: report.entity,
            }
            .append(&mut geometry, constraint)
            .map_err(SketchLineCreationError::Sketch)?;
            *slot = constraint;
        }
        self.sketches
            .replace_geometry(sketch, geometry)
            .map_err(SketchLineCreationError::Sketch)?;
        Ok(SketchTangentCircleReport {
            sketch,
            circle: report.entity,
            center: report.points[0],
            constraints,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_rect(sketch: &mut Sketch2D, min: [f64; 2], max: [f64; 2]) -> [SketchEntityId; 4] {
        let [p0, p1, p2, p3] = [1, 2, 3, 4].map(SketchEntityId);
        sketch.add_point(p0, [min[0], min[1]]).unwrap();
        sketch.add_point(p1, [max[0], min[1]]).unwrap();
        sketch.add_point(p2, [max[0], max[1]]).unwrap();
        sketch.add_point(p3, [min[0], max[1]]).unwrap();
        let [bottom, right, top, left] = [5, 6, 7, 8].map(SketchEntityId);
        sketch.add_line(bottom, [p0, p1]).unwrap();
        sketch.add_line(right, [p1, p2]).unwrap();
        sketch.add_line(top, [p2, p3]).unwrap();
        sketch.add_line(left, [p3, p0]).unwrap();
        [bottom, right, top, left]
    }

    #[test]
    fn square_top_left_right_matches_recorded_center_and_radius() {
        let mut sketch = Sketch2D::default();
        let [_bottom, right, top, left] =
            add_rect(&mut sketch, [-3.4701, -4.2051], [-2.2839, -3.0189]);
        let (center, radius) = solve_tangent_circle(
            &sketch,
            [top, left, right],
            [[-2.877, -3.0189], [-3.4701, -3.612], [-2.2839, -3.612]],
        )
        .unwrap();
        assert!((center[0] - (-2.8770)).abs() < 1e-6, "center {center:?}");
        assert!((center[1] - (-3.6120)).abs() < 1e-6, "center {center:?}");
        assert!((radius - 0.5931).abs() < 1e-6, "radius {radius}");
    }

    #[test]
    fn rectangle_top_left_bottom_matches_recorded_center_and_radius() {
        let mut sketch = Sketch2D::default();
        let [bottom, _right, top, left] = add_rect(
            &mut sketch,
            [-0.146871415, 3.254228585],
            [1.053128585, 4.105171415],
        );
        let (center, radius) = solve_tangent_circle(
            &sketch,
            [top, left, bottom],
            [[0.4, 4.105171415], [-0.146871415, 3.68], [0.4, 3.254228585]],
        )
        .unwrap();
        assert!((center[0] - 0.2786).abs() < 1e-4, "center {center:?}");
        assert!((center[1] - 3.6797).abs() < 1e-4, "center {center:?}");
        assert!((radius - 0.425471415).abs() < 1e-6, "radius {radius}");
    }

    #[test]
    fn triangle_prefers_inscribed_circle() {
        let mut sketch = Sketch2D::default();
        let [p0, p1, p2] = [1, 2, 3].map(SketchEntityId);
        sketch.add_point(p0, [0.0, 0.0]).unwrap();
        sketch.add_point(p1, [4.0, 0.0]).unwrap();
        sketch.add_point(p2, [0.0, 3.0]).unwrap();
        let [l0, l1, l2] = [4, 5, 6].map(SketchEntityId);
        sketch.add_line(l0, [p0, p1]).unwrap();
        sketch.add_line(l1, [p1, p2]).unwrap();
        sketch.add_line(l2, [p2, p0]).unwrap();
        let (center, radius) =
            solve_tangent_circle(&sketch, [l0, l1, l2], [[2.0, 0.0], [2.0, 1.5], [0.0, 1.5]])
                .unwrap();
        assert!((center[0] - 1.0).abs() < 1e-6, "center {center:?}");
        assert!((center[1] - 1.0).abs() < 1e-6, "center {center:?}");
        assert!((radius - 1.0).abs() < 1e-6, "radius {radius}");
    }

    #[test]
    fn duplicate_or_three_parallel_lines_are_refused() {
        let mut sketch = Sketch2D::default();
        let [bottom, _right, top, left] = add_rect(&mut sketch, [0.0, 0.0], [2.0, 2.0]);
        assert!(solve_tangent_circle(&sketch, [top, top, left], [[1.0, 2.0]; 3]).is_err());
        let [p4, p5, l3] = [10, 11, 12].map(SketchEntityId);
        sketch.add_point(p4, [0.0, 4.0]).unwrap();
        sketch.add_point(p5, [2.0, 4.0]).unwrap();
        sketch.add_line(l3, [p4, p5]).unwrap();
        assert!(solve_tangent_circle(&sketch, [bottom, top, l3], [[1.0, 0.0]; 3]).is_err());
    }
}
