// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_model::sketch::{
    CircumcircleOptions, SketchCircleConstruction, SketchCircularPlacementCheck, SketchError,
    SketchPlacementRecipe,
};
pub(super) fn center_recipe(
    [center, start, end]: [[f64; 2]; 3],
    construction: &dyn SketchCircleConstruction,
) -> Result<SketchPlacementRecipe, SketchError> {
    let ccw = construction
        .arc_direction([center, start, end])
        .map_err(|cause| SketchError::Definition(cause.to_string()))?;
    let mut recipe = SketchPlacementRecipe::arc(center, [start, end], ccw)?;
    let delta = [start[0] - center[0], start[1] - center[1]];
    recipe.fields.insert(
        1,
        oblikovati_model::sketch::SketchPlacementField {
            label: "Start angle".into(),
            value: delta[1].atan2(delta[0]),
            witness: [center, start],
            binding: oblikovati_model::sketch::SketchPlacementBinding::PointAngle([0, 1]),
        },
    );
    Ok(recipe)
}
pub(super) fn circular_recipe(
    points: [[f64; 2]; 3],
    kind: CircularRecipeKind,
    options: CircumcircleOptions,
    construction: &dyn SketchCircleConstruction,
) -> Result<SketchPlacementRecipe, SketchError> {
    let seed = construction
        .circumcircle(points, options)
        .map_err(|cause| SketchError::Definition(cause.to_string()))?;
    let mut recipe = kind.build(seed, [points[0], points[2]])?;
    recipe.circular_checks.push(SketchCircularPlacementCheck {
        member: 0,
        cap_members: if matches!(kind, CircularRecipeKind::Slot { .. }) {
            Some([3, 1])
        } else {
            None
        },
        points,
        options,
    });
    Ok(recipe)
}
pub(super) fn radial_recipe(
    [center, rim]: [[f64; 2]; 2],
) -> Result<SketchPlacementRecipe, SketchError> {
    let radius = (rim[0] - center[0]).hypot(rim[1] - center[1]);
    SketchPlacementRecipe::circle(center, radius)
}

#[derive(Clone, Copy)]
pub(super) enum CircularRecipeKind {
    Circle,
    Arc,
    Slot { width: f64 },
}
impl CircularRecipeKind {
    fn build(
        self,
        seed: oblikovati_model::sketch::PlanarCircumcircle,
        endpoints: [[f64; 2]; 2],
    ) -> Result<SketchPlacementRecipe, SketchError> {
        match self {
            Self::Circle => SketchPlacementRecipe::circle(seed.center, seed.radius),
            Self::Arc => SketchPlacementRecipe::arc(seed.center, endpoints, seed.counter_clockwise),
            Self::Slot { width } => SketchPlacementRecipe::arc_slot(
                seed.center,
                endpoints,
                width,
                seed.counter_clockwise,
            ),
        }
    }
}
pub(super) fn center_slot_recipe(
    points: [[f64; 2]; 3],
    width: f64,
    construction: &dyn SketchCircleConstruction,
) -> Result<SketchPlacementRecipe, SketchError> {
    let ccw = construction
        .arc_direction(points)
        .map_err(|cause| SketchError::Definition(cause.to_string()))?;
    SketchPlacementRecipe::arc_slot(points[0], [points[1], points[2]], width, ccw)
}
pub(super) fn center_point_arc_slot_recipe(
    points: [[f64; 2]; 3],
    point_on_slot: [f64; 2],
    construction: &dyn SketchCircleConstruction,
) -> Result<SketchPlacementRecipe, SketchError> {
    let ccw = construction
        .arc_direction(points)
        .map_err(|cause| SketchError::Definition(cause.to_string()))?;
    SketchPlacementRecipe::center_point_arc_slot(
        points[0],
        [points[1], points[2]],
        point_on_slot,
        ccw,
    )
}
pub(super) fn three_point_arc_slot_recipe(
    [start, end, through]: [[f64; 2]; 3],
    width_point: [f64; 2],
    options: CircumcircleOptions,
    construction: &dyn SketchCircleConstruction,
) -> Result<SketchPlacementRecipe, SketchError> {
    let points = [start, through, end];
    let seed = construction
        .circumcircle(points, options)
        .map_err(|cause| SketchError::Definition(cause.to_string()))?;
    let width = arc_slot_width_from_point(
        seed.center,
        seed.radius,
        [start, end],
        seed.counter_clockwise,
        width_point,
    )?;
    let mut recipe = SketchPlacementRecipe::three_point_arc_slot(
        seed.center,
        [start, end],
        width,
        seed.counter_clockwise,
    )?;
    recipe.circular_checks.push(SketchCircularPlacementCheck {
        member: 0,
        cap_members: Some([3, 1]),
        points,
        options,
    });
    Ok(recipe)
}
fn arc_slot_width_from_point(
    center: [f64; 2],
    radius: f64,
    [start, end]: [[f64; 2]; 2],
    ccw: bool,
    point: [f64; 2],
) -> Result<f64, SketchError> {
    let angle = |p: [f64; 2]| (p[1] - center[1]).atan2(p[0] - center[0]);
    let a0 = angle(start);
    let a1 = angle(end);
    let ap = angle(point);
    let delta = |from: f64, to: f64| {
        if ccw {
            (to - from).rem_euclid(std::f64::consts::TAU)
        } else {
            (from - to).rem_euclid(std::f64::consts::TAU)
        }
    };
    let on_arc = delta(a0, ap) <= delta(a0, a1);
    let half_width = if on_arc {
        ((point[0] - center[0]).hypot(point[1] - center[1]) - radius).abs()
    } else {
        (point[0] - start[0])
            .hypot(point[1] - start[1])
            .min((point[0] - end[0]).hypot(point[1] - end[1]))
    };
    let width = 2.0 * half_width;
    if !width.is_finite() || width <= 0.0 {
        return Err(SketchError::Definition(format!(
            "slot width {width}: expected a point away from the center arc"
        )));
    }
    Ok(width)
}
