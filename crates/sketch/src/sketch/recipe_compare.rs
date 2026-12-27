// SPDX-License-Identifier: GPL-2.0-only
use super::{PlanarConstraint, Sketch2D, SketchConstraint, SketchPoint2D};
impl Sketch2D {
    /// Compare authored recipe bits for history and storage; example: `old.same_recipe(&candidate)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.same_pattern_recipes(other)
            && self.same_dimension_settings(other)
            && self.same_dimension_placements(other)
            && self.same_geometry_recipes(other)
    }

    fn same_pattern_recipes(&self, other: &Self) -> bool {
        self.owned_relations == other.owned_relations
            && self.entity_formats == other.entity_formats
            && self.same_rectangular_patterns(other)
            && self.same_circular_patterns(other)
            && self.same_pattern_offsets(other)
            && self.pattern_radius_links == other.pattern_radius_links
            && same_pattern_point_links(&self.pattern_point_links, &other.pattern_point_links)
    }

    fn same_geometry_recipes(&self, other: &Self) -> bool {
        self.centerlines == other.centerlines
            && self.center_points == other.center_points
            && self.construction_curves == other.construction_curves
            && self.entity_order == other.entity_order
            && self.defining_points == other.defining_points
            && self.lines == other.lines
            && self.arcs == other.arcs
            && self.circles == other.circles
            && same_ellipses(&self.ellipses, &other.ellipses)
            && self.same_spline_recipes(other)
            && self.texts == other.texts
            && self.equation_curves == other.equation_curves
            && same_points(&self.points, &other.points)
            && same_constraints(&self.constraints, &other.constraints)
    }
}

fn same_pattern_point_links(
    first: &[super::SketchPatternPointLink],
    second: &[super::SketchPatternPointLink],
) -> bool {
    first.len() == second.len()
        && first.iter().zip(second).all(|(a, b)| {
            a.source == b.source && a.member == b.member && same_components(a.offset, b.offset)
        })
}
/// Compare two fixed-length float arrays for exact bit-for-bit equality.
pub fn same_components<const N: usize>(first: [f64; N], second: [f64; N]) -> bool {
    first
        .into_iter()
        .zip(second)
        .all(|(first, second)| first.to_bits() == second.to_bits())
}
fn same_points(first: &[SketchPoint2D], second: &[SketchPoint2D]) -> bool {
    first.len() == second.len()
        && first.iter().zip(second).all(|(first, second)| {
            first.id == second.id && same_components(first.position, second.position)
        })
}
fn same_constraints(first: &[SketchConstraint], second: &[SketchConstraint]) -> bool {
    first.len() == second.len()
        && first.iter().zip(second).all(|(first, second)| {
            first.id == second.id && same_relation(&first.relation, &second.relation)
        })
}
pub(super) fn same_relation(first: &PlanarConstraint, second: &PlanarConstraint) -> bool {
    use PlanarConstraint as C;
    match (first, second) {
        (C::Ground { points: a }, C::Ground { points: b }) => same_points(a, b),
        (
            C::Fix {
                point: ap,
                position: a,
            },
            C::Fix {
                point: bp,
                position: b,
            },
        ) => ap == bp && same_components(*a, *b),
        (C::FixCircle { .. }, C::FixCircle { .. }) => same_fix_circle(first, second),
        _ => first == second,
    }
}

fn same_fix_circle(first: &PlanarConstraint, second: &PlanarConstraint) -> bool {
    let (
        PlanarConstraint::FixCircle {
            circle: ac,
            center: ax,
            radius: ar,
        },
        PlanarConstraint::FixCircle {
            circle: bc,
            center: bx,
            radius: br,
        },
    ) = (first, second)
    else {
        return false;
    };
    ac == bc && same_components(*ax, *bx) && ar.to_bits() == br.to_bits()
}

fn same_ellipses(first: &[super::SketchEllipse2D], second: &[super::SketchEllipse2D]) -> bool {
    first.len() == second.len()
        && first.iter().zip(second).all(|(first, second)| {
            first.id() == second.id()
                && first.center() == second.center()
                && same_components(first.major_axis(), second.major_axis())
                && same_components(first.radii(), second.radii())
        })
}

impl Sketch2D {
    fn same_rectangular_patterns(&self, other: &Self) -> bool {
        self.rectangular_patterns.len() == other.rectangular_patterns.len()
            && self
                .rectangular_patterns
                .iter()
                .zip(&other.rectangular_patterns)
                .all(|(a, b)| {
                    a.id == b.id
                        && a.members == b.members
                        && same_rect_def(&a.definition, &b.definition)
                })
    }
    fn same_circular_patterns(&self, other: &Self) -> bool {
        self.circular_patterns.len() == other.circular_patterns.len()
            && self
                .circular_patterns
                .iter()
                .zip(&other.circular_patterns)
                .all(|(a, b)| {
                    a.id == b.id
                        && a.members == b.members
                        && same_circ_def(&a.definition, &b.definition)
                })
    }
    fn same_pattern_offsets(&self, other: &Self) -> bool {
        self.pattern_offsets.len() == other.pattern_offsets.len()
            && self
                .pattern_offsets
                .iter()
                .zip(&other.pattern_offsets)
                .all(|(a, b)| {
                    a.member == b.member
                        && a.terms.len() == b.terms.len()
                        && a.terms.iter().zip(&b.terms).all(|(x, y)| {
                            x.parameter == y.parameter
                                && same_components(x.coefficient, y.coefficient)
                        })
                })
    }
}

fn same_rect_def(
    a: &super::rectangular_pattern::SketchRectangularPatternDefinition,
    b: &super::rectangular_pattern::SketchRectangularPatternDefinition,
) -> bool {
    a.seed == b.seed
        && a.counts == b.counts
        && a.spacing == b.spacing
        && a.fitted == b.fitted
        && a.suppressed == b.suppressed
        && a.directions
            .into_iter()
            .zip(b.directions)
            .all(|(x, y)| same_components(x, y))
}

fn same_circ_def(
    a: &super::circular_pattern::SketchCircularPatternDefinition,
    b: &super::circular_pattern::SketchCircularPatternDefinition,
) -> bool {
    a.seed == b.seed
        && a.count == b.count
        && a.count_value.map(f64::to_bits) == b.count_value.map(f64::to_bits)
        && a.fitted == b.fitted
        && a.reverse == b.reverse
        && a.symmetric == b.symmetric
        && a.boundary == b.boundary
        && a.suppressed == b.suppressed
        && same_components(a.center, b.center)
        && a.sweep_radians.to_bits() == b.sweep_radians.to_bits()
}
