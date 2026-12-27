// SPDX-License-Identifier: GPL-2.0-only
//! Topology-changing analytic draft fallback when `BRepOffsetAPIDraftAngle` fails (#4232).
use super::draft_fallback_geom::{
    AnalyzedFace, ClipSurface, Frame, LateralGeom, analyze_face, build_additive_wedge,
    build_outside_cutter, classify_lateral_surface, face_orientation_in_body, face_sample_points,
    unwrap_near,
};
use super::solid_boolean::{BooleanTool, build_boolean_candidate, entities};
use super::*;
use crate::{
    feature::{FeatureId, sketch_prism::PrismBoolean},
    identity::DerivedReferenceName,
};
use martensite_tkbo::brep_algo_api::BRepAlgoAPICut;
use martensite_tkbrep::brep::BRepTool;
use martensite_tkbrep::topexp::{self, Explorer};
use martensite_tkbrep::topods::{self, Shape};
use martensite_tkbrep::toptools::IndexedDataMapOfShapeListOfShape;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Direction3, Plane3};

/// Try to construct a topology-changing draft by building exact analytic drafted wedges,
/// clipping convex corners, and fusing them with `body` when `BRepOffsetAPIDraftAngle` fails.
pub(super) type DraftBodySources<'a> = (&'a Shape, &'a [(Vec<u8>, Shape)], &'a [Vec<u8>]);

pub(super) fn try_topology_changing_draft(
    input: BlendInputTopology<'_>,
    (history, document, feature): (&DocumentEditHistory, DocumentGuid, FeatureId),
    (body, sources, face_keys): DraftBodySources<'_>,
    (pull_dir, neutral_plane, angle_rad): (Direction3, &Plane3, f64),
) -> Option<Result<BlendCandidate, String>> {
    let frame = Frame::from_pull_and_plane(pull_dir, neutral_plane)?;
    let tan_draft = angle_rad.tan();
    if !tan_draft.is_finite() || tan_draft <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return None;
    }
    let analyzed = analyze_draft_faces(body, sources, face_keys, (&frame, tan_draft))?;
    let naming = (document, feature.0.max(1), face_keys, input.resolution);
    let tools = build_draft_wedge_tools(body, &analyzed, (&frame, tan_draft), naming)?;
    Some(
        build_boolean_candidate(input, history, document, tools, PrismBoolean::Join, "draft")
            .map_err(|err| format!("{err}; errors during the part update")),
    )
}

fn analyze_draft_faces(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    face_keys: &[Vec<u8>],
    (frame, tan_draft): (&Frame, f64),
) -> Option<Vec<AnalyzedFace>> {
    let mut analyzed = Vec::with_capacity(face_keys.len());
    for key in face_keys {
        let shape = sources.iter().find(|(n, _)| n == key).map(|(_, s)| s)?;
        analyzed.push(analyze_face(
            body,
            &topods::face(shape).ok()?,
            frame,
            tan_draft,
        )?);
    }
    (!analyzed.is_empty() && analyzed.iter().all(|f| f.additive)).then_some(analyzed)
}

type WedgeNaming<'a> = (DocumentGuid, u64, &'a [Vec<u8>], Option<PrismResolution>);

fn build_draft_wedge_tools(
    body: &Shape,
    analyzed: &[AnalyzedFace],
    draft: (&Frame, f64),
    naming: WedgeNaming<'_>,
) -> Option<Vec<BooleanTool>> {
    let mut ef_map = IndexedDataMapOfShapeListOfShape::default();
    topexp::map_shapes_and_ancestors(body, ShapeEnum::Edge, ShapeEnum::Face, &mut ef_map).ok()?;
    analyzed
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            build_one_wedge_tool((body, &ef_map), (analyzed, idx, item), draft, naming)
        })
        .collect()
}

fn build_one_wedge_tool(
    (body, ef_map): (&Shape, &IndexedDataMapOfShapeListOfShape),
    (analyzed, idx, item): (&[AnalyzedFace], usize, &AnalyzedFace),
    (frame, tan_draft): (&Frame, f64),
    (document, salt, face_keys, resolution): WedgeNaming<'_>,
) -> Option<BooleanTool> {
    let (ext, clips) = collect_neighbor_clips((body, ef_map), (analyzed, idx), (frame, tan_draft))?;
    let raw = build_additive_wedge(item, frame, tan_draft, ext)?;
    let wedge = clip_wedge_with_surfaces(raw, &clips, frame, item.h_far)?;
    let sources = name_draft_wedge_faces(&wedge, (document, salt), idx, &face_keys[idx])?;
    Some(BooleanTool {
        shape: wedge,
        sources,
        resolution,
    })
}

