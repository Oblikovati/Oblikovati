// SPDX-License-Identifier: GPL-2.0-only
//! Fixed-entity colors and lock glyph overlays for 3D Spatial Sketch Fix constraints.
use super::line::SpatialLineToolState;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchArc, SpatialSketchFixConstraint, SpatialSketchLine,
    },
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;

const FIXED_WHITE: Rgba = Rgba {
    r: 0.96,
    g: 0.96,
    b: 0.98,
    a: 1.0,
};
const LINE_PURPLE: Rgba = Rgba {
    r: 0.68,
    g: 0.32,
    b: 0.92,
    a: 1.0,
};
const LINE_SELECTED_BLUE: Rgba = Rgba {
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
const LOCK_RED: Rgba = Rgba {
    r: 0.92,
    g: 0.24,
    b: 0.24,
    a: 1.0,
};
const LOCK_NEUTRAL: Rgba = Rgba {
    r: 0.92,
    g: 0.94,
    b: 0.96,
    a: 1.0,
};

pub(in crate::owner) fn spatial_line_color(
    sketch: &SpatialSketch,
    line: &SpatialSketchLine,
    state: &SpatialLineToolState,
    selected: bool,
    axis_selected: bool,
) -> Rgba {
    let axis_hovered = state
        .spline
        .hovered_axis_constraint
        .filter(|(sid, _)| *sid == sketch.id())
        .and_then(|(_, cid)| sketch.axis_constraints().iter().find(|c| c.id == cid))
        .is_some_and(|c| c.line == line.id);
    if axis_hovered
        || super::perpendicular::is_line_highlighted_green_by_perpendicular(sketch, line.id, state)
        || state.extend.is_highlighted_line(sketch.id(), line.id)
        || state.split.is_highlighted_line(sketch.id(), line.id)
    {
        return HOVER_GREEN;
    }
    if selected && !(line.construction && state.spline.construction_just_enabled && !axis_selected)
    {
        LINE_SELECTED_BLUE
    } else if sketch.is_entity_fixed(line.id) {
        FIXED_WHITE
    } else if line.construction {
        super::spline::CONSTRUCTION_CYAN
    } else {
        LINE_PURPLE
    }
}

pub(in crate::owner) fn spatial_arc_color(
    sketch: &SpatialSketch,
    arc: &SpatialSketchArc,
    state: &SpatialLineToolState,
    selected: bool,
    hovered: bool,
) -> Rgba {
    if selected && !(arc.construction && state.spline.construction_just_enabled) {
        LINE_SELECTED_BLUE
    } else if hovered {
        HOVER_GREEN
    } else if sketch.is_entity_fixed(arc.id) {
        FIXED_WHITE
    } else if arc.construction {
        super::spline::CONSTRUCTION_CYAN
    } else {
        LINE_PURPLE
    }
}

pub(in crate::owner) fn spatial_free_point_color(
    sketch: &SpatialSketch,
    point_id: SketchEntityId,
    selected: bool,
    hovered: bool,
) -> Rgba {
    if selected {
        LINE_SELECTED_BLUE
    } else if hovered {
        HOVER_GREEN
    } else if sketch.is_entity_fixed(point_id) {
        FIXED_WHITE
    } else {
        LINE_PURPLE
    }
}

pub(in crate::owner) fn append_fix_lock_glyphs(
    axes: &mut Vec<ViewportDatumAxis>,
    sketch: &SpatialSketch,
    state: &SpatialLineToolState,
    active_spatial: Option<DocumentSketchId>,
) {
    if active_spatial != Some(sketch.id()) {
        return;
    }
    for fix in sketch.fix_constraints() {
        if fix.hidden {
            continue;
        }
        let shown = super::super::line::visibility::entity_glyph_shown(
            sketch.id(),
            fix.entity,
            state.constraint_visibility.applied.fix,
            state,
        );
        if !shown {
            continue;
        }
        let Some(pos) = fix_lock_position(sketch, fix) else {
            continue;
        };
        let is_selected = state.selected_line == Some((sketch.id(), fix.entity))
            || state.arc.selected_arc == Some((sketch.id(), fix.entity))
            || state.arc.selected_point == Some((sketch.id(), fix.entity));
        let color = if is_selected { LOCK_RED } else { LOCK_NEUTRAL };
        push_lock_glyph(axes, pos, color);
    }
}

fn fix_lock_position(sketch: &SpatialSketch, fix: &SpatialSketchFixConstraint) -> Option<[f64; 3]> {
    if let Some(line) = sketch.line(fix.entity)
        && let Some((a, b)) = sketch.line_endpoints(line)
    {
        return Some([
            (a[0] + b[0]) * 0.5,
            (a[1] + b[1]) * 0.5 + 0.30,
            (a[2] + b[2]) * 0.5,
        ]);
    }
    if let Some(arc) = sketch.arc(fix.entity)
        && let Some((center, start, _)) = sketch.arc_points(arc)
    {
        let pts = arc.sample_points(center, start, 8);
        let mid = pts[pts.len() / 2];
        return Some([mid[0], mid[1] + 0.30, mid[2]]);
    }
    sketch
        .point(fix.entity)
        .map(|p| [p.position[0], p.position[1] + 0.28, p.position[2]])
}

fn push_lock_glyph(axes: &mut Vec<ViewportDatumAxis>, center: [f64; 3], color: Rgba) {
    let [x, y, z] = center;
    let (w, h, sw, sh) = (0.14, 0.12, 0.08, 0.10);
    let segments = [
        ([x - w, y - h, z], [x + w, y - h, z]),
        ([x + w, y - h, z], [x + w, y + h, z]),
        ([x + w, y + h, z], [x - w, y + h, z]),
        ([x - w, y + h, z], [x - w, y - h, z]),
        ([x - sw, y + h, z], [x - sw, y + h + sh, z]),
        ([x - sw, y + h + sh, z], [x + sw, y + h + sh, z]),
        ([x + sw, y + h + sh, z], [x + sw, y + h, z]),
    ];
    for (a, b) in segments {
        let item = ViewportDatumAxis {
            endpoints: [a, b],
            color: color.clone(),
            width: 2.0,
            selected: false,
        };
        if item.validate().is_ok() {
            axes.push(item);
        }
    }
}

pub(super) fn pick_show_constraints_target(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<(super::SpatialFixTarget, usize)> {
    let count = |id| super::parallel::count_entity_constraints(spatial, id);
    let point_tol = tol.min(0.28);
    if let Some((id, n)) = spatial.points().iter().find_map(|pt| {
        (super::pick::ray_distance_to_point(ray, pt.position) <= point_tol)
            .then(|| (pt.id, count(pt.id)))
            .filter(|(_, n)| *n > 0)
    }) {
        return Some((super::SpatialFixTarget::Point(id), n));
    }
    if let Some((id, n)) = spatial.arcs().iter().find_map(|arc| {
        super::select::ray_hits_arc(ray, spatial, arc, tol)
            .map(|_| (arc.id, count(arc.id)))
            .filter(|(_, n)| *n > 0)
    }) {
        return Some((super::SpatialFixTarget::Arc(id), n));
    }
    if let Some((id, n)) = spatial.lines().iter().find_map(|line| {
        spatial
            .line_endpoints(line)
            .is_some_and(|(a, b)| super::owner_sweep::ray_hits_segment(ray, [a, b], tol))
            .then(|| (line.id, count(line.id)))
            .filter(|(_, n)| *n > 0)
    }) {
        return Some((super::SpatialFixTarget::Line(id), n));
    }
    super::pick_fix_target(spatial, ray, tol).map(|t| (t, count(t.entity_id())))
}
