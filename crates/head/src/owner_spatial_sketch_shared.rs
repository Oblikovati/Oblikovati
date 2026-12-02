// SPDX-License-Identifier: GPL-2.0-only
//! Shared query, geometry, constraint, and glyph helpers for 3D Spatial Sketch modules.
use oblikovati_gui::GuiOriginPlaneKind;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchControlVertexSpline, SpatialSketchLine, SpatialSketchPoint,
    },
    theme::Rgba,
};
use oblikovati_viewport::{ViewportDatumAxis, ViewportDatumPlane};

impl_desktop_owner! {
    pub(in crate::owner) fn query_spatial_sketch<T>(
        &self,
        document: u64,
        sketch_id: DocumentSketchId,
        f: impl FnOnce(&SpatialSketch) -> Option<T>,
    ) -> Result<Option<T>, String> {
        let session = self.workspace_session(document)?;
        let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
            return Ok(None);
        };
        Ok(f(spatial))
    }

    pub(in crate::owner) fn update_spatial_sketch_with<T>(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        label: &str,
        f: impl FnOnce(
            SpatialSketch,
            &mut oblikovati_model::history::RecipeReservations<'_>,
        ) -> Result<(SpatialSketch, T), String>,
    ) -> Result<T, String> {
        let out = self.mutate_spatial_sketch(document, sketch_id, label, f)?;
        self.part_scenes.invalidate_presentation();
        Ok(out)
    }
}

pub(in crate::owner) const COLOR_PURPLE: Rgba = Rgba {
    r: 0.68,
    g: 0.32,
    b: 0.92,
    a: 1.0,
};
pub(in crate::owner) const COLOR_SELECTED_BLUE: Rgba = Rgba {
    r: 0.20,
    g: 0.55,
    b: 1.0,
    a: 1.0,
};
pub(in crate::owner) const COLOR_PREVIEW_WHITE: Rgba = Rgba {
    r: 0.92,
    g: 0.94,
    b: 0.98,
    a: 0.95,
};
pub(in crate::owner) const COLOR_HOVER_GREEN: Rgba = Rgba {
    r: 0.15,
    g: 0.85,
    b: 0.25,
    a: 1.0,
};