fn clip_wedge_with_surfaces(
    mut wedge: Shape,
    clips: &[ClipSurface],
    frame: &Frame,
    h_far: f64,
) -> Option<Shape> {
    let (h_lo, h_hi) = (h_far.min(0.0), h_far.max(0.0));
    for clip in clips {
        let cutter = build_outside_cutter(clip, frame, (h_lo, h_hi), h_far.abs())?;
        let cut = BRepAlgoAPICut::from_shapes(&wedge, &cutter).ok()?;
        if !cut.is_done() {
            return None;
        }
        let solids = entities(&cut.shape().to_shape(), ShapeEnum::Solid).ok()?;
        wedge = (solids.len() == 1)
            .then(|| solids.into_iter().next())
            .flatten()?;
    }
    Some(wedge)
}

fn name_draft_wedge_faces(
    wedge: &Shape,
    (document, salt): (DocumentGuid, u64),
    idx: usize,
    face_key: &[u8],
) -> Option<Vec<(Vec<u8>, Shape)>> {
    entities(wedge, ShapeEnum::Face)
        .ok()?
        .into_iter()
        .enumerate()
        .map(|(fi, face)| {
            let role = format!("draft-wedge-{idx}-face-{fi}");
            let name = DerivedReferenceName::new(document, salt, 1, &role, &[face_key.to_vec()])
                .ok()?
                .encode()
                .ok()?;
            Some((name, face))
        })
        .collect()
}

fn collect_neighbor_clips(
    (body, ef_map): (&Shape, &IndexedDataMapOfShapeListOfShape),
    (analyzed, idx): (&[AnalyzedFace], usize),
    draft: (&Frame, f64),
) -> Option<((f64, f64), Vec<ClipSurface>)> {
    let item = &analyzed[idx];
    let (mut clips, mut ext) = (Vec::new(), (0.0_f64, 0.0_f64));
    let mut exp = Explorer::new(&item.face, ShapeEnum::Edge, ShapeEnum::Shape).ok()?;
    while exp.more() {
        let edge = topods::edge(exp.current()).ok()?;
        for nb in ef_map.find_from_key(&edge).into_iter().flatten() {
            let inp = (body, analyzed, item, &edge, nb);
            inspect_neighbor_face(inp, draft, (&mut ext, &mut clips));
        }
        exp.next().ok()?;
    }
    Some((ext, clips))
}

type NeighborInput<'a> = (
    &'a Shape,
    &'a [AnalyzedFace],
    &'a AnalyzedFace,
    &'a topods::Edge,
    &'a Shape,
);

fn inspect_neighbor_face(
    (body, analyzed, item, edge, nb_shape): NeighborInput<'_>,
    (frame, tan_draft): (&Frame, f64),
    (ext, clips): (&mut (f64, f64), &mut Vec<ClipSurface>),
) {
    let Some((nb_face, nb_pts)) = overlapping_neighbor(item, nb_shape, frame) else {
        return;
    };
    let Some(nb_clip) = resolve_neighbor_clip(body, analyzed, &nb_face, &nb_pts, frame, tan_draft)
    else {
        return;
    };
    let Some(e_mid) = edge_midpoint_local(edge, frame) else {
        return;
    };
    if is_convex_neighbor(&item.geom, &nb_pts, e_mid) {
        clips.push(nb_clip);
        extend_wedge_for_clip(&item.geom, e_mid, item.h_far.abs() * tan_draft, ext);
    }
}

fn is_convex_neighbor(geom: &LateralGeom, nb_pts: &[[f64; 3]], e_mid: [f64; 3]) -> bool {
    let nb_avg = avg_2d(nb_pts);
    let n_item = outward_2d_at(geom, [e_mid[0], e_mid[1]]);
    (nb_avg[0] - e_mid[0]) * n_item[0] + (nb_avg[1] - e_mid[1]) * n_item[1] < -1e-3
}

fn overlapping_neighbor(
    item: &AnalyzedFace,
    nb_shape: &Shape,
    frame: &Frame,
) -> Option<(topods::Face, Vec<[f64; 3]>)> {
    if nb_shape.is_same(&item.face) {
        return None;
    }
    let nb_face = topods::face(nb_shape).ok()?;
    let nb_pts = face_sample_points(&nb_face, frame);
    overlaps_h_slab(&nb_pts, item.h_far.min(0.0), item.h_far.max(0.0)).then_some((nb_face, nb_pts))
}

fn resolve_neighbor_clip(
    body: &Shape,
    analyzed: &[AnalyzedFace],
    nb_face: &topods::Face,
    nb_pts: &[[f64; 3]],
    frame: &Frame,
    tan_draft: f64,
) -> Option<ClipSurface> {
    if let Some(j) = analyzed.iter().position(|a| a.face.is_same(nb_face)) {
        return Some(drafted_clip_surface(&analyzed[j].geom, tan_draft));
    }
    let ori = face_orientation_in_body(body, nb_face)?;
    let (s, loc) = BRepTool::surface_with_location(nb_face).ok()?;
    let tr = s.get()?.transformed(loc.transformation()).ok()?;
    classify_lateral_surface(&tr.into_cast(), ori, nb_pts, frame).map(|g| original_clip_surface(&g))
}

