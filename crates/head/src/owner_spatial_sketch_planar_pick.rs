// SPDX-License-Identifier: GPL-2.0-only
//! Planar cross-sketch picking/rendering and 3D length dimension geometry helpers.
use super::line::SpatialLineToolState;
use super::owner_sweep;
use super::pick::ray_distance_to_point;
use oblikovati_gui::GuiSpatialPlanarSelectionKind;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::work_plane::WorkPlaneResolver,
    history::DocumentSnapshot,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchDimension, SpatialSketchDimensionKind},
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;

const PLANAR_GRAY: Rgba = Rgba {
    r: 0.55,
    g: 0.72,
    b: 0.92,
    a: 0.9,
};
const SELECTED_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};
const HOVER_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};

pub(in crate::owner) type LengthDimensionSegments = ([[f64; 3]; 2], [[f64; 3]; 2], [[f64; 3]; 2]);

pub(in crate::owner) fn length_dimension_segments(
    sketch: &SpatialSketch,
    dim: &SpatialSketchDimension,
) -> Option<LengthDimensionSegments> {
    let SpatialSketchDimensionKind::Length { line } = dim.kind else {
        return None;
    };
    let line_obj = sketch.line(line)?;
    let (a, b) = sketch.line_endpoints(line_obj)?;
    let mid = [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ];
    let off = [
        dim.text_position[0] - mid[0],
        dim.text_position[1] - mid[1],
        dim.text_position[2] - mid[2],
    ];
    let a_ext = [a[0] + off[0], a[1] + off[1], a[2] + off[2]];
    let b_ext = [b[0] + off[0], b[1] + off[1], b[2] + off[2]];
    Some(([a_ext, b_ext], [a, a_ext], [b, b_ext]))
}

pub(in crate::owner) fn ray_hits_spatial_dimension(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    dim: &SpatialSketchDimension,
    tol: f64,
) -> bool {
    if ray_distance_to_point(ray, dim.text_position) <= tol.max(0.45) {
        return true;
    }
    if let Some((dim_line, ext_a, ext_b)) = length_dimension_segments(sketch, dim) {
        let seg_tol = tol.max(0.32);
        return owner_sweep::ray_hits_segment(ray, dim_line, seg_tol)
            || owner_sweep::ray_hits_segment(ray, ext_a, seg_tol)
            || owner_sweep::ray_hits_segment(ray, ext_b, seg_tol);
    }
    false
}