pub(in crate::owner) fn pick_spatial_line_by_ray(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SketchEntityId> {
    spatial.lines().iter().find_map(|line| {
        let (a, b) = spatial.line_endpoints(line)?;
        super::owner_sweep::ray_hits_segment(ray, [a, b], tol).then_some(line.id)
    })
}

pub(in crate::owner) fn pick_spatial_spline_by_ray(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SketchEntityId> {
    spatial.splines().iter().find_map(|spline| {
        super::spline::ray_hits_spline(ray, spatial, spline, tol).map(|_| spline.id)
    })
}

pub(in crate::owner) fn order_by_fix_priority(
    spatial: &SpatialSketch,
    first_id: SketchEntityId,
    second_id: SketchEntityId,
) -> (SketchEntityId, SketchEntityId) {
    let first_fixed = spatial.is_entity_fixed(first_id);
    let second_fixed = spatial.is_entity_fixed(second_id);
    if second_fixed && !first_fixed {
        (second_id, first_id)
    } else {
        (first_id, second_id)
    }
}

pub(in crate::owner) struct LinePairEndpoints {
    pub ref_endpoints: [SketchEntityId; 2],
    pub mov_endpoints: [SketchEntityId; 2],
    pub ref_a: [f64; 3],
    pub ref_b: [f64; 3],
    pub mov_a: [f64; 3],
    pub mov_b: [f64; 3],
}

pub(in crate::owner) fn resolve_line_pair_endpoints(
    spatial: &SpatialSketch,
    ref_id: SketchEntityId,
    mov_id: SketchEntityId,
) -> Result<LinePairEndpoints, String> {
    let ref_line = spatial
        .line(ref_id)
        .ok_or_else(|| format!("line {ref_id:?}: not found"))?;
    let (ref_a, ref_b) = spatial
        .line_endpoints(ref_line)
        .ok_or_else(|| format!("line {ref_id:?}: missing endpoints"))?;
    let mov_line = spatial
        .line(mov_id)
        .ok_or_else(|| format!("line {mov_id:?}: not found"))?;
    let (mov_a, mov_b) = spatial
        .line_endpoints(mov_line)
        .ok_or_else(|| format!("line {mov_id:?}: missing endpoints"))?;
    Ok(LinePairEndpoints {
        ref_endpoints: ref_line.endpoints,
        mov_endpoints: mov_line.endpoints,
        ref_a,
        ref_b,
        mov_a,
        mov_b,
    })
}

pub(in crate::owner) fn update_point_position(
    points: &mut [SpatialSketchPoint],
    id: SketchEntityId,
    pos: [f64; 3],
) {
    if let Some(slot) = points.iter_mut().find(|p| p.id == id) {
        slot.position = pos;
    }
}

pub(in crate::owner) fn ensure_spatial_point(
    points: &mut Vec<SpatialSketchPoint>,
    ids: &mut oblikovati_model::history::RecipeReservations<'_>,
    position: [f64; 3],
    existing: Option<SketchEntityId>,
) -> Result<SketchEntityId, String> {
    match existing {
        Some(id) if points.iter().any(|p| p.id == id) => Ok(id),
        _ => {
            let id = ids
                .allocate_sketch_entity()
                .map_err(|cause| cause.to_string())?;
            points.push(SpatialSketchPoint { id, position });
            Ok(id)
        }
    }
}

pub(in crate::owner) fn updated_points_for_segment(
    spatial: &SpatialSketch,
    endpoints: [SketchEntityId; 2],
    new_a: [f64; 3],
    new_b: [f64; 3],
) -> Vec<SpatialSketchPoint> {
    let mut points = spatial.points().to_vec();
    update_point_position(&mut points, endpoints[0], new_a);
    update_point_position(&mut points, endpoints[1], new_b);
    points
}

pub(in crate::owner) struct SplineLineConnection {
    pub at_spline_end: bool,
    pub shared_pos: [f64; 3],
    pub free_point_id: SketchEntityId,
    pub free_pos: [f64; 3],
}

pub(in crate::owner) fn resolve_spline_line_connection(
    spatial: &SpatialSketch,
    spline: &SpatialSketchControlVertexSpline,
    line: &SpatialSketchLine,
) -> Option<SplineLineConnection> {
    let start_id = *spline.control_vertices.first()?;
    let end_id = *spline.control_vertices.last()?;
    let start_pos = spatial.point(start_id)?.position;
    let end_pos = spatial.point(end_id)?.position;
    let [la, lb] = line.endpoints;
    let pa = spatial.point(la)?.position;
    let pb = spatial.point(lb)?.position;
    const TOL: f64 = 1e-4;
    for (at_spline_end, target_id, target_pos) in
        [(true, end_id, end_pos), (false, start_id, start_pos)]
    {
        if la == target_id || super::pick::distance3(pa, target_pos) <= TOL {
            return Some(SplineLineConnection {
                at_spline_end,
                shared_pos: target_pos,
                free_point_id: lb,
                free_pos: pb,
            });
        }
        if lb == target_id || super::pick::distance3(pb, target_pos) <= TOL {
            return Some(SplineLineConnection {
                at_spline_end,
                shared_pos: target_pos,
                free_point_id: la,
                free_pos: pa,
            });
        }
    }
    None
}

pub(in crate::owner) fn pick_connected_line_for_spline(
    spatial: &SpatialSketch,
    spline_id: SketchEntityId,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SketchEntityId> {
    let spline = spatial.spline(spline_id)?;
    spatial.lines().iter().find_map(|line| {
        resolve_spline_line_connection(spatial, spline, line)?;
        let (a, b) = spatial.line_endpoints(line)?;
        super::owner_sweep::ray_hits_segment(ray, [a, b], tol).then_some(line.id)
    })
}

pub(in crate::owner) fn push_datum_glyph_segments(
    axes: &mut Vec<ViewportDatumAxis>,
    segments: &[([f64; 3], [f64; 3])],
    color: Rgba,
    width: f32,
) {
    for &(a, b) in segments {
        let item = ViewportDatumAxis {
            endpoints: [a, b],
            color: color.clone(),
            width,
            selected: false,
        };
        if item.validate().is_ok() {
            axes.push(item);
        }
    }
}

pub(in crate::owner) fn line_midpoint_y_offset(
    sketch: &SpatialSketch,
    line_id: SketchEntityId,
    dy: f64,
) -> Option<[f64; 3]> {
    let (a, b) = sketch.line_endpoints(sketch.line(line_id)?)?;
    Some([
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5 + dy,
        (a[2] + b[2]) * 0.5,
    ])
}

pub(in crate::owner) fn visible_constraint_glyphs<C>(
    sketch_id: DocumentSketchId,
    spatial_snap: Option<&SpatialSketch>,
    items: impl FnOnce(&SpatialSketch) -> &[C],
    is_shown: impl Fn(&C) -> bool,
    id_of: impl Fn(&C) -> SketchEntityId,
) -> Vec<(DocumentSketchId, SketchEntityId)> {
    let Some(sketch) = spatial_snap else {
        return Vec::new();
    };
    items(sketch)
        .iter()
        .filter(|c| is_shown(c))
        .map(|c| (sketch_id, id_of(c)))
        .collect()
}

pub(in crate::owner) fn push_datum_axis(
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

pub(in crate::owner) fn append_dashed_datum_segment(
    axes: &mut Vec<ViewportDatumAxis>,
    a: [f64; 3],
    b: [f64; 3],
    color: Rgba,
    width: f32,
    selected: bool,
    steps: usize,
) {
    for idx in (0..steps).step_by(2) {
        let t0 = idx as f64 / steps as f64;
        let t1 = (idx + 1) as f64 / steps as f64;
        let p0 = [
            a[0] + (b[0] - a[0]) * t0,
            a[1] + (b[1] - a[1]) * t0,
            a[2] + (b[2] - a[2]) * t0,
        ];
        let p1 = [
            a[0] + (b[0] - a[0]) * t1,
            a[1] + (b[1] - a[1]) * t1,
            a[2] + (b[2] - a[2]) * t1,
        ];
        push_datum_axis(axes, p0, p1, color.clone(), width, selected);
    }
}

pub(in crate::owner) fn push_origin_plane_datum(
    planes: &mut Vec<ViewportDatumPlane>,
    plane_kind: GuiOriginPlaneKind,
    span: f64,
    fill: Rgba,
    border: Rgba,
) {
    let (u, v) = match plane_kind {
        GuiOriginPlaneKind::Xy => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        GuiOriginPlaneKind::Xz => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        GuiOriginPlaneKind::Yz => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
    };
    let corner = |su: f64, sv: f64| -> [f64; 3] {
        [
            (u[0] * su + v[0] * sv) * span,
            (u[1] * su + v[1] * sv) * span,
            (u[2] * su + v[2] * sv) * span,
        ]
    };
    let datum = ViewportDatumPlane {
        corners: [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ],
        fill,
        border,
    };
    if datum.validate().is_ok() {
        planes.push(datum);
    }
}

pub(in crate::owner) fn ray_hits_polyline(
    ray: [[f64; 3]; 2],
    pts: &[[f64; 3]],
    tol: f64,
) -> Option<[f64; 3]> {
    for seg in pts.windows(2) {
        if super::owner_sweep::ray_hits_segment(ray, [seg[0], seg[1]], tol) {
            return Some([
                (seg[0][0] + seg[1][0]) * 0.5,
                (seg[0][1] + seg[1][1]) * 0.5,
                (seg[0][2] + seg[1][2]) * 0.5,
            ]);
        }
    }
    None
}

pub(in crate::owner) fn reset_spatial_line_tool_state(st: &mut super::line::SpatialLineToolState) {
    st.active = false;
    st.point.active = false;
    st.point.clear_coords();
    st.arc.mode = None;
    st.arc.points.clear();
    st.arc.clear_selection();
    st.bend.active = false;
    st.bend.clear_selection();
    super::parallel::reset_constraint_tools(st);
    st.spline.clear_selection();
    st.clear_pending_input();
    st.selected_line = None;
    st.reposition_preview = false;
    st.selected_constraint = None;
    st.coincident_error = false;
    st.candidates.clear();
    st.pick_cue = None;
}

pub(in crate::owner) fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(in crate::owner) fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(in crate::owner) fn scale3(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

pub(in crate::owner) fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