fn edge_midpoint_local(edge: &topods::Edge, frame: &Frame) -> Option<[f64; 3]> {
    let (v1, v2) = topexp::vertices(edge, false);
    let (p1, p2) = (BRepTool::pnt(&v1).ok()?, BRepTool::pnt(&v2).ok()?);
    Some(frame.to_local([
        0.5 * (p1.x() + p2.x()),
        0.5 * (p1.y() + p2.y()),
        0.5 * (p1.z() + p2.z()),
    ]))
}

fn extend_wedge_for_clip(
    geom: &LateralGeom,
    e_mid: [f64; 3],
    max_shift: f64,
    (ext_lo, ext_hi): &mut (f64, f64),
) {
    let (pos, mid_span, delta) = clip_extension_params(geom, e_mid, max_shift);
    let target = if pos < mid_span { ext_lo } else { ext_hi };
    *target = target.max(delta);
}

fn clip_extension_params(geom: &LateralGeom, e_mid: [f64; 3], max_shift: f64) -> (f64, f64, f64) {
    match *geom {
        LateralGeom::Plane {
            t2d, s_min, s_max, ..
        } => (
            e_mid[0] * t2d[0] + e_mid[1] * t2d[1],
            0.5 * (s_min + s_max),
            max_shift * 2.5,
        ),
        LateralGeom::Cone {
            center,
            r0,
            a_min,
            a_max,
            ..
        } => cone_extension_params(center, r0, (a_min, a_max), e_mid, max_shift),
    }
}

fn cone_extension_params(
    center: [f64; 2],
    r0: f64,
    (a_min, a_max): (f64, f64),
    e_mid: [f64; 3],
    max_shift: f64,
) -> (f64, f64, f64) {
    let mid = 0.5 * (a_min + a_max);
    let a_e = unwrap_near((e_mid[1] - center[1]).atan2(e_mid[0] - center[0]), mid);
    (a_e, mid, ((max_shift * 2.5) / r0.max(0.1)).min(0.6))
}

fn drafted_clip_surface(geom: &LateralGeom, tan_draft: f64) -> ClipSurface {
    match *geom {
        LateralGeom::Plane { n2d, d0, .. } => ClipSurface::Plane {
            n2d,
            d0,
            tan_slope: tan_draft,
        },
        LateralGeom::Cone {
            center,
            r0,
            outward_is_radial_out: out,
            ..
        } => make_cone_clip(center, r0, if out { -tan_draft } else { tan_draft }, out),
    }
}

fn original_clip_surface(geom: &LateralGeom) -> ClipSurface {
    match *geom {
        LateralGeom::Plane {
            n2d,
            d0,
            tan_orig: tan_slope,
            ..
        } => ClipSurface::Plane { n2d, d0, tan_slope },
        LateralGeom::Cone {
            center,
            r0,
            dr_dh,
            outward_is_radial_out: out,
            ..
        } => make_cone_clip(center, r0, dr_dh, out),
    }
}

fn make_cone_clip(
    center: [f64; 2],
    r0: f64,
    dr_dh: f64,
    outward_is_radial_out: bool,
) -> ClipSurface {
    ClipSurface::Cone {
        center,
        r0,
        dr_dh,
        outward_is_radial_out,
    }
}

fn outward_2d_at(geom: &LateralGeom, pt: [f64; 2]) -> [f64; 2] {
    match geom {
        LateralGeom::Plane { n2d, .. } => *n2d,
        LateralGeom::Cone {
            center,
            outward_is_radial_out,
            ..
        } => {
            let dx = pt[0] - center[0];
            let dy = pt[1] - center[1];
            let len = dx.hypot(dy).max(crate::tolerances::DIRECTION_TOL);
            let s = if *outward_is_radial_out { 1.0 } else { -1.0 };
            [s * dx / len, s * dy / len]
        }
    }
}

fn overlaps_h_slab(pts: &[[f64; 3]], h_lo: f64, h_hi: f64) -> bool {
    if pts.is_empty() {
        return false;
    }
    let nb_lo = pts.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
    let nb_hi = pts.iter().map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
    nb_hi.min(h_hi) - nb_lo.max(h_lo) > 1e-3
}

fn avg_2d(pts: &[[f64; 3]]) -> [f64; 2] {
    if pts.is_empty() {
        return [0.0, 0.0];
    }
    let n = pts.len() as f64;
    let sx: f64 = pts.iter().map(|p| p[0]).sum();
    let sy: f64 = pts.iter().map(|p| p[1]).sum();
    [sx / n, sy / n]
}