pub(in crate::owner) fn pick_visible_planar_entity(
    snapshot: &DocumentSnapshot,
    planes: Option<&dyn WorkPlaneResolver>,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<(DocumentSketchId, u64, GuiSpatialPlanarSelectionKind, String)> {
    let pt_tol = tol.min(0.28);
    for sketch in snapshot.sketches.sketches() {
        if !sketch.visible() {
            continue;
        }
        let Ok(plane) = sketch.plane(planes) else {
            continue;
        };
        let geom = sketch.geometry();
        for (constraint, _) in geom.dimensional_constraints() {
            if let Ok(Some(pt2)) = geom.dimension_text_point(constraint.id)
                && let Ok(pos3) = plane.to_model(pt2)
                && ray_distance_to_point(ray, pos3) <= tol.max(0.45)
            {
                return Some((
                    sketch.id(),
                    constraint.id.0,
                    GuiSpatialPlanarSelectionKind::Dimension,
                    format!("1. Dimension ({})", sketch.name()),
                ));
            }
        }
        for circle in geom.circles() {
            if let Ok(center) = geom.point(circle.center)
                && let Ok(c3) = plane.to_model(center.position)
                && ray_distance_to_point(ray, c3) <= pt_tol
            {
                return Some((
                    sketch.id(),
                    circle.center.0,
                    GuiSpatialPlanarSelectionKind::CircleCenter,
                    format!("1. Point ({})", sketch.name()),
                ));
            }
        }
        for ellipse in geom.ellipses() {
            if let Ok(center) = geom.point(ellipse.center())
                && let Ok(c3) = plane.to_model(center.position)
                && ray_distance_to_point(ray, c3) <= pt_tol
            {
                return Some((
                    sketch.id(),
                    ellipse.center().0,
                    GuiSpatialPlanarSelectionKind::EllipseCenter,
                    format!("1. Point ({})", sketch.name()),
                ));
            }
        }
        for pt in geom.points() {
            if let Ok(pos3) = plane.to_model(pt.position)
                && ray_distance_to_point(ray, pos3) <= pt_tol
            {
                return Some((
                    sketch.id(),
                    pt.id.0,
                    GuiSpatialPlanarSelectionKind::Point,
                    format!("1. Point ({})", sketch.name()),
                ));
            }
        }
        for circle in geom.circles() {
            if let Ok(center) = geom.point(circle.center)
                && ray_hits_planar_circle(ray, &plane, center.position, circle.radius, tol)
            {
                return Some((
                    sketch.id(),
                    circle.id.0,
                    GuiSpatialPlanarSelectionKind::Circle,
                    format!("1. Curve ({})", sketch.name()),
                ));
            }
        }
        for ellipse in geom.ellipses() {
            if let Ok(center) = geom.point(ellipse.center())
                && ray_hits_planar_ellipse(ray, &plane, center.position, ellipse, tol)
            {
                return Some((
                    sketch.id(),
                    ellipse.id().0,
                    GuiSpatialPlanarSelectionKind::Ellipse,
                    format!("1. Curve ({})", sketch.name()),
                ));
            }
        }
        for line in geom.lines() {
            if let (Ok(a), Ok(b)) = (geom.point(line.endpoints[0]), geom.point(line.endpoints[1]))
                && let (Ok(a3), Ok(b3)) = (plane.to_model(a.position), plane.to_model(b.position))
                && owner_sweep::ray_hits_segment(ray, [a3, b3], tol)
            {
                return Some((
                    sketch.id(),
                    line.id.0,
                    GuiSpatialPlanarSelectionKind::Line,
                    format!("1. Curve ({})", sketch.name()),
                ));
            }
        }
    }
    None
}

fn ray_hits_planar_circle(
    ray: [[f64; 3]; 2],
    plane: &oblikovati_model::sketch::SketchPlane,
    center: [f64; 2],
    radius: f64,
    tol: f64,
) -> bool {
    let steps = 32;
    let mut prev: Option<[f64; 3]> = None;
    for i in 0..=steps {
        let ang = std::f64::consts::TAU * (i as f64) / (steps as f64);
        let p2 = [
            center[0] + radius * ang.cos(),
            center[1] + radius * ang.sin(),
        ];
        let Ok(p3) = plane.to_model(p2) else {
            continue;
        };
        if let Some(a) = prev
            && owner_sweep::ray_hits_segment(ray, [a, p3], tol)
        {
            return true;
        }
        prev = Some(p3);
    }
    false
}

fn ray_hits_planar_ellipse(
    ray: [[f64; 3]; 2],
    plane: &oblikovati_model::sketch::SketchPlane,
    center: [f64; 2],
    ellipse: &oblikovati_model::sketch::SketchEllipse2D,
    tol: f64,
) -> bool {
    let steps = 36;
    let mut prev: Option<[f64; 3]> = None;
    for i in 0..=steps {
        let t = std::f64::consts::TAU * (i as f64) / (steps as f64);
        let Ok(eval) = ellipse.evaluate(center, t) else {
            continue;
        };
        let Ok(p3) = plane.to_model(eval.position) else {
            continue;
        };
        if let Some(a) = prev
            && owner_sweep::ray_hits_segment(ray, [a, p3], tol)
        {
            return true;
        }
        prev = Some(p3);
    }
    false
}

pub(in crate::owner) fn append_visible_planar_extras(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &oblikovati_model::document_sketch::PlacedSketch,
    plane: &oblikovati_model::sketch::SketchPlane,
    state: &SpatialLineToolState,
) {
    let geom = sketch.geometry();
    let sid = sketch.id();
    for circle in geom.circles() {
        let Ok(center) = geom.point(circle.center) else {
            continue;
        };
        let sel = state.planar_selection
            == Some((sid, circle.id.0, GuiSpatialPlanarSelectionKind::Circle));
        let hov = !sel
            && state.hovered_planar
                == Some((sid, circle.id.0, GuiSpatialPlanarSelectionKind::Circle));
        let color = planar_color(sel, hov);
        let width = if sel { 2.6 } else { 1.8 };
        let steps = 32;
        let mut prev: Option<[f64; 3]> = None;
        for i in 0..=steps {
            let ang = std::f64::consts::TAU * (i as f64) / (steps as f64);
            let p2 = [
                center.position[0] + circle.radius * ang.cos(),
                center.position[1] + circle.radius * ang.sin(),
            ];
            let Ok(p3) = plane.to_model(p2) else {
                continue;
            };
            if let Some(a) = prev {
                push_axis(axes, a, p3, color.clone(), width, sel);
            }
            prev = Some(p3);
        }
        if let Ok(c3) = plane.to_model(center.position) {
            let c_sel = state.planar_selection
                == Some((
                    sid,
                    circle.center.0,
                    GuiSpatialPlanarSelectionKind::CircleCenter,
                ));
            let c_hov = !c_sel
                && state.hovered_planar
                    == Some((
                        sid,
                        circle.center.0,
                        GuiSpatialPlanarSelectionKind::CircleCenter,
                    ));
            push_cross(axes, c3, 0.14, planar_color(c_sel, c_hov), c_sel);
        }
    }
    for ellipse in geom.ellipses() {
        let Ok(center) = geom.point(ellipse.center()) else {
            continue;
        };
        let sel = state.planar_selection
            == Some((sid, ellipse.id().0, GuiSpatialPlanarSelectionKind::Ellipse));
        let hov = !sel
            && state.hovered_planar
                == Some((sid, ellipse.id().0, GuiSpatialPlanarSelectionKind::Ellipse));
        let color = planar_color(sel, hov);
        let width = if sel { 2.6 } else { 1.8 };
        let steps = 36;
        let mut prev: Option<[f64; 3]> = None;
        for i in 0..=steps {
            let t = std::f64::consts::TAU * (i as f64) / (steps as f64);
            let Ok(eval) = ellipse.evaluate(center.position, t) else {
                continue;
            };
            let Ok(p3) = plane.to_model(eval.position) else {
                continue;
            };
            if let Some(a) = prev {
                push_axis(axes, a, p3, color.clone(), width, sel);
            }
            prev = Some(p3);
        }
        if let Ok(c3) = plane.to_model(center.position) {
            let c_sel = state.planar_selection
                == Some((
                    sid,
                    ellipse.center().0,
                    GuiSpatialPlanarSelectionKind::EllipseCenter,
                ));
            let c_hov = !c_sel
                && state.hovered_planar
                    == Some((
                        sid,
                        ellipse.center().0,
                        GuiSpatialPlanarSelectionKind::EllipseCenter,
                    ));
            push_cross(axes, c3, 0.14, planar_color(c_sel, c_hov), c_sel);
        }
    }
}

fn planar_color(selected: bool, hovered: bool) -> Rgba {
    if selected {
        SELECTED_BLUE
    } else if hovered {
        HOVER_GREEN
    } else {
        PLANAR_GRAY
    }
}

fn push_axis(
    axes: &mut Vec<ViewportDatumAxis>,
    a: [f64; 3],
    b: [f64; 3],
    color: Rgba,
    width: f32,
    selected: bool,
) {
    let item = ViewportDatumAxis {
        endpoints: [a, b],
        color,
        width,
        selected,
    };
    if item.validate().is_ok() {
        axes.push(item);
    }
}

fn push_cross(
    axes: &mut Vec<ViewportDatumAxis>,
    c: [f64; 3],
    half: f64,
    color: Rgba,
    selected: bool,
) {
    let w = if selected { 2.4 } else { 1.6 };
    push_axis(
        axes,
        [c[0] - half, c[1], c[2]],
        [c[0] + half, c[1], c[2]],
        color.clone(),
        w,
        selected,
    );
    push_axis(
        axes,
        [c[0], c[1] - half, c[2]],
        [c[0], c[1] + half, c[2]],
        color,
        w,
        selected,
    );
}

pub(in crate::owner) fn dimension_reaches_point(
    sketch: &SpatialSketch,
    dim: &SpatialSketchDimension,
    target: [f64; 3],
    tol: f64,
) -> bool {
    let SpatialSketchDimensionKind::Length { line } = dim.kind else {
        return false;
    };
    let Some(line_obj) = sketch.line(line) else {
        return false;
    };
    let Some((a, b)) = sketch.line_endpoints(line_obj) else {
        return false;
    };
    super::pick::distance3(a, target) <= tol || super::pick::distance3(b, target) <= tol
}

pub(in crate::owner) fn first_spatial_dimension_hit(
    ray: [[f64; 3]; 2],
    sketch: &SpatialSketch,
    tol: f64,
) -> Option<SketchEntityId> {
    sketch
        .dimensions()
        .iter()
        .find(|dim| ray_hits_spatial_dimension(ray, sketch, dim, tol))
        .map(|dim| dim.id)
}
